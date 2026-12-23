//! Quotation comparison: three suppliers, three ways of writing a price.
//!
//! One quotes per box of five reams, one includes VAT, one leaves an item out. The model reads each
//! quote into the same fields; code checks that every number it reports is written in the quote,
//! converts everything to the requested unit before VAT, adds VAT and delivery, and ranks only the
//! complete quotes.

use czai::llm::{self, Error, Llm};
use czai::text;
use serde_json::{Value, json};

#[derive(Clone, Debug)]
pub struct Item {
    pub code: String,
    pub name: String,
    pub unit: String,
    pub qty: i64,
}

pub fn request() -> Vec<Item> {
    let raw: Value =
        serde_json::from_str(include_str!("../data/request.json")).expect("request.json");
    raw["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|i| Item {
            code: i["code"].as_str().unwrap_or_default().into(),
            name: i["name"].as_str().unwrap_or_default().into(),
            unit: i["unit"].as_str().unwrap_or_default().into(),
            qty: i["qty"].as_i64().unwrap_or(0),
        })
        .collect()
}

pub fn quotes() -> Vec<(String, String)> {
    let raw: Value =
        serde_json::from_str(include_str!("../data/quotes.json")).expect("quotes.json");
    raw.as_array()
        .expect("array")
        .iter()
        .map(|q| {
            (
                q["supplier"].as_str().unwrap_or_default().to_string(),
                q["text"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect()
}

/// A quote as the model read it.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    pub vat_included: bool,
    pub vat_rate: f64,
    pub delivery_fee: f64,
    /// (item code, price as written, how many requested units that price buys)
    pub lines: Vec<(String, f64, f64)>,
}

pub fn schema(items: &[Item]) -> Value {
    let codes: Vec<&str> = items.iter().map(|i| i.code.as_str()).collect();
    json!({
        "type": "object",
        "properties": {
            "vat_included": {"type": "boolean"},
            "vat_rate_percent": {"type": "number"},
            "delivery_fee": {"type": "number"},
            "lines": {"type": "array", "items": {
                "type": "object",
                "properties": {
                    "item": {"enum": codes},
                    "price": {"type": "number"},
                    "priced_unit": {"type": "string"}
                },
                "required": ["item", "price", "priced_unit"],
                "additionalProperties": false
            }}
        },
        "required": ["vat_included", "vat_rate_percent", "delivery_fee", "lines"],
        "additionalProperties": false
    })
}

const SYSTEM: &str = "You read a supplier's quotation and report its prices exactly as written. For each requested item the \
supplier prices, give: item = the request code; price = the number written in the quote, in đồng; priced_unit = the words \
after the price that say what it buys, copied exactly (for example \"ram\", \"thùng (5 ram)\", \"hộp 20 cây\"). \
vat_included = true if the quote says prices include VAT. vat_rate_percent = the VAT rate written (e.g. 8). delivery_fee = the \
delivery charge written, 0 if free or not mentioned. Leave out items the supplier does not offer. Do not calculate anything.";

/// How many requested units a price buys, decided by code from the unit words the model copied:
/// "thùng (5 ram)" → 5 reams; "hộp 20 cây" → 1 hộp; "ram" → 1. None when the words do not say.
pub fn units_per_price(priced_unit: &str, request_unit: &str) -> Option<f64> {
    let words = text::words(priced_unit);
    let unit = text::fold(request_unit);
    for pair in words.windows(2) {
        if pair[1] == unit
            && let Ok(n) = pair[0].parse::<f64>()
        {
            return Some(n);
        }
    }
    words.contains(&unit).then_some(1.0)
}

pub fn read_quote(llm: &dyn Llm, items: &[Item], quote: &str) -> Result<Reading, Error> {
    let mut prompt = String::from("Request:\n");
    for i in items {
        prompt.push_str(&format!("- {}: {} (unit: {})\n", i.code, i.name, i.unit));
    }
    prompt.push_str(&format!("\nQuotation:\n{quote}"));
    let v = llm::ask_json(llm, SYSTEM, &prompt, &schema(items))?;
    let mut lines = Vec::new();
    for l in v["lines"].as_array().into_iter().flatten() {
        let code = l["item"].as_str().unwrap_or_default().to_string();
        let priced_unit = l["priced_unit"].as_str().unwrap_or_default();
        if !text::contains_quote(quote, priced_unit) {
            return Err(Error::Invalid(format!(
                "{code}: unit \"{priced_unit}\" is not written in the quote"
            )));
        }
        let unit = items
            .iter()
            .find(|i| i.code == code)
            .map(|i| i.unit.as_str())
            .unwrap_or_default();
        let per = units_per_price(priced_unit, unit).ok_or_else(|| {
            Error::Invalid(format!(
                "{code}: cannot tell how many {unit} \"{priced_unit}\" is"
            ))
        })?;
        lines.push((code, l["price"].as_f64().unwrap_or(0.0), per));
    }
    let reading = Reading {
        vat_included: v["vat_included"].as_bool().unwrap_or(false),
        vat_rate: v["vat_rate_percent"].as_f64().unwrap_or(0.0) / 100.0,
        delivery_fee: v["delivery_fee"].as_f64().unwrap_or(0.0),
        lines,
    };
    verify(&reading, quote)?;
    Ok(reading)
}

/// Every number the model reports must be written in the quote.
pub fn verify(reading: &Reading, quote: &str) -> Result<(), Error> {
    let written = text::numbers_in(quote);
    let present = |x: f64| written.iter().any(|w| (w - x).abs() < 0.5);
    for (code, price, per) in &reading.lines {
        if !present(*price) {
            return Err(Error::Invalid(format!(
                "{code}: price {price} is not written in the quote"
            )));
        }
        if *per != 1.0 && !present(*per) {
            return Err(Error::Invalid(format!(
                "{code}: pack size {per} is not written in the quote"
            )));
        }
        if *price <= 0.0 || *per <= 0.0 {
            return Err(Error::Invalid(format!(
                "{code}: price and pack size must be positive"
            )));
        }
    }
    if reading.vat_rate > 0.0 && !present(reading.vat_rate * 100.0) {
        return Err(Error::Invalid(
            "the VAT rate is not written in the quote".into(),
        ));
    }
    if reading.delivery_fee > 0.0 && !present(reading.delivery_fee) {
        return Err(Error::Invalid(
            "the delivery fee is not written in the quote".into(),
        ));
    }
    Ok(())
}

#[derive(Clone, Debug)]
pub struct Comparison {
    pub supplier: String,
    /// Price per requested unit before VAT, per item code (None when not offered).
    pub unit_prices: Vec<(String, Option<f64>)>,
    pub missing: Vec<String>,
    pub total: f64,
}

/// Same units, same VAT basis, same delivery: computed by code.
pub fn normalise(items: &[Item], supplier: &str, r: &Reading) -> Comparison {
    let mut unit_prices = Vec::new();
    let mut missing = Vec::new();
    let mut before_vat = 0.0;
    for item in items {
        let line = r.lines.iter().find(|(code, _, _)| code == &item.code);
        let price = line.map(|(_, price, per)| {
            let per_unit = price / per;
            if r.vat_included {
                per_unit / (1.0 + r.vat_rate)
            } else {
                per_unit
            }
        });
        match price {
            Some(p) => before_vat += p * item.qty as f64,
            None => missing.push(item.code.clone()),
        }
        unit_prices.push((item.code.clone(), price));
    }
    let total = (before_vat * (1.0 + r.vat_rate)).round() + r.delivery_fee;
    Comparison {
        supplier: supplier.to_string(),
        unit_prices,
        missing,
        total,
    }
}

/// Complete quotes cheapest first, then incomplete ones.
pub fn rank(mut comparisons: Vec<Comparison>) -> Vec<Comparison> {
    comparisons.sort_by(|a, b| {
        a.missing
            .len()
            .min(1)
            .cmp(&b.missing.len().min(1))
            .then(a.total.total_cmp(&b.total))
    });
    comparisons
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    fn reading(vat_included: bool, delivery: f64, lines: &[(&str, f64, f64)]) -> Reading {
        Reading {
            vat_included,
            vat_rate: 0.08,
            delivery_fee: delivery,
            lines: lines
                .iter()
                .map(|(c, p, n)| (c.to_string(), *p, *n))
                .collect(),
        }
    }

    #[test]
    fn puts_every_quote_on_the_same_basis() {
        let items = request();
        let a = normalise(
            &items,
            "A",
            &reading(
                false,
                0.0,
                &[
                    ("A4", 72_000.0, 1.0),
                    ("PEN", 65_000.0, 1.0),
                    ("FOLDER", 4_500.0, 1.0),
                ],
            ),
        );
        let b = normalise(
            &items,
            "B",
            &reading(
                true,
                300_000.0,
                &[
                    ("A4", 378_000.0, 5.0),
                    ("PEN", 70_200.0, 1.0),
                    ("FOLDER", 4_320.0, 1.0),
                ],
            ),
        );
        assert_eq!(a.total, 54_378_000.0);
        assert!(
            (b.unit_prices[0].1.unwrap() - 70_000.0).abs() < 1e-6,
            "378.000 per 5 reams incl. VAT = 70.000 per ream before VAT"
        );
        assert_eq!(b.total, 53_436_000.0);
        let ranked = rank(vec![a, b]);
        assert_eq!(ranked[0].supplier, "B");
    }

    #[test]
    fn an_incomplete_quote_never_wins_on_price() {
        let items = request();
        let c = normalise(
            &items,
            "C",
            &reading(
                false,
                200_000.0,
                &[("A4", 69_000.0, 1.0), ("PEN", 62_000.0, 1.0)],
            ),
        );
        let a = normalise(
            &items,
            "A",
            &reading(
                false,
                0.0,
                &[
                    ("A4", 72_000.0, 1.0),
                    ("PEN", 65_000.0, 1.0),
                    ("FOLDER", 4_500.0, 1.0),
                ],
            ),
        );
        assert_eq!(c.missing, vec!["FOLDER"]);
        assert!(c.total < a.total);
        assert_eq!(rank(vec![c, a])[0].supplier, "A");
    }

    #[test]
    fn numbers_not_written_in_the_quote_are_rejected() {
        let items = request();
        let quote = &quotes()[0].1;
        let invented = json!({"vat_included": false, "vat_rate_percent": 8, "delivery_fee": 0, "lines": [{"item": "A4", "price": 70000, "priced_unit": "ram"}]});
        let honest = json!({"vat_included": false, "vat_rate_percent": 8, "delivery_fee": 0, "lines": [{"item": "A4", "price": 72000, "priced_unit": "ram"}]});
        let llm = Scripted::new().json(invented).json(honest);
        assert!(matches!(
            read_quote(&llm, &items, quote),
            Err(Error::Invalid(_))
        ));
        assert_eq!(
            read_quote(&llm, &items, quote).unwrap().lines[0].1,
            72_000.0
        );
    }

    #[test]
    fn code_not_the_model_decides_pack_sizes() {
        assert_eq!(units_per_price("thùng (5 ram)", "ram"), Some(5.0));
        assert_eq!(
            units_per_price("hộp 20 cây", "hộp"),
            Some(1.0),
            "20 pens is still one box"
        );
        assert_eq!(units_per_price("cái", "cái"), Some(1.0));
        assert_eq!(units_per_price("thùng", "ram"), None);
        let quote = &quotes()[1].1;
        let vague = json!({"vat_included": true, "vat_rate_percent": 8, "delivery_fee": 300000, "lines": [{"item": "A4", "price": 378000, "priced_unit": "thùng"}]});
        let llm = Scripted::new().json(vague);
        assert!(
            read_quote(&llm, &request(), quote).is_err(),
            "a box without its size needs a person"
        );
    }

    #[test]
    fn a_pack_size_must_be_written_too() {
        let quote = "Giấy A4 giá 378.000đ/thùng. Đã gồm VAT 8%.";
        assert!(verify(&reading(true, 0.0, &[("A4", 378_000.0, 5.0)]), quote).is_err());
    }
}
