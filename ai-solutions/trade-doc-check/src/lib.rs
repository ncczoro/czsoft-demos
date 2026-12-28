//! Compares the papers of a shipment: commercial invoice, packing list and bill of lading.
//!
//! A language model copies the fields out of each document, with the words it copied them from. Code
//! refuses fields without a real quote, brings weights and names to one form, and does all the
//! comparing: quantities, weights, packages, parties, container check digit, delivery terms. The
//! model never says whether two documents agree.

use czai::llm::{self, Error, Llm};
use czai::text::{contains_quote, fold, parse_number, similarity};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Paper {
    Invoice,
    PackingList,
    BillOfLading,
}

impl Paper {
    pub fn name(self) -> &'static str {
        match self {
            Paper::Invoice => "invoice",
            Paper::PackingList => "packing list",
            Paper::BillOfLading => "bill of lading",
        }
    }

    /// The single fields read from this document.
    pub fn fields(self) -> &'static [&'static str] {
        match self {
            Paper::Invoice => &["number", "buyer", "delivery_term", "currency", "total"],
            Paper::PackingList => &["invoice_number", "packages", "gross_weight"],
            Paper::BillOfLading => &[
                "consignee",
                "container",
                "packages",
                "gross_weight",
                "freight",
            ],
        }
    }

    fn has_lines(self) -> bool {
        self != Paper::BillOfLading
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Line {
    pub goods: String,
    pub quantity: f64,
    pub price: f64,
    pub amount: f64,
}

/// What was read from one document. Fields without a real quote are in `unread`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Read {
    pub fields: Vec<(String, String)>,
    pub lines: Vec<Line>,
    pub unread: Vec<String>,
}

impl Read {
    pub fn get(&self, field: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(f, _)| f == field)
            .map(|(_, v)| v.as_str())
    }
}

fn schema(paper: Paper) -> Value {
    let text = json!({"type": "string"});
    let field = json!({
        "type": "object",
        "properties": {"answer": text, "proof": text},
        "required": ["answer", "proof"],
        "additionalProperties": false
    });
    let mut properties = serde_json::Map::new();
    for f in paper.fields() {
        properties.insert(f.to_string(), field.clone());
    }
    if paper.has_lines() {
        let mut columns = vec!["goods", "quantity"];
        if paper == Paper::Invoice {
            columns.extend(["unit_price", "amount"]);
        }
        let cells: serde_json::Map<String, Value> = columns
            .iter()
            .map(|c| (c.to_string(), text.clone()))
            .collect();
        properties.insert(
            "lines".into(),
            json!({"type": "array", "items": {
                "type": "object", "properties": cells, "required": columns, "additionalProperties": false
            }}),
        );
    }
    let required: Vec<String> = properties.keys().cloned().collect();
    json!({"type": "object", "properties": properties, "required": required, "additionalProperties": false})
}

const SYSTEM: &str = "You copy data out of shipping documents. For each field give answer (only the data, as printed) \
and proof (the words of the document around it, copied character for character). If a field is not in the document, give \
empty strings; never work a value out. number and invoice_number are the number of the invoice (also: ref). buyer is the company that is billed (also: sold to, bill to). currency is the \
three-letter code wherever it is printed. delivery_term is the Incoterms code, three letters. packages is the number of \
cartons, boxes or pallets. gross_weight keeps its unit. consignee is who receives the goods (also: for delivery to). \
freight is the word that says who pays: prepaid or collect. lines are the goods, one entry per line of goods: goods is only the name \
of the product, without its quantity and price; quantities and amounts as printed.";

pub fn read(llm: &dyn Llm, paper: Paper, document: &str) -> Result<Read, Error> {
    let user = format!("Document ({}):\n{document}", paper.name());
    let v = match llm::ask_json(llm, SYSTEM, &user, &schema(paper)) {
        // An answer that is cut off or has the wrong shape means that nothing was read.
        Err(Error::Invalid(_)) => Value::Null,
        other => other?,
    };
    let mut out = Read::default();
    if paper.has_lines() && v.is_null() {
        out.unread.push("lines".into());
    }
    let squeezed = |s: &str| fold(s).split_whitespace().collect::<String>();
    for f in paper.fields() {
        // A container number has a fixed shape: code finds it without help.
        if *f == "container" {
            match container_in(document) {
                Some(c) => out.fields.push((f.to_string(), c)),
                None => out.unread.push(f.to_string()),
            }
            continue;
        }
        let value = v[f]["answer"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .to_string();
        let quote = v[f]["proof"].as_str().unwrap_or_default();
        // "To order of a bank" is a consignee of its own kind; the bank alone is not.
        let to_order = *f == "consignee"
            && fold(quote).contains("to order")
            && !fold(&value).contains("to order");
        let value = if to_order {
            quote.trim().to_string()
        } else {
            value
        };
        // 7320.00 and 7,320.00 are the same number.
        let same_number = matches!(*f, "total" | "packages")
            && number(&value).is_some()
            && number(&value) == number(quote.trim_start_matches(|c: char| !c.is_ascii_digit()));
        let quoted = contains_quote(document, quote)
            && (squeezed(quote).contains(&squeezed(&value)) || same_number);
        if value.is_empty() || !quoted {
            out.unread.push(f.to_string());
        } else {
            out.fields.push((f.to_string(), value));
        }
    }
    for l in v["lines"].as_array().into_iter().flatten() {
        let cell = |c: &str| l[c].as_str().unwrap_or_default().trim();
        let number = |c: &str| number(cell(c)).filter(|_| document.contains(cell(c)));
        let (before, goods) = split_goods(cell("goods"));
        match (
            number("quantity").or(before),
            contains_quote(document, goods),
        ) {
            (Some(quantity), true) => out.lines.push(Line {
                goods: goods.to_string(),
                quantity,
                price: number("unit_price").unwrap_or(0.0),
                amount: number("amount").unwrap_or(0.0),
            }),
            _ => out.unread.push(format!("line \"{goods}\"")),
        }
    }
    Ok(out)
}

/// "300 x Oak chair, unit price 48.00" is 300 and "Oak chair".
fn split_goods(s: &str) -> (Option<f64>, &str) {
    let (quantity, rest) = match s.split_once(" x ") {
        Some((n, rest)) if n.chars().all(|c| c.is_ascii_digit() || c == ',') => (number(n), rest),
        _ => (None, s),
    };
    let end = [", unit", " | ", ": "]
        .iter()
        .filter_map(|cut| rest.find(cut))
        .min();
    (quantity, rest[..end.unwrap_or(rest.len())].trim())
}

/// The first number in a cell, in the English notation the documents use: "1,200 pcs" is 1200.
fn number(s: &str) -> Option<f64> {
    let start = s.find(|c: char| c.is_ascii_digit())?;
    let digits: String = s[start..]
        .chars()
        .take_while(|c| c.is_ascii_digit() || matches!(c, ',' | '.'))
        .filter(|c| *c != ',')
        .collect();
    digits
        .trim_end_matches('.')
        .parse()
        .ok()
        .or_else(|| parse_number(s))
}

/// A weight in kilograms, whatever unit it is printed in.
pub fn kilograms(s: &str) -> Option<f64> {
    let n = number(s)?;
    let unit = s.trim_end().trim_end_matches('.').to_lowercase();
    let factor = if unit.ends_with("lb") || unit.ends_with("lbs") {
        0.453_592_37
    } else if unit.ends_with("mt") || unit.ends_with(" t") || unit.ends_with("tonnes") {
        1000.0
    } else {
        1.0
    };
    Some(n * factor)
}

/// Four letters and seven digits, spaces allowed: the shape of a container number.
fn container_in(s: &str) -> Option<String> {
    let chars: Vec<char> = s.chars().collect();
    (0..chars.len()).find_map(|start| {
        let mut found = String::new();
        let mut end = start;
        for c in &chars[start..] {
            let fits = match found.len() {
                0..=3 => c.is_ascii_uppercase(),
                4..=10 => c.is_ascii_digit(),
                _ => break,
            };
            if fits {
                found.push(*c);
            } else if *c != ' ' || found.len() < 4 {
                return None;
            }
            end += 1;
        }
        (found.len() == 11).then(|| chars[start..end].iter().collect::<String>().trim().into())
    })
}

/// ISO 6346: the last digit of a container number follows from the ten characters before it.
pub fn container_ok(s: &str) -> bool {
    let c: Vec<char> = s.chars().filter(char::is_ascii_alphanumeric).collect();
    if c.len() != 11
        || !c[..4].iter().all(char::is_ascii_uppercase)
        || !c[4..].iter().all(char::is_ascii_digit)
    {
        return false;
    }
    // Letters count from 10 upwards, leaving out multiples of 11.
    let value = |c: char| match c.to_digit(36).unwrap_or(0) {
        n @ 0..=9 => n,
        n => n + (n - 1) / 10,
    };
    let sum: u32 = c[..10]
        .iter()
        .enumerate()
        .map(|(i, c)| value(*c) << i)
        .sum();
    sum % 11 % 10 == c[10].to_digit(10).unwrap_or(99)
}

fn same_company(a: &str, b: &str) -> bool {
    let clean = |s: &str| {
        let s = fold(s).replace('.', "").replace(',', " ");
        s.split_whitespace()
            .filter(|w| {
                !matches!(
                    *w,
                    "ltd"
                        | "limited"
                        | "co"
                        | "company"
                        | "inc"
                        | "llc"
                        | "gmbh"
                        | "sa"
                        | "bv"
                        | "pty"
                        | "plc"
                )
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    similarity(&clean(a), &clean(b)) >= 0.85
}

#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub code: &'static str,
    pub message: String,
}

/// Some lines of this document were not read with certainty.
fn lines_open(r: &Read) -> bool {
    r.unread.iter().any(|u| u.starts_with("line"))
}

const TERMS: [&str; 11] = [
    "EXW", "FCA", "FAS", "FOB", "CFR", "CIF", "CPT", "CIP", "DAP", "DPU", "DDP",
];

/// The code in "FOB Rotterdam, Incoterms 2020"; a text without a known one stays as it is.
fn term_in(s: &str) -> String {
    let upper = s.to_uppercase();
    let known = |w: &&str| TERMS.contains(w) || *w == "DAT";
    let mut words = upper.split(|c: char| !c.is_ascii_alphabetic());
    words.find(known).map_or(upper.clone(), Into::into)
}

/// Everything that does not agree between the three documents.
pub fn compare(invoice: &Read, packing: &Read, lading: &Read) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut add = |code, message: String| out.push(Finding { code, message });
    let both = |a: &Read, fa: &str, b: &Read, fb: &str| {
        Some((a.get(fa)?.to_string(), b.get(fb)?.to_string()))
    };
    if let Some((a, b)) = both(invoice, "number", packing, "invoice_number")
        && fold(&a) != fold(&b)
    {
        add(
            "invoice-number",
            format!("the packing list is for invoice {b}, this is {a}"),
        );
    }
    if let Some((a, b)) = both(invoice, "buyer", lading, "consignee")
        && !same_company(&a, &b)
        && !fold(&b).contains("to order")
    {
        add(
            "consignee",
            format!("the invoice is to {a}, the bill of lading to {b}"),
        );
    }
    let mut packed: Vec<&Line> = packing.lines.iter().collect();
    for l in &invoice.lines {
        if (l.quantity * l.price - l.amount).abs() > 0.01 {
            add(
                "line-amount",
                format!(
                    "{}: {} × {} is not {:.2}",
                    l.goods, l.quantity, l.price, l.amount
                ),
            );
        }
        // The line of the packing list with the most similar name, each line used once.
        let alike = |p: &Line| similarity(&fold(&p.goods), &fold(&l.goods));
        let best = (0..packed.len()).max_by(|a, b| alike(packed[*a]).total_cmp(&alike(packed[*b])));
        match best.filter(|i| alike(packed[*i]) > 0.6) {
            Some(i) => {
                let p = packed.remove(i);
                if p.quantity != l.quantity {
                    add(
                        "quantity",
                        format!(
                            "{}: invoiced {}, packed {}",
                            l.goods, l.quantity, p.quantity
                        ),
                    );
                }
            }
            // Nothing is said to be missing while part of the packing list could not be read.
            None if lines_open(packing) => {}
            None => add(
                "not-packed",
                format!("{} is on the invoice but not on the packing list", l.goods),
            ),
        }
    }
    let sum: f64 = invoice.lines.iter().map(|l| l.amount).sum();
    if let Some(total) = invoice.get("total").and_then(number)
        && (total - sum).abs() > 0.01
        && !lines_open(invoice)
    {
        add(
            "total",
            format!("the lines add up to {sum:.2}, the invoice says {total:.2}"),
        );
    }
    if let Some((a, b)) = both(packing, "packages", lading, "packages")
        && number(&a) != number(&b)
    {
        add(
            "packages",
            format!("the packing list has {a} packages, the bill of lading {b}"),
        );
    }
    if let Some((a, b)) = both(packing, "gross_weight", lading, "gross_weight")
        && let (Some(x), Some(y)) = (kilograms(&a), kilograms(&b))
        && (x - y).abs() > x.max(y) * 0.005
    {
        add(
            "weight",
            format!(
                "gross weight {a} on the packing list, {b} on the bill of lading ({x:.0} and {y:.0} kg)"
            ),
        );
    }
    if let Some(c) = lading.get("container")
        && !container_ok(c)
    {
        add(
            "container",
            format!("{c} is not a valid container number: the check digit does not match"),
        );
    }
    if let Some(term) = invoice.get("delivery_term").map(term_in) {
        if !TERMS.contains(&term.as_str()) {
            let hint = if term == "DAT" {
                " (replaced by DPU)"
            } else {
                ""
            };
            add(
                "delivery-term",
                format!("{term} is not an Incoterms 2020 rule{hint}"),
            );
        }
        if let Some(freight) = lading.get("freight").map(fold) {
            let seller_pays = matches!(
                term.as_str(),
                "CFR" | "CIF" | "CPT" | "CIP" | "DAP" | "DPU" | "DDP"
            );
            if seller_pays && freight.contains("collect") {
                add(
                    "freight",
                    format!(
                        "under {term} the seller pays the freight, but the bill of lading says collect"
                    ),
                );
            }
            if matches!(term.as_str(), "EXW" | "FCA" | "FAS" | "FOB") && freight.contains("prepaid")
            {
                add(
                    "freight",
                    format!(
                        "under {term} the buyer pays the freight, but the bill of lading says prepaid"
                    ),
                );
            }
        }
    }
    for (paper, read) in [
        (Paper::Invoice, invoice),
        (Paper::PackingList, packing),
        (Paper::BillOfLading, lading),
    ] {
        for f in &read.unread {
            add(
                "unread",
                format!(
                    "{}: {f} was not found with certainty, check it by eye",
                    paper.name()
                ),
            );
        }
    }
    out
}

// ---- Invented shipments ----------------------------------------------------------------------------

/// The facts of one shipment and how each document prints them.
pub struct Shipment {
    pub name: &'static str,
    pub invoice: String,
    pub packing: String,
    pub lading: String,
    /// The findings a careful person would report.
    pub expected: Vec<&'static str>,
}

struct Facts<'a> {
    seller: &'a str,
    buyer: &'a str,
    consignee: &'a str,
    number: &'a str,
    packed_for: &'a str,
    term: &'a str,
    place: &'a str,
    currency: &'a str,
    /// goods, invoiced quantity, packed quantity, price, amount printed
    lines: &'a [(&'a str, u32, u32, f64, f64)],
    total: f64,
    packages: (u32, u32),
    weight: (&'a str, &'a str),
    container: &'a str,
    freight: &'a str,
    layout: u8,
}

fn money(n: f64) -> String {
    czai::text::cents((n * 100.0).round() as i64)
}

fn papers(f: &Facts) -> (String, String, String) {
    let q = |n: u32| czai::text::commas(i64::from(n));
    let table = |packed: bool| -> String {
        f.lines
            .iter()
            .enumerate()
            .map(
                |(i, (goods, inv, pack, price, amount))| match (f.layout, packed) {
                    (0, false) => format!(
                        "{}. {goods} | {} pcs | {} | {}\n",
                        i + 1,
                        q(*inv),
                        money(*price),
                        money(*amount)
                    ),
                    (0, true) => format!("{}. {goods} | {} pcs\n", i + 1, q(*pack)),
                    (1, false) => format!(
                        "{goods}\n   Qty {} at {} each = {}\n",
                        q(*inv),
                        money(*price),
                        money(*amount)
                    ),
                    (1, true) => format!("{goods}: {} units\n", q(*pack)),
                    (_, false) => format!(
                        "{:>8} x {goods}, unit price {}, line total {}\n",
                        q(*inv),
                        money(*price),
                        money(*amount)
                    ),
                    (_, true) => format!("{:>8} x {goods}\n", q(*pack)),
                },
            )
            .collect()
    };
    let invoice = match f.layout {
        0 => format!(
            "COMMERCIAL INVOICE No. {}\nSeller: {}\nBuyer: {}\nTerms of delivery: {} {}, Incoterms 2020\n\nItem | Quantity | Unit price ({c}) | Amount ({c})\n{}\nTOTAL {c} {}\n",
            f.number,
            f.seller,
            f.buyer,
            f.term,
            f.place,
            table(false),
            money(f.total),
            c = f.currency
        ),
        1 => format!(
            "{}\nInvoice {} / bill to {}\nAll prices in {}. Delivery {} {}.\n\n{}\nAmount payable: {}\n",
            f.seller,
            f.number,
            f.buyer,
            f.currency,
            f.term,
            f.place,
            table(false),
            money(f.total)
        ),
        _ => format!(
            "INVOICE\nFrom {}\nSold to: {}\nRef: {}\nIncoterm {} ({})\n{}Grand total {} {}\nPayment 30 days after bill of lading date.\n",
            f.seller,
            f.buyer,
            f.number,
            f.term,
            f.place,
            table(false),
            money(f.total),
            f.currency
        ),
    };
    let packing = match f.layout {
        0 => format!(
            "PACKING LIST\nRefers to invoice {}\n\n{}\nTotal cartons: {}\nGross weight: {}\n",
            f.packed_for,
            table(true),
            f.packages.0,
            f.weight.0
        ),
        1 => format!(
            "Packing details for invoice no. {}\n{}\nPacked in {} pallets, total gross weight {}\n",
            f.packed_for,
            table(true),
            f.packages.0,
            f.weight.0
        ),
        _ => format!(
            "PACKING LIST for {}\n{}{} boxes in all. Weight, gross: {}. Marks: none.\n",
            f.packed_for,
            table(true),
            f.packages.0,
            f.weight.0
        ),
    };
    let lading = match f.layout {
        0 => format!(
            "BILL OF LADING\nShipper: {}\nConsignee: {}\nContainer No.: {}\nSaid to contain: {} cartons\nGross weight: {}\nFREIGHT {}\n",
            f.seller,
            f.consignee,
            f.container,
            f.packages.1,
            f.weight.1,
            f.freight.to_uppercase()
        ),
        1 => format!(
            "Ocean bill of lading\nShipped by {} for delivery to {}\nContainer {} with {} pallets, G.W. {}\nFreight {} at port of loading. Clean on board.\n",
            f.seller, f.consignee, f.container, f.packages.1, f.weight.1, f.freight
        ),
        _ => format!(
            "B/L (copy, not negotiable)\nConsignee {}\n1 x 40' HC {} STC {} boxes\n{} gross\nFreight: {}\nShipper {}\n",
            f.consignee, f.container, f.packages.1, f.weight.1, f.freight, f.seller
        ),
    };
    (invoice, packing, lading)
}

pub fn shipments() -> Vec<Shipment> {
    let base = |layout| Facts {
        seller: "Sample Ceramics Co., Ltd.",
        buyer: "Example Home BV",
        consignee: "EXAMPLE HOME B.V.",
        number: "SC-2041",
        packed_for: "SC-2041",
        term: "FOB",
        place: "Ho Chi Minh City",
        currency: "USD",
        lines: &[
            ("Stoneware mug 350 ml", 2400, 2400, 1.85, 4440.0),
            ("Dinner plate 27 cm", 1200, 1200, 2.40, 2880.0),
        ],
        total: 7320.0,
        packages: (150, 150),
        weight: ("2,310 kg", "2,310 kg"),
        container: "CSQU 305438 3",
        freight: "collect",
        layout,
    };
    let lamps: &[(&str, u32, u32, f64, f64)] = &[
        ("LED desk lamp", 800, 800, 11.5, 9200.0),
        ("Spare clamp", 800, 800, 0.6, 480.0),
    ];
    let chairs: &[(&str, u32, u32, f64, f64)] = &[
        ("Oak chair", 300, 280, 48.0, 14400.0),
        ("Oak table 160 cm", 40, 40, 210.0, 8400.0),
    ];
    let bolts: &[(&str, u32, u32, f64, f64)] = &[
        ("Hex bolt M8 x 40", 50000, 50000, 0.04, 2000.0),
        ("Washer M8", 50000, 50000, 0.01, 550.0),
    ];
    let list = [
        ("papers that agree", base(0), vec![]),
        (
            "weights in pounds and kilograms",
            Facts {
                weight: ("2,310 kg", "5,092.7 lbs"),
                ..base(1)
            },
            vec![],
        ),
        (
            "20 chairs missing",
            Facts {
                lines: chairs,
                total: 22800.0,
                buyer: "Muster Möbel GmbH",
                consignee: "MUSTER MOBEL GMBH",
                number: "88/2026",
                packed_for: "88/2026",
                currency: "EUR",
                weight: ("3,900 kg", "3,900 kg"),
                packages: (68, 68),
                ..base(2)
            },
            vec!["quantity"],
        ),
        (
            "weight and packages differ",
            Facts {
                weight: ("2,310 kg", "2,130 kg"),
                packages: (150, 148),
                ..base(0)
            },
            vec!["packages", "weight"],
        ),
        (
            "mistyped container, freight on the wrong side",
            Facts {
                term: "CIF",
                place: "Rotterdam",
                container: "CSQU 305483 3",
                lines: lamps,
                total: 9680.0,
                number: "LX-77",
                packed_for: "LX-77",
                ..base(1)
            },
            vec!["container", "freight"],
        ),
        (
            "line and total miscalculated",
            Facts {
                lines: bolts,
                total: 2500.0,
                number: "B-5512",
                packed_for: "B-5512",
                ..base(2)
            },
            vec!["line-amount", "total"],
        ),
        (
            "another company, an old delivery term",
            Facts {
                consignee: "Northwind Sample Trading LLC",
                term: "DAT",
                place: "Hamburg",
                freight: "prepaid",
                ..base(0)
            },
            vec!["consignee", "delivery-term"],
        ),
        (
            "packing list of another invoice",
            Facts {
                packed_for: "SC-2014",
                ..base(1)
            },
            vec!["invoice-number"],
        ),
        (
            "consigned to order of a bank",
            Facts {
                consignee: "To order of Example Bank NV",
                ..base(2)
            },
            vec![],
        ),
    ];
    list.into_iter()
        .map(|(name, facts, expected)| {
            let (invoice, packing, lading) = papers(&facts);
            Shipment {
                name,
                invoice,
                packing,
                lading,
                expected,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    fn read_of(fields: &[(&str, &str)], lines: &[(&str, f64, f64, f64)]) -> Read {
        Read {
            fields: fields
                .iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect(),
            lines: lines
                .iter()
                .map(|(g, q, p, a)| Line {
                    goods: g.to_string(),
                    quantity: *q,
                    price: *p,
                    amount: *a,
                })
                .collect(),
            unread: vec![],
        }
    }

    #[test]
    fn container_numbers_and_weights() {
        for ok in [
            "CSQU3054383",
            "CSQU 305438 3",
            "MSKU 907032 3",
            "TGHU 759933 0",
        ] {
            assert!(container_ok(ok), "{ok}");
        }
        for bad in [
            "CSQU3054384",
            "CSQU3054833",
            "CSQ3054383",
            "",
            "ÀSQU3054383",
        ] {
            assert!(!container_ok(bad), "{bad}");
        }
        let in_text = container_in("Container CSQU 305438 3 with 150 pallets");
        assert_eq!(in_text.as_deref(), Some("CSQU 305438 3"));
        assert_eq!(container_in("Container CSQU 3054"), None);
        assert_eq!(kilograms("2,310 kg"), Some(2310.0));
        assert!((kilograms("5,092.7 lbs").unwrap() - 2310.0).abs() < 0.1);
        assert_eq!(kilograms("2.31 MT"), Some(2310.0));
        assert_eq!(term_in("Fob Ho Chi Minh City, Incoterms 2020"), "FOB");
        assert_eq!(term_in("free delivery"), "FREE DELIVERY");
        assert_eq!(
            split_goods("300 x Oak chair, unit price 48.00"),
            (Some(300.0), "Oak chair")
        );
        assert_eq!(split_goods("Hex bolt M8 x 40"), (None, "Hex bolt M8 x 40"));
        assert_eq!(
            split_goods("Stoneware mug 350 ml: 2,400 units"),
            (None, "Stoneware mug 350 ml")
        );
    }

    #[test]
    fn differences_are_found_by_code() {
        let invoice = read_of(
            &[
                ("number", "A1"),
                ("buyer", "Example Home BV"),
                ("delivery_term", "CIF"),
                ("total", "110.00"),
            ],
            &[
                ("Mug", 10.0, 5.0, 50.0),
                ("Plate", 10.0, 5.0, 51.0),
                ("Bowl", 1.0, 9.0, 9.0),
            ],
        );
        let packing = read_of(
            &[
                ("invoice_number", "A1"),
                ("packages", "3 cartons"),
                ("gross_weight", "100 kg"),
            ],
            &[("Mug", 8.0, 0.0, 0.0), ("Plate", 10.0, 0.0, 0.0)],
        );
        let lading = read_of(
            &[
                ("consignee", "EXAMPLE HOME B.V."),
                ("packages", "3"),
                ("gross_weight", "100.3 kg"),
                ("container", "CSQU3054383"),
                ("freight", "Freight collect"),
            ],
            &[],
        );
        let codes: Vec<_> = compare(&invoice, &packing, &lading)
            .iter()
            .map(|f| f.code)
            .collect();
        assert_eq!(codes, ["quantity", "line-amount", "not-packed", "freight"]);
    }

    #[test]
    fn a_value_without_a_real_quote_is_left_for_a_person() {
        let doc = "BILL OF LADING\nConsignee: Example Home BV\nFreight collect\n";
        let empty = json!({"answer": "", "proof": ""});
        let llm = Scripted::new().json(json!({
            "consignee": {"answer": "Example Home BV", "proof": "Consignee: Example Home BV"},
            "freight": {"answer": "prepaid", "proof": "Freight collect"},
            "container": {"answer": "CSQU3054383", "proof": "Container CSQU3054383"},
            "packages": empty, "gross_weight": empty
        }));
        let r = read(&llm, Paper::BillOfLading, doc).unwrap();
        assert_eq!(
            r.fields,
            [("consignee".to_string(), "Example Home BV".to_string())]
        );
        assert_eq!(
            r.unread,
            ["container", "packages", "gross_weight", "freight"]
        );
        let findings = compare(&Read::default(), &Read::default(), &r);
        assert_eq!(findings.len(), 4);
        assert!(findings.iter().all(|f| f.code == "unread"));
    }

    #[test]
    fn an_unusable_answer_leaves_everything_to_a_person() {
        let r = read(&Scripted::new().text("sorry"), Paper::PackingList, "Mug 5").unwrap();
        assert_eq!(
            r.unread,
            ["lines", "invoice_number", "packages", "gross_weight"]
        );
        assert!(r.fields.is_empty() && r.lines.is_empty());
    }

    #[test]
    fn numbers_in_lines_must_be_printed_in_the_document() {
        let doc = "Mug | 1,200 pcs\n";
        let f = json!({"answer": "", "proof": ""});
        let answer = |q: &str| json!({"invoice_number": f, "packages": f, "gross_weight": f, "lines": [{"goods": "Mug", "quantity": q}]});
        let r = read(
            &Scripted::new().json(answer("1,200 pcs")),
            Paper::PackingList,
            doc,
        )
        .unwrap();
        assert_eq!(r.lines[0].quantity, 1200.0);
        let r = read(
            &Scripted::new().json(answer("1,300")),
            Paper::PackingList,
            doc,
        )
        .unwrap();
        assert!(r.lines.is_empty());
    }
}
