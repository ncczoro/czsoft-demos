//! Chat order taker: a customer's message becomes order lines from the catalogue.
//!
//! The model only reads the message: which products were mentioned, how many, in which unit. Code
//! then finds each product in the catalogue, converts units ("10 kg đường" → 10 packs of 1 kg), prices
//! the order and decides what to ask back. A product the model invents never reaches the order.

use czai::llm::{self, Error, Llm};
use czai::text;
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct Product {
    pub sku: String,
    pub name: String,
    pub aliases: Vec<String>,
    pub unit: String,
    pub price: i64,
    /// Other units and how many of them make one selling unit: {"lon": 24}.
    pub sizes: BTreeMap<String, f64>,
}

pub fn catalog() -> Vec<Product> {
    let raw: Value =
        serde_json::from_str(include_str!("../data/catalog.json")).expect("catalog.json");
    raw.as_array()
        .expect("array")
        .iter()
        .map(|p| Product {
            sku: p["sku"].as_str().unwrap_or_default().into(),
            name: p["name"].as_str().unwrap_or_default().into(),
            aliases: p["aliases"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect(),
            unit: p["unit"].as_str().unwrap_or_default().into(),
            price: p["price"].as_i64().unwrap_or_default(),
            sizes: p["sizes"]
                .as_object()
                .into_iter()
                .flatten()
                .map(|(k, v)| (k.clone(), v.as_f64().unwrap_or(1.0)))
                .collect(),
        })
        .collect()
}

/// What the model read from the message.
#[derive(Clone, Debug, PartialEq)]
pub struct Mention {
    pub text: String,
    pub quantity: f64,
    pub unit: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub sku: String,
    pub name: String,
    pub quantity: i64,
    pub unit: String,
    pub amount: i64,
}

/// Something the shop must ask the customer before confirming.
#[derive(Clone, Debug, PartialEq)]
pub enum Question {
    NotInCatalog(String),
    Which(String, Vec<String>),
    Quantity(String),
    Unit(String, String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Order {
    pub is_order: bool,
    pub lines: Vec<Line>,
    pub questions: Vec<Question>,
}

impl Order {
    pub fn total(&self) -> i64 {
        self.lines.iter().map(|l| l.amount).sum()
    }

    /// SKU → quantity, for comparing with an expected order.
    pub fn quantities(&self) -> BTreeMap<String, i64> {
        let mut out = BTreeMap::new();
        for line in &self.lines {
            *out.entry(line.sku.clone()).or_insert(0) += line.quantity;
        }
        out
    }
}

pub fn schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "is_order": {"type": "boolean"},
            "items": {"type": "array", "items": {
                "type": "object",
                "properties": {
                    "text": {"type": "string"},
                    "quantity": {"type": "number"},
                    "unit": {"type": "string"}
                },
                "required": ["text", "quantity", "unit"],
                "additionalProperties": false
            }}
        },
        "required": ["is_order", "items"],
        "additionalProperties": false
    })
}

pub const SYSTEM: &str = "You read chat messages sent to a Vietnamese grocery shop. Return JSON.
- is_order: true only if the customer is asking to buy something now.
- items: one entry per product the customer wants. text = the product words exactly as the customer wrote them, without the quantity or unit. quantity = the number they asked for. unit = the unit word they used (thùng, két, chai, lon, gói, bao, kg, ký, lốc, hộp, vỉ, quả, cuộn, túi…) or \"\" if none.
- Never add a product the customer did not mention. Never convert units yourself.
Example: \"cho em 6 hộp sữa với 2 bao gạo\" → {\"is_order\": true, \"items\": [{\"text\": \"sữa\", \"quantity\": 6, \"unit\": \"hộp\"}, {\"text\": \"gạo\", \"quantity\": 2, \"unit\": \"bao\"}]}";

/// Ask the model what the message mentions.
pub fn read_message(llm: &dyn Llm, message: &str) -> Result<(bool, Vec<Mention>), Error> {
    let value = llm::ask_json(llm, SYSTEM, message, &schema())?;
    let mentions = value["items"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|item| Mention {
            text: item["text"].as_str().unwrap_or_default().trim().to_string(),
            quantity: item["quantity"].as_f64().unwrap_or(0.0),
            unit: item["unit"].as_str().unwrap_or_default().trim().to_string(),
        })
        .collect();
    Ok((value["is_order"].as_bool().unwrap_or(false), mentions))
}

/// How well the mention's words match a catalogue phrase: share of the mention's words found, plus
/// a small bonus for covering the phrase.
fn phrase_score(mention: &[String], phrase: &[String]) -> f64 {
    if mention.is_empty() || phrase.is_empty() {
        return 0.0;
    }
    // An exact word counts fully; a one-letter typo in a long word ("nuoc suio") counts 0.7, so a
    // typo alone never beats a real word ("trung" vs "trang").
    let word_score = |w: &str| {
        if phrase.iter().any(|p| p == w) {
            1.0
        } else if w.len() >= 5
            && phrase
                .iter()
                .any(|p| p.len() >= 5 && text::levenshtein(w, p) <= 1)
        {
            0.7
        } else {
            0.0
        }
    };
    let found: f64 = mention.iter().map(|w| word_score(w)).sum();
    let covered = phrase
        .iter()
        .filter(|p| mention.iter().any(|w| w == *p))
        .count() as f64;
    found / mention.len() as f64 + 0.1 * covered / phrase.len() as f64
}

pub enum Match {
    One(usize),
    Several(Vec<usize>),
    None,
}

/// Find the product a customer meant. Close scores mean the shop must ask which one.
pub fn find_product(catalog: &[Product], mention: &str) -> Match {
    let words = text::words(mention);
    let mut scored: Vec<(usize, f64)> = catalog
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let best = std::iter::once(&p.name)
                .chain(&p.aliases)
                .map(|phrase| phrase_score(&words, &text::words(phrase)))
                .fold(0.0, f64::max);
            (i, best)
        })
        .filter(|(_, s)| *s >= 0.75)
        .collect();
    scored.sort_by(|a, b| b.1.total_cmp(&a.1));
    match scored.as_slice() {
        [] => Match::None,
        [(i, _)] => Match::One(*i),
        [(i, top), rest @ ..] => {
            let close: Vec<usize> = rest
                .iter()
                .filter(|(_, s)| top - s < 0.08)
                .map(|(j, _)| *j)
                .collect();
            if close.is_empty() {
                Match::One(*i)
            } else {
                Match::Several(std::iter::once(*i).chain(close).collect())
            }
        }
    }
}

fn unit_key(unit: &str) -> String {
    match text::fold(unit).trim() {
        "ket" => "thung".into(),
        "ky" | "kilo" | "kgs" => "kg".into(),
        "lit" | "l" => "lit".into(),
        other => other.to_string(),
    }
}

/// How many selling units the customer asked for, or a question when the unit does not fit.
fn selling_quantity(product: &Product, mention: &Mention) -> Result<i64, Question> {
    if mention.quantity <= 0.0 || mention.quantity > 1000.0 {
        return Err(Question::Quantity(mention.text.clone()));
    }
    let unit = unit_key(&mention.unit);
    let per_unit = if unit.is_empty() || unit == unit_key(&product.unit) {
        1.0
    } else if let Some((_, size)) = product.sizes.iter().find(|(k, _)| unit_key(k) == unit) {
        *size
    } else {
        return Err(Question::Unit(product.name.clone(), mention.unit.clone()));
    };
    let units = mention.quantity / per_unit;
    if (units - units.round()).abs() > 1e-9 || units < 1.0 {
        return Err(Question::Unit(product.name.clone(), mention.unit.clone()));
    }
    Ok(units.round() as i64)
}

/// Turn mentions into priced lines and questions. No model involved.
pub fn build_order(catalog: &[Product], is_order: bool, mentions: &[Mention]) -> Order {
    let mut order = Order {
        is_order,
        ..Order::default()
    };
    if !is_order {
        return order;
    }
    for mention in mentions {
        match find_product(catalog, &mention.text) {
            Match::None => order
                .questions
                .push(Question::NotInCatalog(mention.text.clone())),
            Match::Several(options) => order.questions.push(Question::Which(
                mention.text.clone(),
                options.iter().map(|&i| catalog[i].name.clone()).collect(),
            )),
            Match::One(i) => {
                let product = &catalog[i];
                match selling_quantity(product, mention) {
                    Err(q) => order.questions.push(q),
                    Ok(quantity) => order.lines.push(Line {
                        sku: product.sku.clone(),
                        name: product.name.clone(),
                        quantity,
                        unit: product.unit.clone(),
                        amount: quantity * product.price,
                    }),
                }
            }
        }
    }
    order
}

/// The message the shop sends back, written by code from the order.
pub fn reply(order: &Order) -> String {
    if !order.is_order {
        return "Tin nhắn này không phải đơn đặt hàng; chuyển cho nhân viên trả lời.".into();
    }
    let mut out = Vec::new();
    if !order.lines.is_empty() {
        out.push("Shop xác nhận đơn:".to_string());
        for line in &order.lines {
            out.push(format!(
                "- {} {} {}: {}",
                line.quantity,
                line.unit,
                line.name,
                text::format_vnd(line.amount)
            ));
        }
        out.push(format!("Tổng cộng: {}", text::format_vnd(order.total())));
    }
    for q in &order.questions {
        out.push(match q {
            Question::NotInCatalog(t) => {
                format!("Shop chưa có \"{t}\". Anh/chị muốn chọn sản phẩm khác không?")
            }
            Question::Which(t, options) => {
                format!("\"{t}\" là loại nào ạ: {}?", options.join(" / "))
            }
            Question::Quantity(t) => format!("Anh/chị kiểm tra lại số lượng \"{t}\" giúp shop ạ."),
            Question::Unit(name, unit) => {
                format!("{name} không bán lẻ theo \"{unit}\". Anh/chị lấy theo đơn vị nào ạ?")
            }
        });
    }
    out.join("\n")
}

/// Read a message and build its order.
pub fn take_order(llm: &dyn Llm, catalog: &[Product], message: &str) -> Result<Order, Error> {
    let (is_order, mentions) = read_message(llm, message)?;
    Ok(build_order(catalog, is_order, &mentions))
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    fn mention(text: &str, quantity: f64, unit: &str) -> Mention {
        Mention {
            text: text.into(),
            quantity,
            unit: unit.into(),
        }
    }

    fn skus(order: &Order) -> Vec<(String, i64)> {
        order.quantities().into_iter().collect()
    }

    #[test]
    fn matches_products_typed_without_accents() {
        let order = build_order(
            &catalog(),
            true,
            &[
                mention("nuoc suoi", 2.0, "thung"),
                mention("mi tom chua cay", 3.0, "thùng"),
            ],
        );
        assert_eq!(
            skus(&order),
            vec![("MI-TCC".into(), 3), ("NS500".into(), 2)]
        );
        assert_eq!(order.total(), 2 * 96_000 + 3 * 120_000);
    }

    #[test]
    fn converts_units_and_asks_when_they_do_not_divide() {
        let c = catalog();
        let order = build_order(
            &c,
            true,
            &[
                mention("đường", 10.0, "kg"),
                mention("bia", 48.0, "lon"),
                mention("gạo", 15.0, "ký"),
            ],
        );
        assert_eq!(
            skus(&order),
            vec![
                ("BIA330".into(), 2),
                ("DUONG1".into(), 10),
                ("GAO5".into(), 3)
            ]
        );
        let order = build_order(
            &c,
            true,
            &[mention("gạo", 7.0, "kg"), mention("bia", 10.0, "lon")],
        );
        assert!(order.lines.is_empty());
        assert_eq!(order.questions.len(), 2);
    }

    #[test]
    fn asks_which_product_when_the_words_fit_several() {
        let order = build_order(&catalog(), true, &[mention("nước", 2.0, "thùng")]);
        match &order.questions[0] {
            Question::Which(_, options) => assert!(options.len() >= 2),
            other => panic!("expected a question, got {other:?}"),
        }
        assert!(order.lines.is_empty());
    }

    #[test]
    fn never_orders_a_product_the_shop_does_not_sell() {
        let order = build_order(&catalog(), true, &[mention("nước tăng lực", 1.0, "thùng")]);
        assert_eq!(
            order.questions,
            vec![Question::NotInCatalog("nước tăng lực".into())]
        );
        assert!(reply(&order).contains("chưa có"));
    }

    #[test]
    fn a_typo_never_beats_a_real_word() {
        let order = build_order(
            &catalog(),
            true,
            &[
                mention("trứng", 20.0, "quả"),
                mention("nuoc khoan", 1.0, "thùng"),
            ],
        );
        assert_eq!(
            skus(&order),
            vec![("NS500".into(), 1), ("TRUNG10".into(), 2)]
        );
    }

    #[test]
    fn rejects_impossible_quantities() {
        let order = build_order(
            &catalog(),
            true,
            &[
                mention("bia", 0.0, "thùng"),
                mention("bia", 5000.0, "thùng"),
            ],
        );
        assert!(order.lines.is_empty());
        assert_eq!(order.questions.len(), 2);
    }

    #[test]
    fn model_output_is_checked_before_use() {
        let llm = Scripted::new()
            .json(json!({"is_order": true, "items": [{"text": "bia", "quantity": "two", "unit": "thùng"}]}))
            .json(json!({"is_order": true, "items": [{"text": "bia", "quantity": 2, "unit": "thùng"}]}));
        assert!(take_order(&llm, &catalog(), "2 thùng bia").is_err());
        let order = take_order(&llm, &catalog(), "2 thùng bia").unwrap();
        assert_eq!(order.lines[0].amount, 760_000);
        assert!(llm.requests()[1].schema.is_some());
    }

    #[test]
    fn questions_and_chit_chat_are_not_orders() {
        let llm = Scripted::new().json(json!({"is_order": false, "items": []}));
        let order = take_order(&llm, &catalog(), "Mấy giờ shop đóng cửa?").unwrap();
        assert!(!order.is_order && order.lines.is_empty());
        assert!(reply(&order).contains("không phải đơn"));
    }

    #[test]
    fn the_sample_messages_have_valid_expectations() {
        let messages: Value = serde_json::from_str(include_str!("../data/messages.json")).unwrap();
        let c = catalog();
        for m in messages.as_array().unwrap() {
            for sku in m["expect"].as_object().unwrap().keys() {
                assert!(c.iter().any(|p| &p.sku == sku), "unknown SKU {sku}");
            }
        }
    }
}
