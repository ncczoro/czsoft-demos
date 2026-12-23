//! Three-way match: purchase order, goods receipt and supplier invoice.
//!
//! Lines with the same product code match directly. Lines the supplier described in its own words
//! are matched by text similarity; whatever is still unclear goes to a language model, whose answer
//! code checks (the PO line must exist and may be used once). Code then compares quantities with
//! what arrived, prices with the order, and the invoice total with its lines. Only a clean invoice
//! is marked ready to pay; everything else is held with reasons.

use czai::llm::{self, Error, Llm};
use czai::text;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Debug)]
pub struct PoLine {
    pub code: String,
    pub description: String,
    pub qty: i64,
    pub price: i64,
}

#[derive(Clone, Debug)]
pub struct InvoiceLine {
    pub code: String,
    pub description: String,
    pub qty: i64,
    pub price: i64,
}

#[derive(Clone, Debug)]
pub struct Case {
    pub name: String,
    pub po_number: String,
    pub po: Vec<PoLine>,
    pub received: BTreeMap<String, i64>,
    pub invoice_number: String,
    pub invoice: Vec<InvoiceLine>,
    pub vat_rate: f64,
    pub invoice_total: i64,
}

pub fn cases() -> Vec<Case> {
    let raw: Value = serde_json::from_str(include_str!("../data/cases.json")).expect("cases.json");
    raw.as_array()
        .expect("array")
        .iter()
        .map(|c| Case {
            name: c["name"].as_str().unwrap_or_default().into(),
            po_number: c["po"]["number"].as_str().unwrap_or_default().into(),
            po: c["po"]["lines"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|l| PoLine {
                    code: l["code"].as_str().unwrap_or_default().into(),
                    description: l["description"].as_str().unwrap_or_default().into(),
                    qty: l["qty"].as_i64().unwrap_or(0),
                    price: l["price"].as_i64().unwrap_or(0),
                })
                .collect(),
            received: c["receipt"]["lines"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|l| {
                    (
                        l["code"].as_str().unwrap_or_default().to_string(),
                        l["qty"].as_i64().unwrap_or(0),
                    )
                })
                .collect(),
            invoice_number: c["invoice"]["number"].as_str().unwrap_or_default().into(),
            invoice: c["invoice"]["lines"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|l| InvoiceLine {
                    code: l["code"].as_str().unwrap_or_default().into(),
                    description: l["description"].as_str().unwrap_or_default().into(),
                    qty: l["qty"].as_i64().unwrap_or(0),
                    price: l["price"].as_i64().unwrap_or(0),
                })
                .collect(),
            vat_rate: c["invoice"]["vat_rate"].as_f64().unwrap_or(0.0),
            invoice_total: c["invoice"]["total"].as_i64().unwrap_or(0),
        })
        .collect()
}

/// How an invoice line was tied to a PO line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Via {
    Code,
    Text,
    Model,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Exception {
    NotOnOrder {
        line: usize,
        description: String,
    },
    BilledMoreThanReceived {
        code: String,
        billed: i64,
        received: i64,
    },
    PriceChanged {
        code: String,
        ordered: i64,
        billed: i64,
    },
    TotalMismatch {
        computed: i64,
        stated: i64,
    },
}

#[derive(Clone, Debug)]
pub struct Matching {
    /// Invoice line index → (PO code, how it matched).
    pub links: BTreeMap<usize, (String, Via)>,
    pub exceptions: Vec<Exception>,
}

impl Matching {
    pub fn ready_to_pay(&self) -> bool {
        self.exceptions.is_empty()
    }
}

/// Price differences up to this share are accepted (rounding on the supplier's side).
pub const PRICE_TOLERANCE: f64 = 0.01;

fn trigrams(s: &str) -> HashSet<String> {
    text::char_ngrams(s, 3).into_iter().collect()
}

/// Match by code, then by clearly similar descriptions. Returns links and invoice lines left over.
pub fn match_without_model(case: &Case) -> (BTreeMap<usize, (String, Via)>, Vec<usize>) {
    let mut links = BTreeMap::new();
    let mut used: HashSet<String> = HashSet::new();
    for (i, line) in case.invoice.iter().enumerate() {
        if !line.code.is_empty()
            && case.po.iter().any(|p| p.code == line.code)
            && used.insert(line.code.clone())
        {
            links.insert(i, (line.code.clone(), Via::Code));
        }
    }
    for (i, line) in case.invoice.iter().enumerate() {
        if links.contains_key(&i) {
            continue;
        }
        let mut scored: Vec<(&PoLine, f64)> = case
            .po
            .iter()
            .filter(|p| !used.contains(&p.code))
            .map(|p| {
                (
                    p,
                    text::jaccard(&trigrams(&line.description), &trigrams(&p.description)),
                )
            })
            .collect();
        scored.sort_by(|a, b| b.1.total_cmp(&a.1));
        let clear = match scored.as_slice() {
            [(p, s)] => (*s >= 0.45).then_some(*p),
            [(p, s), (_, next), ..] => (*s >= 0.45 && s - next >= 0.15).then_some(*p),
            [] => None,
        };
        if let Some(p) = clear {
            used.insert(p.code.clone());
            links.insert(i, (p.code.clone(), Via::Text));
        }
    }
    let left = (0..case.invoice.len())
        .filter(|i| !links.contains_key(i))
        .collect();
    (links, left)
}

fn schema() -> Value {
    json!({
        "type": "object",
        "properties": {"matches": {"type": "array", "items": {
            "type": "object",
            "properties": {"invoice_line": {"type": "integer"}, "po_code": {"type": "string"}},
            "required": ["invoice_line", "po_code"],
            "additionalProperties": false
        }}},
        "required": ["matches"],
        "additionalProperties": false
    })
}

const SYSTEM: &str = "You match supplier invoice lines to purchase order lines for the same product. \
Suppliers use their own product names. Return one entry per invoice line listed. Use po_code \"\" when no \
purchase order line is the same product (for example a delivery fee). Never use one po_code twice.";

/// Ask the model about the lines code could not match, and keep only answers that pass the checks.
pub fn match_with_model(
    llm: &dyn Llm,
    case: &Case,
    links: &mut BTreeMap<usize, (String, Via)>,
    left: &[usize],
) -> Result<(), Error> {
    if left.is_empty() {
        return Ok(());
    }
    let used: HashSet<String> = links.values().map(|(c, _)| c.clone()).collect();
    let open: Vec<&PoLine> = case.po.iter().filter(|p| !used.contains(&p.code)).collect();
    let mut prompt = String::from("Purchase order lines still open:\n");
    for p in &open {
        prompt.push_str(&format!("- {}: {}\n", p.code, p.description));
    }
    prompt.push_str("\nInvoice lines to match:\n");
    for &i in left {
        prompt.push_str(&format!("- line {i}: {}\n", case.invoice[i].description));
    }
    let answer = llm::ask_json(llm, SYSTEM, &prompt, &schema())?;
    let mut taken: HashSet<String> = used;
    for m in answer["matches"].as_array().into_iter().flatten() {
        let i = m["invoice_line"].as_i64().unwrap_or(-1);
        let code = m["po_code"].as_str().unwrap_or_default();
        let valid_line =
            i >= 0 && left.contains(&(i as usize)) && !links.contains_key(&(i as usize));
        let valid_code = open.iter().any(|p| p.code == code) && !taken.contains(code);
        if valid_line && valid_code {
            taken.insert(code.to_string());
            links.insert(i as usize, (code.to_string(), Via::Model));
        }
    }
    Ok(())
}

/// Compare the matched invoice with the order and the receipt. Pure code.
pub fn check(case: &Case, links: BTreeMap<usize, (String, Via)>) -> Matching {
    let mut exceptions = Vec::new();
    for (i, line) in case.invoice.iter().enumerate() {
        let Some((code, _)) = links.get(&i) else {
            exceptions.push(Exception::NotOnOrder {
                line: i,
                description: line.description.clone(),
            });
            continue;
        };
        let received = case.received.get(code).copied().unwrap_or(0);
        if line.qty > received {
            exceptions.push(Exception::BilledMoreThanReceived {
                code: code.clone(),
                billed: line.qty,
                received,
            });
        }
        if let Some(po) = case.po.iter().find(|p| &p.code == code) {
            let change = (line.price - po.price) as f64 / po.price.max(1) as f64;
            if change.abs() > PRICE_TOLERANCE {
                exceptions.push(Exception::PriceChanged {
                    code: code.clone(),
                    ordered: po.price,
                    billed: line.price,
                });
            }
        }
    }
    let subtotal: i64 = case.invoice.iter().map(|l| l.qty * l.price).sum();
    let computed = (subtotal as f64 * (1.0 + case.vat_rate)).round() as i64;
    if (computed - case.invoice_total).abs() > 1 {
        exceptions.push(Exception::TotalMismatch {
            computed,
            stated: case.invoice_total,
        });
    }
    Matching { links, exceptions }
}

/// The whole match. Without a model, unclear lines simply stay unmatched and the invoice is held.
pub fn run(llm: Option<&dyn Llm>, case: &Case) -> Result<Matching, Error> {
    let (mut links, left) = match_without_model(case);
    if let Some(llm) = llm {
        match_with_model(llm, case, &mut links, &left)?;
    }
    Ok(check(case, links))
}

pub fn describe(e: &Exception) -> String {
    match e {
        Exception::NotOnOrder { line, description } => {
            format!("line {line} \"{description}\" is not on the purchase order")
        }
        Exception::BilledMoreThanReceived {
            code,
            billed,
            received,
        } => format!("{code}: billed {billed}, received {received}"),
        Exception::PriceChanged {
            code,
            ordered,
            billed,
        } => {
            format!(
                "{code}: ordered at {}, billed at {}",
                text::format_vnd(*ordered),
                text::format_vnd(*billed)
            )
        }
        Exception::TotalMismatch { computed, stated } => format!(
            "total should be {}, invoice says {}",
            text::format_vnd(*computed),
            text::format_vnd(*stated)
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    #[test]
    fn codes_and_clear_descriptions_match_without_a_model() {
        let case = &cases()[0];
        let (links, left) = match_without_model(case);
        assert_eq!(links[&1], ("VPP-BUT".to_string(), Via::Code));
        assert_eq!(links[&0].0, "VPP-A4");
        assert_eq!(left, vec![2], "\"Ghim kẹp tài liệu 32 ly\" needs the model");
    }

    #[test]
    fn model_answers_are_checked() {
        let case = &cases()[0];
        // The model tries to reuse a matched code and to touch a line that is not open; only the valid link stays.
        let llm = Scripted::new().json(json!({"matches": [
            {"invoice_line": 2, "po_code": "VPP-A4"},
            {"invoice_line": 0, "po_code": "VPP-KEP"},
            {"invoice_line": 2, "po_code": "VPP-KEP"}
        ]}));
        let result = run(Some(&llm), case).unwrap();
        assert_eq!(result.links[&2], ("VPP-KEP".to_string(), Via::Model));
        assert_eq!(result.links[&0].0, "VPP-A4");
        assert!(result.ready_to_pay());
        assert!(llm.requests()[0].user_text().contains("Ghim kẹp"));
    }

    #[test]
    fn without_a_model_unclear_lines_hold_the_invoice() {
        let result = run(None, &cases()[0]).unwrap();
        assert!(!result.ready_to_pay());
        assert!(matches!(
            result.exceptions[0],
            Exception::NotOnOrder { line: 2, .. }
        ));
    }

    #[test]
    fn short_delivery_is_held() {
        let result = run(None, &cases()[1]).unwrap();
        assert_eq!(
            result.exceptions,
            vec![Exception::BilledMoreThanReceived {
                code: "TP-GAO".into(),
                billed: 40,
                received: 36
            }]
        );
    }

    #[test]
    fn price_changes_and_extra_lines_are_held() {
        let llm = Scripted::new().json(json!({"matches": [{"invoice_line": 0, "po_code": "DT-BONG"}, {"invoice_line": 2, "po_code": ""}]}));
        let result = run(Some(&llm), &cases()[2]).unwrap();
        assert!(result.exceptions.contains(&Exception::PriceChanged {
            code: "DT-BONG".into(),
            ordered: 35_000,
            billed: 38_500
        }));
        assert!(
            result
                .exceptions
                .iter()
                .any(|e| matches!(e, Exception::NotOnOrder { line: 2, .. }))
        );
    }

    #[test]
    fn a_wrong_total_is_held() {
        let mut case = cases()[1].clone();
        case.received.insert("TP-GAO".into(), 40);
        case.invoice_total += 1_000;
        let result = run(None, &case).unwrap();
        assert!(matches!(
            result.exceptions[0],
            Exception::TotalMismatch { .. }
        ));
    }
}
