//! Supplier form from free text, with every value quoted from the source.
//!
//! The model fills eight fields and, for each, copies the passage it took the value from. Code
//! accepts a value only if that passage is in the source word for word, the value is in the passage,
//! and the value has the right shape (tax code, phone, e-mail, account number). Anything else is
//! left blank and listed for a person, so nothing on the form is made up.

use czai::llm::{self, Error, Llm};
use czai::text;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub const FIELDS: [&str; 8] = [
    "company_name",
    "tax_code",
    "address",
    "representative",
    "phone",
    "email",
    "bank_account",
    "bank_name",
];

static TAX_CODE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\d{10}(-\d{3})?$").expect("regex"));
static EMAIL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[\w.+-]+@[\w-]+(\.[\w-]+)+$").expect("regex"));

#[derive(Clone, Debug, PartialEq)]
pub enum Field {
    /// Accepted, normalised value.
    Filled(String),
    /// Not in the document: ask the supplier.
    Missing,
    /// The model gave something that failed a check: a person decides.
    Rejected(String),
}

pub fn schema() -> Value {
    let field = json!({
        "type": "object",
        "properties": {"value": {"type": "string"}, "quote": {"type": "string"}},
        "required": ["value", "quote"],
        "additionalProperties": false
    });
    let properties: serde_json::Map<String, Value> = FIELDS
        .iter()
        .map(|f| (f.to_string(), field.clone()))
        .collect();
    json!({"type": "object", "properties": properties, "required": FIELDS, "additionalProperties": false})
}

const SYSTEM: &str = "You copy supplier registration details into a form. For each field give value (as written) and quote \
(the exact words of the document that contain the value, copied character for character). If the document does not \
contain a field, give empty strings. Fields: company_name (without notes in brackets), tax_code (mã số thuế, MST), \
address, representative (person's name only, without ông/bà/chị), phone, email, bank_account (account number), bank_name.";

fn digits(s: &str) -> String {
    s.chars().filter(char::is_ascii_digit).collect()
}

/// Check one field's shape and return its normalised value.
pub fn normalise(field: &str, value: &str) -> Result<String, String> {
    let value = value.trim();
    match field {
        "tax_code" => {
            let v: String = value
                .chars()
                .filter(|c| c.is_ascii_digit() || *c == '-')
                .collect();
            if TAX_CODE.is_match(&v) {
                Ok(v)
            } else {
                Err(format!(
                    "\"{value}\" is not a 10-digit tax code (or 10-3 for a branch)"
                ))
            }
        }
        "phone" => {
            let d = digits(value);
            let ok = if value.trim_start().starts_with("+84") {
                (11..=12).contains(&d.len())
            } else {
                d.starts_with('0') && (10..=11).contains(&d.len())
            };
            if ok {
                Ok(if value.trim_start().starts_with('+') {
                    format!("+{d}")
                } else {
                    d
                })
            } else {
                Err(format!("\"{value}\" is not a Vietnamese phone number"))
            }
        }
        "email" => {
            let value = value.trim_end_matches(['.', ',', ';']);
            if EMAIL.is_match(value) {
                Ok(value.to_lowercase())
            } else {
                Err(format!("\"{value}\" is not an e-mail address"))
            }
        }
        "bank_account" => {
            let d = digits(value);
            if (6..=20).contains(&d.len())
                && value
                    .chars()
                    .all(|c| c.is_ascii_digit() || c == ' ' || c == '.' || c == '-')
            {
                Ok(d)
            } else {
                Err(format!("\"{value}\" is not an account number"))
            }
        }
        // Notes in brackets ("(chi nhánh)", "(DỮ LIỆU MẪU)") are not part of a name.
        "company_name" => {
            let name = value.split('(').next().unwrap_or_default().trim();
            if name.chars().count() < 2 {
                Err("too short".into())
            } else {
                Ok(name.to_string())
            }
        }
        _ if value.chars().count() < 2 => Err("too short".into()),
        _ => Ok(value.to_string()),
    }
}

/// Accept or reject what the model said about one field.
pub fn check(source: &str, field: &str, value: &str, quote: &str) -> Field {
    if value.trim().is_empty() {
        return Field::Missing;
    }
    if !text::contains_quote(source, quote) {
        return Field::Rejected(format!("quote not found in the document: \"{quote}\""));
    }
    let in_quote = text::contains_quote(quote, value)
        || (!digits(value).is_empty() && digits(quote).contains(&digits(value)));
    if !in_quote {
        return Field::Rejected(format!("value \"{value}\" is not in its quote"));
    }
    match normalise(field, value) {
        Ok(v) => Field::Filled(v),
        Err(why) => Field::Rejected(why),
    }
}

pub fn extract(llm: &dyn Llm, document: &str) -> Result<Vec<(String, Field)>, Error> {
    let v = llm::ask_json(llm, SYSTEM, document, &schema())?;
    Ok(FIELDS
        .iter()
        .map(|f| {
            let value = v[*f]["value"].as_str().unwrap_or_default();
            let quote = v[*f]["quote"].as_str().unwrap_or_default();
            (f.to_string(), check(document, f, value, quote))
        })
        .collect())
}

/// Does an accepted value match the expected one? Text fields compare folded.
pub fn same(field: &str, got: &Field, expected: &str) -> bool {
    match got {
        Field::Filled(v) => match field {
            "company_name" | "address" | "representative" | "bank_name" => {
                text::fold(v).trim_end_matches('.') == text::fold(expected).trim_end_matches('.')
            }
            _ => v == expected,
        },
        Field::Missing | Field::Rejected(_) => expected.is_empty(),
    }
}

pub fn documents() -> Vec<(String, Value)> {
    let raw: Value =
        serde_json::from_str(include_str!("../data/documents.json")).expect("documents.json");
    raw.as_array()
        .expect("array")
        .iter()
        .map(|d| {
            (
                d["text"].as_str().unwrap_or_default().to_string(),
                d["truth"].clone(),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    fn answer(pairs: &[(&str, &str, &str)]) -> Value {
        let mut v = json!({});
        for f in FIELDS {
            v[f] = json!({"value": "", "quote": ""});
        }
        for (f, value, quote) in pairs {
            v[*f] = json!({"value": value, "quote": quote});
        }
        v
    }

    #[test]
    fn accepts_quoted_and_well_formed_values() {
        let (doc, _) = &documents()[0];
        let llm = Scripted::new().json(answer(&[
            ("tax_code", "0000000011", "Mã số thuế: 0000000011"),
            ("phone", "0901 000 111", "Điện thoại 0901 000 111"),
            (
                "bank_account",
                "0000 1111 2222",
                "Tài khoản số 0000 1111 2222",
            ),
        ]));
        let form = extract(&llm, doc).unwrap();
        assert_eq!(form[1].1, Field::Filled("0000000011".into()));
        assert_eq!(form[4].1, Field::Filled("0901000111".into()));
        assert_eq!(form[6].1, Field::Filled("000011112222".into()));
        assert_eq!(form[0].1, Field::Missing);
    }

    #[test]
    fn a_value_without_a_real_quote_is_rejected() {
        let (doc, _) = &documents()[0];
        // Invented quote, and a value that is not in its quote.
        assert!(matches!(
            check(doc, "tax_code", "0000000099", "Mã số thuế: 0000000099"),
            Field::Rejected(_)
        ));
        assert!(matches!(
            check(
                doc,
                "email",
                "sales@hoanggia.example",
                "email ketoan@hoanggia.example"
            ),
            Field::Rejected(_)
        ));
    }

    #[test]
    fn shapes_are_checked() {
        assert!(normalise("tax_code", "000000013").is_err(), "nine digits");
        assert_eq!(
            normalise("tax_code", "0000000012-001").unwrap(),
            "0000000012-001"
        );
        assert_eq!(
            normalise("phone", "+84 236 000 3333").unwrap(),
            "+842360003333"
        );
        assert!(normalise("phone", "12345").is_err());
        assert!(normalise("email", "info@").is_err());
        assert!(normalise("bank_account", "sẽ gửi sau").is_err());
        assert_eq!(
            normalise("email", "info@thienphuc.example.").unwrap(),
            "info@thienphuc.example"
        );
        assert_eq!(
            normalise("company_name", "Công ty TNHH Mẫu Hoàng Gia (DỮ LIỆU MẪU)").unwrap(),
            "Công ty TNHH Mẫu Hoàng Gia"
        );
    }

    #[test]
    fn a_nine_digit_tax_code_goes_to_a_person() {
        let (doc, truth) = &documents()[2];
        let field = check(doc, "tax_code", "000000013", "MST: 000000013");
        assert!(matches!(field, Field::Rejected(_)));
        assert!(same(
            "tax_code",
            &field,
            truth["tax_code"].as_str().unwrap()
        ));
    }
}
