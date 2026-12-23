//! Marketplace listings written from a spec sheet, checked before they go live.
//!
//! The model writes a title, bullet points and a description. Code checks the title length and its
//! keywords, that every number in the copy is on the spec sheet, that the warranty is stated, and that
//! there is no superlative or medical claim. Vietnam's Advertising Law (2012, Article 8) bans "nhất",
//! "tốt nhất", "số một" and the like without legal proof; marketplaces remove such listings.

use czai::llm::{self, Error, Llm};
use czai::text;
use serde_json::{Value, json};

pub fn products() -> Vec<Value> {
    serde_json::from_str(include_str!("../data/products.json")).expect("products.json")
}

pub const TITLE_MAX: usize = 120;

#[derive(Debug, Clone)]
pub struct Listing {
    pub title: String,
    pub bullets: Vec<String>,
    pub description: String,
}

impl Listing {
    pub fn all_text(&self) -> String {
        format!(
            "{}\n{}\n{}",
            self.title,
            self.bullets.join("\n"),
            self.description
        )
    }
}

/// Words that claim to be the best or to cure. Matched as whole words, accents included.
const BANNED: &[(&str, &str)] = &[
    ("nhất", "superlative"),
    ("số 1", "superlative"),
    ("số một", "superlative"),
    ("hàng đầu", "superlative"),
    ("vô địch", "superlative"),
    ("100%", "absolute claim"),
    ("tuyệt đối", "absolute claim"),
    ("vĩnh viễn", "absolute claim"),
    ("chữa", "medical claim"),
    ("điều trị", "medical claim"),
    ("khỏi bệnh", "medical claim"),
    ("diệt virus", "medical claim"),
    ("kháng khuẩn", "health claim needing proof"),
];

fn plain(s: &str) -> String {
    format!(
        " {} ",
        text::nfc(&s.to_lowercase())
            .split(|c: char| !c.is_alphanumeric() && c != '%')
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    )
}

pub fn check(listing: &Listing, product: &Value) -> Vec<String> {
    let mut problems = Vec::new();
    let chars = listing.title.chars().count();
    if chars > TITLE_MAX {
        problems.push(format!("title is {chars} characters (max {TITLE_MAX})"));
    }
    for k in product["keywords"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        if !text::fold(&listing.title).contains(&text::fold(k)) {
            problems.push(format!("title lacks the keyword \"{k}\""));
        }
    }
    let brand = product["brand"].as_str().unwrap_or_default();
    if !listing.title.contains(brand) {
        problems.push(format!("title lacks the brand \"{brand}\""));
    }
    let sheet = product.to_string();
    let allowed = text::numbers_in(&sheet);
    let all = listing.all_text();
    let mut stray: Vec<String> = text::numbers_in(&all)
        .into_iter()
        .filter(|n| !allowed.iter().any(|a| (a - n).abs() < 1e-9))
        .map(|n| n.to_string())
        .collect();
    stray.dedup();
    if !stray.is_empty() {
        problems.push(format!(
            "numbers not on the spec sheet: {}",
            stray.join(", ")
        ));
    }
    let months = product["warranty_months"].as_u64().unwrap_or(0) as f64;
    let mentions_warranty =
        text::fold(&all).contains("bao hanh") && text::numbers_in(&all).contains(&months);
    if !mentions_warranty {
        problems.push(format!("warranty ({months} months) not stated"));
    }
    let p = plain(&all);
    for (word, kind) in BANNED {
        if p.contains(&plain(word)) {
            problems.push(format!("{kind}: \"{word}\""));
        }
    }
    if !(3..=6).contains(&listing.bullets.len()) {
        problems.push(format!(
            "{} bullet points (3 to 6 expected)",
            listing.bullets.len()
        ));
    }
    problems
}

const SYSTEM: &str = "You write product listings for Vietnamese marketplaces (Shopee, Lazada, Tiki). Write in Vietnamese. \
Title: brand, product type and the main specs, at most 120 characters. Then 3 to 5 bullet points and a description of 2 or 3 \
sentences. Use only facts from the spec sheet and copy numbers exactly. State the warranty. Do not use superlatives (nhất, \
số 1, hàng đầu), absolute claims (100%, tuyệt đối) or health claims (kháng khuẩn, diệt virus, chữa bệnh).";

pub fn write(llm: &dyn Llm, product: &Value) -> Result<(Listing, Vec<String>), Error> {
    let schema = json!({
        "type": "object",
        "properties": {
            "title": {"type": "string"},
            "bullets": {"type": "array", "items": {"type": "string"}},
            "description": {"type": "string"}
        },
        "required": ["title", "bullets", "description"],
        "additionalProperties": false
    });
    let v = llm::ask_json(
        llm,
        SYSTEM,
        &format!(
            "Spec sheet:\n{}",
            serde_json::to_string_pretty(product).unwrap_or_default()
        ),
        &schema,
    )?;
    let listing = Listing {
        title: v["title"].as_str().unwrap_or_default().trim().to_string(),
        bullets: v["bullets"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|b| {
                b.trim()
                    .trim_start_matches(['-', '•', '*'])
                    .trim()
                    .to_string()
            })
            .collect(),
        description: v["description"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .to_string(),
    };
    let problems = check(&listing, product);
    Ok((listing, problems))
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    fn good() -> Listing {
        Listing {
            title:
                "Nồi chiên không dầu Mẫu Bếp Việt 5,5 lít 1700 W, chống dính 2 lớp, hẹn giờ 60 phút"
                    .into(),
            bullets: vec![
                "Dung tích 5,5 lít cho gia đình 4–6 người".into(),
                "Nhiệt độ 80–200 °C".into(),
                "Bảo hành 12 tháng".into(),
            ],
            description: "Nồi chiên không dầu dung tích 5,5 lít, công suất 1700 W.".into(),
        }
    }

    #[test]
    fn a_listing_built_from_the_sheet_passes_except_invented_numbers() {
        let p = &products()[0];
        let problems = check(&good(), p);
        // "4–6 người" is not on the sheet: even a plausible number is flagged.
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains('4') && problems[0].contains('6'));
    }

    #[test]
    fn superlatives_and_health_claims_are_flagged() {
        let p = &products()[1];
        let mut l = good();
        l.title = "Máy lọc không khí Mẫu AirSạch HEPA H13 tốt nhất, diệt virus 100%".into();
        let problems = check(&l, p);
        for wanted in ["superlative", "medical claim", "absolute claim"] {
            assert!(
                problems.iter().any(|x| x.contains(wanted)),
                "{wanted}: {problems:?}"
            );
        }
    }

    #[test]
    fn long_titles_and_missing_warranty_are_flagged() {
        let p = &products()[2];
        let l = Listing {
            title: format!(
                "Bình giữ nhiệt Mẫu Gia Dụng An 750 ml {}",
                "rất tiện ".repeat(12)
            ),
            bullets: vec!["a".into(), "b".into(), "c".into()],
            description: String::new(),
        };
        let problems = check(&l, p);
        assert!(problems.iter().any(|x| x.contains("characters")));
        assert!(problems.iter().any(|x| x.contains("warranty")));
    }

    #[test]
    fn the_model_output_is_checked() {
        let llm = Scripted::new()
            .json(json!({"title": "Nồi chiên số 1 Việt Nam", "bullets": ["x"], "description": ""}));
        let (_, problems) = write(&llm, &products()[0]).unwrap();
        assert!(problems.iter().any(|p| p.contains("superlative")));
        assert!(problems.iter().any(|p| p.contains("keyword")));
    }
}
