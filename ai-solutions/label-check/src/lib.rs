//! Compares the printed label with the production order before the line starts.
//!
//! A vision model copies what stands on the label. It is never told what should stand there. Code compares
//! every field with the order, reads the bar code from the picture itself, and has a field that differs
//! read again, larger and alone: two equal readings stop the line, two different ones call a person.

pub mod bars;
pub mod font;

use czai::date::Date;
use czai::llm::{self, Error, Llm, Request};
use czai::ml::Rng;
use czai::text::{fold, numbers_in};
use serde_json::{Value, json};
use std::fmt;

#[derive(Clone, Debug)]
pub struct Order {
    pub product: &'static str,
    pub net: &'static str,
    pub allergens: &'static [&'static str],
    pub traces: &'static str,
    pub best_before: Date,
    /// 08/14/2027 instead of 14.08.2027.
    pub american: bool,
    pub lot: String,
    pub ean: String,
}

/// What is printed, right or wrong.
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    pub product: String,
    pub net: String,
    pub allergens: String,
    pub traces: String,
    pub best_before: String,
    pub lot: String,
    /// Digits under the bars.
    pub digits: String,
    pub bars: String,
}

fn print_date(d: Date, american: bool) -> String {
    if american {
        format!("{:02}/{:02}/{}", d.month, d.day, d.year)
    } else {
        format!("{:02}.{:02}.{}", d.day, d.month, d.year)
    }
}

impl Label {
    pub fn right(o: &Order) -> Label {
        Label {
            product: o.product.into(),
            net: o.net.into(),
            allergens: o.allergens.join(", "),
            traces: o.traces.into(),
            best_before: print_date(o.best_before, o.american),
            lot: o.lot.clone(),
            digits: o.ean.clone(),
            bars: o.ean.clone(),
        }
    }
}

pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

/// Height and scale of each line on the label.
const LINES: [(usize, usize); 6] = [(24, 5), (84, 3), (124, 3), (156, 2), (196, 3), (236, 3)];
const BARS: (usize, usize) = (276, 60);

impl Picture {
    fn text(&mut self, x: usize, y: usize, scale: usize, text: &str, dots: Option<&mut Rng>) {
        let mut dots = dots;
        for (i, c) in text.chars().enumerate() {
            let columns = font::columns(c).unwrap_or([0x7F; 5]);
            for (cx, column) in columns.iter().enumerate() {
                for row in 0..8 {
                    if column >> row & 1 == 0 {
                        continue;
                    }
                    // The date printer sprays dots; now and then one is missing.
                    let grey = match dots.as_deref_mut() {
                        Some(rng) => {
                            if rng.chance(0.02) {
                                continue;
                            }
                            40 + rng.range(0, 50) as u8
                        }
                        None => 15,
                    };
                    for dy in 0..scale {
                        for dx in 0..scale {
                            let (px, py) = (x + (i * 6 + cx) * scale + dx, y + row * scale + dy);
                            if px < self.width && py < self.height {
                                self.pixels[py * self.width + px] = grey;
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn png(&self) -> Vec<u8> {
        czai::png::grey(self.width, self.height, &self.pixels)
    }

    /// One line of the label, twice as large.
    pub fn enlarged(&self, line: usize) -> Picture {
        let (y, scale) = LINES[line];
        let (top, rows) = (y.saturating_sub(10), scale * 8 + 20);
        let mut pixels = Vec::with_capacity(4 * self.width * rows);
        for row in top..top + rows {
            let line: Vec<u8> = self.pixels[row * self.width..(row + 1) * self.width]
                .iter()
                .flat_map(|p| [*p, *p])
                .collect();
            pixels.extend(&line);
            pixels.extend(&line);
        }
        Picture {
            width: self.width * 2,
            height: rows * 2,
            pixels,
        }
    }

    /// The bar code, read by code; several rows, because one may be scratched.
    pub fn ean(&self) -> Option<String> {
        (BARS.0..BARS.0 + BARS.1)
            .step_by(7)
            .find_map(|y| bars::read_row(&self.pixels[y * self.width..(y + 1) * self.width]))
    }
}

/// Draws a label as a camera above the line would see it: grey paper, dots missing in the date.
pub fn draw(l: &Label, seed: u64) -> Picture {
    let mut rng = Rng::new(seed);
    let (width, height) = (640, 380);
    let mut p = Picture {
        width,
        height,
        pixels: (0..width * height)
            .map(|_| 232 + rng.range(0, 14) as u8)
            .collect(),
    };
    let lines = [
        l.product.to_uppercase(),
        format!("Net weight {}", l.net),
        format!("Contains: {}", l.allergens),
        format!("May contain traces of {}", l.traces),
        format!("Best before {}", l.best_before),
        format!("Lot {}", l.lot),
    ];
    for (i, ((y, scale), text)) in LINES.iter().zip(&lines).enumerate() {
        p.text(28, *y, *scale, text, (i >= 4).then_some(&mut rng));
    }
    for (i, c) in bars::stripes(&l.bars)
        .chars()
        .enumerate()
        .filter(|(_, c)| *c == '1')
    {
        let _ = c;
        for y in BARS.0..BARS.0 + BARS.1 {
            for x in 0..3 {
                p.pixels[y * width + 28 + 3 * i + x] = 20;
            }
        }
    }
    p.text(60, BARS.0 + BARS.1 + 8, 2, &l.digits, None);
    p
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Field {
    Product,
    Net,
    Allergens,
    BestBefore,
    Lot,
    BarCode,
}

impl fmt::Display for Field {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Field::Product => "product",
            Field::Net => "net weight",
            Field::Allergens => "allergens",
            Field::BestBefore => "best before",
            Field::Lot => "lot",
            Field::BarCode => "bar code",
        })
    }
}

const READ: [(Field, usize, &str); 5] = [
    (Field::Product, 0, "product"),
    (Field::Net, 1, "net_weight"),
    (Field::Allergens, 2, "contains"),
    (Field::BestBefore, 4, "best_before"),
    (Field::Lot, 5, "lot"),
];

const SYSTEM: &str = "You copy text from pictures of food labels, character by character. You never correct anything.";

/// Everything on the label in one look.
fn read_all(llm: &dyn Llm, p: &Picture) -> Result<Option<Value>, Error> {
    let names = READ.map(|r| r.2);
    let schema = json!({
        "type": "object",
        "properties": names.iter().map(|n| (n.to_string(), json!({"type": "string", "maxLength": 80}))).collect::<serde_json::Map<_, _>>(),
        "required": names,
        "additionalProperties": false,
    });
    let ask = "Copy from this label. product: the large first line. net_weight: number and unit. contains: the words after \"Contains:\", not the traces. \
               best_before: the date exactly as printed. lot: the characters after \"Lot\".";
    answer(llm, p, ask, &schema)
}

/// One line, enlarged.
fn read_line(llm: &dyn Llm, p: &Picture, line: usize) -> Result<Option<String>, Error> {
    let schema = json!({
        "type": "object",
        "properties": {"text": {"type": "string", "maxLength": 80}},
        "required": ["text"],
        "additionalProperties": false,
    });
    Ok(answer(
        llm,
        &p.enlarged(line),
        "Copy the line of text in this picture.",
        &schema,
    )?
    .and_then(|v| v["text"].as_str().map(Into::into)))
}

fn answer(llm: &dyn Llm, p: &Picture, ask: &str, schema: &Value) -> Result<Option<Value>, Error> {
    match llm::json_from(
        llm,
        &Request::new(SYSTEM)
            .user_with_png(&p.png(), ask)
            .schema(schema.clone()),
        schema,
    ) {
        Ok(v) => Ok(Some(v)),
        Err(Error::Invalid(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

/// A reading in a form that can be compared: without the words in front, spaces and capital letters.
pub fn plain(field: Field, read: &str) -> String {
    let low = fold(read);
    let words = |s: &str| {
        s.split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    };
    match field {
        Field::Product => words(&low),
        Field::Net => {
            let n = numbers_in(&low);
            let unit = if low.contains("ml") {
                "ml"
            } else if low.contains("kg") {
                "kg"
            } else {
                "g"
            };
            n.first().map_or(low.clone(), |n| format!("{n}{unit}"))
        }
        Field::Allergens => {
            let mut a: Vec<&str> = low
                .trim_start_matches("contains")
                .split(|c: char| !c.is_alphabetic())
                .filter(|w| !w.is_empty() && *w != "and")
                .collect();
            a.sort_unstable();
            a.join(" ")
        }
        Field::BestBefore => low
            .chars()
            .filter(|c| c.is_ascii_digit() || "./-".contains(*c))
            .collect::<String>()
            .trim_matches('.')
            .into(),
        // O and 0, I and 1 look the same in this font; nobody can tell them apart on the pack either.
        Field::Lot => low
            .trim_start_matches("lot")
            .chars()
            .filter(|c| c.is_alphanumeric())
            .map(|c| match c {
                'o' => '0',
                'i' | 'l' => '1',
                c => c,
            })
            .collect(),
        Field::BarCode => low,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Finding {
    /// Read twice, differs twice in the same way: stop the line.
    Wrong {
        field: Field,
        printed: String,
        ordered: String,
    },
    /// The readings disagree, or something cannot be read: somebody looks.
    Look { field: Field, why: String },
}

impl Finding {
    pub fn field(&self) -> Field {
        match self {
            Finding::Wrong { field, .. } | Finding::Look { field, .. } => *field,
        }
    }
}

pub fn check(llm: &dyn Llm, o: &Order, p: &Picture) -> Result<Vec<Finding>, Error> {
    let want = Label::right(o);
    let mut out = Vec::new();
    let read = read_all(llm, p)?.unwrap_or(Value::Null);
    for (field, line, name) in READ {
        let ordered = match field {
            Field::Product => &want.product,
            Field::Net => &want.net,
            Field::Allergens => &want.allergens,
            Field::BestBefore => &want.best_before,
            _ => &want.lot,
        };
        let first = read[name].as_str().unwrap_or_default();
        if plain(field, first) == plain(field, ordered) {
            continue;
        }
        let second = read_line(llm, p, line)?.unwrap_or_default();
        // "Best before 14.08.2027": the enlarged line has its words in front.
        if plain(field, &second) == plain(field, ordered) {
            // Wrong once, right once: the model never knew what should stand there.
            out.push(Finding::Look {
                field,
                why: format!("read as \"{first}\" and as \"{second}\""),
            });
        } else if !first.is_empty() && plain(field, &second) == plain(field, first) {
            out.push(Finding::Wrong {
                field,
                printed: first.into(),
                ordered: ordered.clone(),
            });
        } else {
            out.push(Finding::Look {
                field,
                why: format!("read as \"{first}\" and as \"{second}\", ordered \"{ordered}\""),
            });
        }
    }
    match p.ean() {
        None => out.push(Finding::Look {
            field: Field::BarCode,
            why: "the bars cannot be read".into(),
        }),
        Some(e) if e != o.ean => out.push(Finding::Wrong {
            field: Field::BarCode,
            printed: e,
            ordered: o.ean.clone(),
        }),
        Some(_) => {}
    }
    Ok(out)
}

/// The usual way: show the model the order and the label and ask whether they match.
pub fn in_one_go(llm: &dyn Llm, o: &Order, p: &Picture) -> Result<bool, Error> {
    let w = Label::right(o);
    let schema = json!({
        "type": "object",
        "properties": {"because": {"type": "string", "maxLength": 200}, "matches": {"type": "boolean"}},
        "required": ["because", "matches"],
        "additionalProperties": false,
    });
    let ask = format!(
        "Production order: {}, net weight {}, contains {}, traces of {}, best before {}, lot {}, bar code {}.\nDoes the label match the order in every detail?",
        w.product, w.net, w.allergens, w.traces, w.best_before, w.lot, w.digits
    );
    Ok(answer(llm, p, &ask, &schema)?.is_some_and(|v| v["matches"] == true))
}

struct Product(
    &'static str,
    &'static str,
    &'static [&'static str],
    &'static str,
    i64,
);

/// Invented products: name, weight, allergens, traces, days until the best-before date.
const PRODUCTS: [Product; 8] = [
    Product("Oat Biscuits", "250 g", &["wheat", "milk"], "nuts", 270),
    Product(
        "Hazelnut Spread",
        "400 g",
        &["hazelnuts", "milk", "soya"],
        "peanuts",
        365,
    ),
    Product(
        "Fish Soup",
        "500 ml",
        &["fish", "celery", "milk"],
        "eggs",
        540,
    ),
    Product(
        "Sesame Crackers",
        "150 g",
        &["wheat", "sesame"],
        "milk",
        240,
    ),
    Product("Egg Noodles", "500 g", &["wheat", "eggs"], "soya", 720),
    Product("Almond Drink", "750 ml", &["almonds"], "other nuts", 300),
    Product(
        "Mustard Sauce",
        "200 ml",
        &["mustard", "eggs"],
        "celery",
        330,
    ),
    Product("Rye Bread", "750 g", &["rye", "wheat"], "sesame", 9),
];

/// A random order.
pub fn order(rng: &mut Rng) -> Order {
    let p = rng.pick(&PRODUCTS);
    let made = Date::from_days(Date::new(2026, 3, 1).map_or(0, |d| d.days()) + rng.range(0, 300));
    // Numbers that begin with 2 are for use inside a company, so no real product is hit.
    let twelve: String = format!(
        "2{}",
        (0..11)
            .map(|_| rng.range(0, 10).to_string())
            .collect::<String>()
    );
    Order {
        product: p.0,
        net: p.1,
        allergens: p.2,
        traces: p.3,
        best_before: made.add_days(p.4),
        american: rng.chance(0.3),
        lot: format!(
            "{}{}{}",
            rng.pick(&["A", "C", "F", "K", "R"]),
            rng.range(1_000, 10_000),
            rng.pick(&["A", "E", "H", "T"])
        ),
        ean: format!("{twelve}{}", bars::check_digit(&twelve)),
    }
}

/// The right label with one mistake, as they happen when a roll or a file is mixed up.
pub fn spoil(o: &Order, rng: &mut Rng) -> (Label, Field) {
    let mut l = Label::right(o);
    match rng.range(0, 7) {
        0 => {
            let d = o.best_before;
            l.best_before = print_date(
                Date::new(d.year - 1, d.month, d.day.min(28)).unwrap_or(d),
                o.american,
            );
            (l, Field::BestBefore)
        }
        1 => {
            // The other way of writing dates: only wrong where it can be seen.
            l.best_before = print_date(o.best_before, !o.american);
            (l, Field::BestBefore)
        }
        2 => {
            let mut c: Vec<char> = o.lot.chars().collect();
            let i = rng.range(1, 5) as usize;
            c[i] = char::from(b'0' + ((c[i] as u8 - b'0') + rng.range(1, 10) as u8) % 10);
            l.lot = c.into_iter().collect();
            (l, Field::Lot)
        }
        3 | 4 => {
            let drop = rng.range(0, o.allergens.len() as i64) as usize;
            let left: Vec<&str> = o
                .allergens
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != drop)
                .map(|(_, a)| *a)
                .collect();
            l.allergens = if left.is_empty() {
                "no allergens".into()
            } else {
                left.join(", ")
            };
            (l, Field::Allergens)
        }
        5 => {
            let (n, unit) = o.net.split_once(' ').unwrap_or((o.net, ""));
            l.net = format!(
                "{} {unit}",
                n.parse::<i64>().unwrap_or(0) + if rng.chance(0.5) { 50 } else { -50 }
            );
            (l, Field::Net)
        }
        _ => {
            let other = order(rng).ean;
            l.bars.clone_from(&other);
            l.digits = other;
            (l, Field::BarCode)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    fn sample() -> Order {
        order(&mut Rng::new(3))
    }

    fn all(l: &Label) -> Value {
        json!({"product": l.product, "net_weight": l.net, "contains": l.allergens, "best_before": l.best_before, "lot": l.lot})
    }

    #[test]
    fn a_right_label_passes_after_one_look() {
        let o = sample();
        let l = Label::right(&o);
        assert_eq!(
            check(&Scripted::new().json(all(&l)), &o, &draw(&l, 1)).unwrap(),
            []
        );
    }

    #[test]
    fn two_equal_readings_stop_the_line_and_two_different_ones_call_somebody() {
        let o = sample();
        let mut l = Label::right(&o);
        l.lot = "Z9999Z".into();
        let p = draw(&l, 1);
        let twice = Scripted::new()
            .json(all(&l))
            .json(json!({"text": "Lot Z9999Z"}));
        assert_eq!(
            check(&twice, &o, &p).unwrap(),
            [Finding::Wrong {
                field: Field::Lot,
                printed: "Z9999Z".into(),
                ordered: o.lot.clone()
            }]
        );
        let once = Scripted::new()
            .json(all(&l))
            .json(json!({"text": "Lot Z9998Z"}));
        assert!(matches!(
            check(&once, &o, &p).unwrap()[..],
            [Finding::Look {
                field: Field::Lot,
                ..
            }]
        ));
    }

    #[test]
    fn the_bar_code_needs_no_model() {
        let o = sample();
        let mut l = Label::right(&o);
        l.bars = order(&mut Rng::new(9)).ean;
        // The digits under the bars look right, and the model finds nothing.
        let f = check(&Scripted::new().json(all(&l)), &o, &draw(&l, 1)).unwrap();
        assert_eq!(
            f,
            [Finding::Wrong {
                field: Field::BarCode,
                printed: l.bars,
                ordered: o.ean
            }]
        );
    }

    #[test]
    fn readings_are_compared_without_their_wrapping() {
        assert_eq!(
            plain(Field::Allergens, "Contains: MILK and wheat"),
            plain(Field::Allergens, "wheat, milk")
        );
        assert_ne!(
            plain(Field::Allergens, "wheat"),
            plain(Field::Allergens, "wheat, milk")
        );
        assert_eq!(
            plain(Field::BestBefore, "Best before 14.08.2027"),
            "14.08.2027"
        );
        assert_ne!(plain(Field::BestBefore, "08/14/2027"), "14.08.2027");
        assert_eq!(
            plain(Field::Net, "Net weight 250g"),
            plain(Field::Net, "250 g")
        );
        assert_ne!(plain(Field::Net, "250 g"), plain(Field::Net, "250 ml"));
        assert_eq!(plain(Field::Lot, "Lot K1O2T"), plain(Field::Lot, "k102t"));
    }

    #[test]
    fn every_drawn_label_is_complete_and_spoiled_ones_differ() {
        let mut rng = Rng::new(4);
        for seed in 0..300 {
            let o = order(&mut rng);
            let good = Label::right(&o);
            assert_eq!(draw(&good, seed).ean(), Some(o.ean.clone()));
            let (bad, field) = spoil(&o, &mut rng);
            assert_ne!(bad, good, "{field}");
            for text in [
                &good.product,
                &good.net,
                &good.allergens,
                &good.traces,
                &good.best_before,
                &good.lot,
                &bad.allergens,
            ] {
                assert!(text.chars().all(|c| font::columns(c).is_some()), "{text}");
            }
        }
    }
}
