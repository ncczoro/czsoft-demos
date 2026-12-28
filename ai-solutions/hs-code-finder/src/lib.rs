//! Finds the customs heading (the first four digits of the HS code) for a product described in
//! plain words.
//!
//! Search proposes eight headings, a language model picks one of them and quotes the words that
//! decided it, and code asks the same question again with the list turned around. Only a heading
//! chosen both times, with a real quote, is suggested; everything else goes to a customs broker.

use czai::llm::{self, Error, Llm};
use czai::search::Bm25;
use czai::text::contains_quote;
use serde_json::{Value, json};

pub struct Tariff {
    pub headings: Vec<(String, String)>,
    index: Bm25,
}

impl Default for Tariff {
    fn default() -> Self {
        let data: Value =
            serde_json::from_str(include_str!("../data/headings.json")).expect("valid JSON");
        let headings: Vec<(String, String)> = data
            .as_object()
            .expect("an object")
            .iter()
            .map(|(code, text)| (code.clone(), text.as_str().unwrap_or_default().to_string()))
            .collect();
        let texts: Vec<String> = headings.iter().map(|(_, text)| stem(text)).collect();
        let index = Bm25::new(&texts.iter().map(String::as_str).collect::<Vec<_>>());
        Tariff { headings, index }
    }
}

/// Plurals and singulars meet: "shoes" finds "shoe".
fn stem(text: &str) -> String {
    czai::text::words(text)
        .iter()
        .map(|w| match w.strip_suffix('s') {
            Some(short) if short.len() > 2 && !short.ends_with('s') => short.to_string(),
            _ => w.clone(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

impl Tariff {
    /// The headings whose description shares the most telling words with the product.
    pub fn candidates(&self, product: &str, n: usize) -> Vec<&(String, String)> {
        self.index
            .search(&stem(product), n)
            .into_iter()
            .map(|(i, _)| &self.headings[i])
            .collect()
    }

    pub fn text(&self, code: &str) -> &str {
        self.headings
            .iter()
            .find(|(c, _)| c == code)
            .map_or("", |(_, t)| t)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    /// Chosen twice, for these words of the description.
    Suggested { code: String, because: String },
    /// Needs a customs broker, and why.
    Broker(String),
}

const SYSTEM: &str = "You classify products for customs. Choose the one heading from the list that covers the product \
as a finished article. Look at what the product is and what it is made of, not at words that only describe its use or \
packaging. A heading that names the product beats a heading for its material. In product_words, copy the words after \
\"Product:\" that decided it, character for character; never copy the heading. If no heading in the list fits, choose \
\"none\".";

/// One question to the model: which of these headings?
pub fn ask(llm: &dyn Llm, product: &str, options: &[&(String, String)]) -> Result<Answer, Error> {
    let mut codes: Vec<&str> = options.iter().map(|(c, _)| c.as_str()).collect();
    codes.push("none");
    let schema = json!({
        "type": "object",
        "properties": {
            "product_words": {"type": "string", "description": "words copied from the product, not from a heading"},
            "heading": {"type": "string", "enum": codes},
        },
        "required": ["product_words", "heading"],
        "additionalProperties": false
    });
    let list: String = options.iter().map(|(c, t)| format!("{c}: {t}\n")).collect();
    let user = format!("Product: {product}\n\nHeadings:\n{list}");
    let v = llm::ask_json(llm, SYSTEM, &user, &schema)?;
    let code = v["heading"].as_str().unwrap_or("none").to_string();
    let because = v["product_words"]
        .as_str()
        .unwrap_or_default()
        .trim()
        .to_string();
    Ok(if code == "none" {
        Answer::Broker("no heading in the list fits".into())
    } else if because.is_empty() || !contains_quote(product, &because) {
        Answer::Broker(format!(
            "the reason given for {code} (\"{because}\") is not in the description"
        ))
    } else {
        Answer::Suggested { code, because }
    })
}

/// Asks twice, the second time with the list turned around, and keeps only an answer that holds.
pub fn classify(llm: &dyn Llm, tariff: &Tariff, product: &str) -> Result<Answer, Error> {
    let mut options = tariff.candidates(product, 8);
    if options.is_empty() {
        return Ok(Answer::Broker("no heading shares a word with it".into()));
    }
    let first = ask(llm, product, &options)?;
    let Answer::Suggested { code, because } = first else {
        return Ok(first);
    };
    options.reverse();
    Ok(match ask(llm, product, &options)? {
        Answer::Suggested { code: again, .. } if again == code => {
            Answer::Suggested { code, because }
        }
        Answer::Suggested { code: again, .. } => {
            Answer::Broker(format!("{code} and {again} both seem to fit"))
        }
        broker => broker,
    })
}

/// Products used while building the demo, with their heading.
pub const KNOWN: [(&str, &str); 24] = [
    ("Men's T-shirt, 100% cotton jersey, printed logo", "6109"),
    (
        "Double-walled stainless steel vacuum bottle, 500 ml",
        "9617",
    ),
    ("Wireless over-ear headphones with microphone", "8518"),
    ("USB-C wall charger, 65 W", "8504"),
    ("Power bank 10,000 mAh, lithium-ion", "8507"),
    ("Electric kettle, 1.7 litres, 2200 W", "8516"),
    ("Glazed stoneware coffee mug, 350 ml", "6912"),
    ("Dark chocolate bar, 70% cocoa, 100 g", "1806"),
    ("Fruit gummy bears, no cocoa, 200 g bag", "1704"),
    (
        "Running shoes with mesh textile upper and rubber sole",
        "6404",
    ),
    ("LED desk lamp with clamp", "9405"),
    ("LED bulb E27, 9 W", "8539"),
    ("Electric bicycle, 250 W pedal assist", "8711"),
    ("Plastic building blocks for children, 500 pieces", "9503"),
    ("Men's leather wallet", "4202"),
    ("Bamboo toothbrush with nylon bristles", "9603"),
    ("Anti-dandruff shampoo, 400 ml", "3305"),
    ("Zinc-plated steel hex bolts M8 x 40", "7318"),
    ("Printed corrugated cardboard shipping boxes", "4819"),
    ("Cotton bath towels, 70 x 140 cm", "6302"),
    ("Loose-leaf green tea, 250 g", "0902"),
    ("10-inch Android tablet, Wi-Fi only", "8471"),
    ("Swivel office chair with armrests", "9401"),
    ("Memory foam pillow", "9404"),
];

/// Products written afterwards and run once, so that the numbers are not flattered by tuning.
pub const UNSEEN: [(&str, &str); 26] = [
    ("Frozen peeled vannamei shrimps, raw", "0306"),
    ("Hooded sweatshirt, knitted fleece, 80% cotton", "6110"),
    ("Women's blouse, woven viscose", "6206"),
    ("Cast aluminium frying pan, non-stick", "7615"),
    ("Safety helmet for construction workers", "6506"),
    ("HDMI cable with connectors, 2 m", "8544"),
    ("Monocrystalline solar panel, 450 W", "8541"),
    ("Children's bicycle, 16 inch, no motor", "8712"),
    ("Polarised sunglasses", "9004"),
    ("Scented soy candle in a glass jar", "3406"),
    ("Nitrile examination gloves, box of 100", "4015"),
    ("Toilet paper, 3-ply, 24 rolls", "4818"),
    ("Digital clinical thermometer", "9025"),
    ("Deep groove ball bearing 6204-2RS", "8482"),
    ("Goose down duvet, 200 x 200 cm", "9404"),
    ("Freeze-dried instant coffee, 100 g jar", "2101"),
    ("Roasted and salted cashew nuts in tins", "2008"),
    ("Smart watch with heart-rate monitor and Bluetooth", "8517"),
    ("Blender, 1.5 litres, 600 W", "8509"),
    ("USB flash drive, 64 GB", "8523"),
    ("Football, size 5", "9506"),
    ("Ballpoint pens, blue, box of 50", "9608"),
    ("Acacia wood cutting board", "4419"),
    ("Folding umbrella, automatic", "6601"),
    ("Women's ankle boots with leather upper", "6403"),
    ("Ruled notebook A5, 120 pages", "4820"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    fn say(code: &str, quote: &str) -> Value {
        json!({"heading": code, "product_words": quote})
    }

    #[test]
    fn only_an_answer_that_holds_twice_is_suggested() {
        let t = Tariff::default();
        let product = "Electric bicycle, 250 W pedal assist";
        let same = Scripted::new()
            .json(say("8711", "Electric bicycle"))
            .json(say("8711", "pedal assist"));
        assert_eq!(
            classify(&same, &t, product).unwrap(),
            Answer::Suggested {
                code: "8711".into(),
                because: "Electric bicycle".into()
            }
        );
        let two = Scripted::new()
            .json(say("8711", "Electric bicycle"))
            .json(say("8712", "bicycle"));
        assert_eq!(
            classify(&two, &t, product).unwrap(),
            Answer::Broker("8711 and 8712 both seem to fit".into())
        );
    }

    #[test]
    fn an_invented_reason_goes_to_the_broker() {
        let t = Tariff::default();
        let llm = Scripted::new().json(say("6109", "100% silk"));
        let answer = classify(&llm, &t, "Men's T-shirt, 100% cotton").unwrap();
        assert!(matches!(answer, Answer::Broker(why) if why.contains("not in the description")));
    }

    #[test]
    fn the_model_can_only_choose_from_the_list() {
        let t = Tariff::default();
        let llm = Scripted::new().json(say("9999", "T-shirt"));
        assert!(classify(&llm, &t, "Men's T-shirt").is_err());
        let none = Scripted::new().json(say("none", ""));
        let answer = classify(&none, &t, "Men's T-shirt").unwrap();
        assert!(matches!(answer, Answer::Broker(_)));
        assert_eq!(
            classify(&Scripted::new(), &t, "zzz").unwrap(),
            Answer::Broker("no heading shares a word with it".into())
        );
    }

    #[test]
    fn every_expected_heading_is_in_the_table() {
        let t = Tariff::default();
        for (product, code) in KNOWN.iter().chain(&UNSEEN) {
            assert!(!t.text(code).is_empty(), "{product}: {code}");
        }
        assert!(
            t.headings
                .iter()
                .all(|(c, _)| c.len() == 4 && c.bytes().all(|b| b.is_ascii_digit()))
        );
    }
}
