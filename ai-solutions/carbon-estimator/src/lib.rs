//! Estimates the CO2 behind a list of purchases, with every step on paper.
//!
//! Asked directly, a language model invents a number. Here it only chooses which line of a factor table
//! fits a purchase, from a few candidates a search has found. Code reads the amount, converts the unit and
//! multiplies. What does not fit, or has no amount, goes to a person instead of into the total.

use czai::llm::{self, Error, Llm};
use czai::search::Bm25;
use czai::text::{fold, parse_number};
use serde_json::json;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    KWh,
    Litre,
    Kg,
    Km,
    /// Tonnes moved over one kilometre.
    TonneKm,
    Night,
    Piece,
    Euro,
}

pub struct Factor {
    pub id: &'static str,
    /// What it is for, with the words people use on invoices.
    pub about: &'static str,
    pub unit: Unit,
    /// kg CO2e per unit. Rounded, for illustration.
    pub kg: f64,
}

const fn f(id: &'static str, unit: Unit, kg: f64, about: &'static str) -> Factor {
    Factor {
        id,
        about,
        unit,
        kg,
    }
}

/// Rounded orders of magnitude, to show the calculation. A report needs the tables of your country.
pub const FACTORS: [Factor; 34] = [
    f(
        "power-fr",
        Unit::KWh,
        0.06,
        "electricity from the grid in France, power",
    ),
    f(
        "power-de",
        Unit::KWh,
        0.38,
        "electricity from the grid in Germany, power, Strom",
    ),
    f(
        "power-pl",
        Unit::KWh,
        0.66,
        "electricity from the grid in Poland, power",
    ),
    f(
        "power-se",
        Unit::KWh,
        0.04,
        "electricity from the grid in Sweden, power",
    ),
    f(
        "power-us",
        Unit::KWh,
        0.37,
        "electricity from the grid in the United States, power",
    ),
    f(
        "power-in",
        Unit::KWh,
        0.71,
        "electricity from the grid in India, power",
    ),
    f(
        "power-wind",
        Unit::KWh,
        0.0,
        "electricity from an own wind or solar plant, green power contract with certificates",
    ),
    f("gas", Unit::KWh, 0.18, "natural gas for heating, boiler"),
    f(
        "district-heat",
        Unit::KWh,
        0.18,
        "district heating, heat from the network",
    ),
    f(
        "heating-oil",
        Unit::Litre,
        2.7,
        "heating oil for the boiler",
    ),
    f(
        "diesel",
        Unit::Litre,
        2.6,
        "diesel fuel for vans, trucks, generators",
    ),
    f(
        "petrol",
        Unit::Litre,
        2.3,
        "petrol, gasoline, fuel for cars",
    ),
    f(
        "car",
        Unit::Km,
        0.17,
        "business trip by car, taxi, rental car, mileage",
    ),
    f(
        "train",
        Unit::Km,
        0.035,
        "business trip by train, rail ticket",
    ),
    f(
        "flight-short",
        Unit::Km,
        0.18,
        "flight under 3,700 km, short and medium haul, economy",
    ),
    f(
        "flight-long",
        Unit::Km,
        0.15,
        "flight over 3,700 km, long haul, economy, intercontinental",
    ),
    f(
        "flight-business",
        Unit::Km,
        0.43,
        "flight over 3,700 km, long haul, business class",
    ),
    f(
        "hotel",
        Unit::Night,
        20.0,
        "hotel, overnight stay, accommodation",
    ),
    f(
        "truck",
        Unit::TonneKm,
        0.1,
        "freight by truck, road haulage, pallets by lorry",
    ),
    f(
        "ship",
        Unit::TonneKm,
        0.015,
        "freight by container ship, sea freight",
    ),
    f(
        "air-freight",
        Unit::TonneKm,
        0.9,
        "freight by plane, air cargo",
    ),
    f(
        "rail-freight",
        Unit::TonneKm,
        0.025,
        "freight by train, rail cargo",
    ),
    f("steel", Unit::Kg, 1.9, "steel sheet, beams, bars, pipes"),
    f("aluminium", Unit::Kg, 8.6, "aluminium sheet, profiles"),
    f("copper", Unit::Kg, 4.0, "copper wire, cable, pipe"),
    f("cement", Unit::Kg, 0.8, "cement in bags or silo"),
    f(
        "concrete",
        Unit::Kg,
        0.13,
        "ready-mixed concrete, precast parts",
    ),
    f("wood", Unit::Kg, 0.3, "sawn timber, wooden boards"),
    f(
        "paper",
        Unit::Kg,
        0.95,
        "printing and copy paper, office paper",
    ),
    f(
        "cardboard",
        Unit::Kg,
        0.8,
        "cardboard boxes, packaging, cartons",
    ),
    f(
        "plastic-film",
        Unit::Kg,
        2.6,
        "plastic film, polyethylene wrap, stretch film",
    ),
    f("laptop", Unit::Piece, 300.0, "laptop, notebook computer"),
    f("phone", Unit::Piece, 70.0, "smartphone, mobile phone"),
    f(
        "services",
        Unit::Euro,
        0.12,
        "consulting, legal advice, insurance, software licences, other services by price",
    ),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Amount {
    pub value: f64,
    pub unit: Unit,
}

/// Units as they stand on invoices, and how many of ours one of them is.
const UNITS: [(&str, Unit, f64); 40] = [
    ("mwh", Unit::KWh, 1_000.0),
    ("kwh", Unit::KWh, 1.0),
    ("gj", Unit::KWh, 277.78),
    ("therms", Unit::KWh, 29.31),
    ("tkm", Unit::TonneKm, 1.0),
    ("tonne-km", Unit::TonneKm, 1.0),
    ("litres", Unit::Litre, 1.0),
    ("litre", Unit::Litre, 1.0),
    ("liters", Unit::Litre, 1.0),
    ("l", Unit::Litre, 1.0),
    ("us gallons", Unit::Litre, 3.785),
    ("gallons", Unit::Litre, 3.785),
    ("gal", Unit::Litre, 3.785),
    ("m3", Unit::Litre, 1_000.0),
    ("tonnes", Unit::Kg, 1_000.0),
    ("tonne", Unit::Kg, 1_000.0),
    ("tons", Unit::Kg, 1_000.0),
    ("t", Unit::Kg, 1_000.0),
    ("kg", Unit::Kg, 1.0),
    ("g", Unit::Kg, 0.001),
    ("lbs", Unit::Kg, 0.4536),
    ("lb", Unit::Kg, 0.4536),
    ("pounds", Unit::Kg, 0.4536),
    ("miles", Unit::Km, 1.609),
    ("mi", Unit::Km, 1.609),
    ("km", Unit::Km, 1.0),
    ("nights", Unit::Night, 1.0),
    ("night", Unit::Night, 1.0),
    ("pieces", Unit::Piece, 1.0),
    ("pcs", Unit::Piece, 1.0),
    ("units", Unit::Piece, 1.0),
    ("laptops", Unit::Piece, 1.0),
    ("laptop", Unit::Piece, 1.0),
    ("notebooks", Unit::Piece, 1.0),
    ("smartphones", Unit::Piece, 1.0),
    ("phones", Unit::Piece, 1.0),
    ("iphones", Unit::Piece, 1.0),
    ("eur", Unit::Euro, 1.0),
    ("euros", Unit::Euro, 1.0),
    ("€", Unit::Euro, 1.0),
];

/// Every amount in a line: `1.2 MWh`, `€4,500`, `2 x 640 km`, `3 t over 800 km`.
pub fn amounts(text: &str) -> Vec<Amount> {
    let low = fold(text).replace('€', " € ").replace('×', " x ");
    let mut tokens: Vec<String> = Vec::new();
    for w in low.split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | ';' | ':' | '/')) {
        // "340l" and "12kg" are two words.
        let w = w.trim_matches(|c: char| matches!(c, ',' | '.' | '!' | '?'));
        let split = w.find(|c: char| c.is_alphabetic()).filter(|i| {
            *i > 0
                && w[..*i]
                    .chars()
                    .all(|c| c.is_ascii_digit() || matches!(c, '.' | ','))
        });
        match split {
            Some(i) => tokens.extend([w[..i].to_string(), w[i..].to_string()]),
            None if !w.is_empty() => tokens.push(w.into()),
            None => {}
        }
    }
    let number = |s: &str| {
        (s.starts_with(|c: char| c.is_ascii_digit()))
            .then(|| parse_number(s))
            .flatten()
    };
    let unit = |s: &str| {
        UNITS
            .iter()
            .find(|(n, ..)| *n == s)
            .map(|(_, u, k)| (*u, *k))
    };
    let mut out: Vec<Amount> = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        // The sign may stand in front of the amount.
        if tokens[i] == "€"
            && let Some(v) = tokens.get(i + 1).and_then(|t| number(t))
        {
            out.push(Amount {
                value: v,
                unit: Unit::Euro,
            });
            i += 2;
            continue;
        }
        let Some(mut value) = number(&tokens[i]) else {
            i += 1;
            continue;
        };
        let mut next = i + 1;
        // "2 x 640 km" and "12 boxes of 25 kg" are products.
        while tokens
            .get(next)
            .is_some_and(|t| t == "x" || t == "of" || t == "@")
            && let Some(v) = tokens.get(next + 1).and_then(|t| number(t))
        {
            value *= v;
            next += 2;
        }
        if tokens.get(next + 1).is_some_and(|t| t == "of" || t == "x")
            && tokens.get(next).is_some_and(|t| unit(t).is_none())
            && let Some(v) = tokens.get(next + 2).and_then(|t| number(t))
        {
            value *= v;
            next += 3;
        }
        let two = tokens
            .get(next)
            .zip(tokens.get(next + 1))
            .and_then(|(a, b)| unit(&format!("{a} {b}")));
        if let Some((u, k)) = two.or_else(|| tokens.get(next).and_then(|t| unit(t))) {
            out.push(Amount {
                value: value * k,
                unit: u,
            });
        }
        i = next.max(i + 1);
    }
    out
}

/// The amount in the unit the factor needs; weight and distance together make tonne-kilometres.
pub fn amount_for(found: &[Amount], unit: Unit) -> Option<f64> {
    let of = |u: Unit| {
        let v: Vec<f64> = found
            .iter()
            .filter(|a| a.unit == u)
            .map(|a| a.value)
            .collect();
        // Two weights in one line: nobody knows which one counts.
        (v.len() == 1).then(|| v[0])
    };
    of(unit).or_else(|| {
        if unit == Unit::TonneKm {
            Some(of(Unit::Kg)? / 1_000.0 * of(Unit::Km)?)
        } else {
            None
        }
    })
}

#[derive(Clone, Debug, PartialEq)]
pub enum Estimate {
    Done {
        factor: &'static str,
        amount: f64,
        kg: f64,
    },
    /// The reason why a person has to look.
    Person(String),
}

pub fn candidates(line: &str, k: usize) -> Vec<&'static Factor> {
    let docs: Vec<String> = FACTORS
        .iter()
        .map(|f| format!("{} {}", f.id.replace('-', " "), f.about))
        .collect();
    let found = amounts(line);
    // Only what can be calculated from the amounts in the line is worth offering.
    let fits = |f: &Factor| amount_for(&found, f.unit).is_some();
    let mut out: Vec<&Factor> = Bm25::new(&docs)
        .search(line, FACTORS.len())
        .into_iter()
        .map(|(i, _)| &FACTORS[i])
        .filter(|f| fits(f))
        .collect();
    for f in FACTORS.iter().filter(|f| fits(f)) {
        if !out.iter().any(|o| o.id == f.id) {
            out.push(f);
        }
    }
    out.truncate(k);
    out
}

pub fn estimate(llm: &dyn Llm, line: &str) -> Result<Estimate, Error> {
    let found = amounts(line);
    if found.is_empty() {
        return Ok(Estimate::Person("no amount with a unit".into()));
    }
    let list = candidates(line, 12);
    if list.is_empty() {
        return Ok(Estimate::Person("no factor for this unit".into()));
    }
    let mut ids: Vec<&str> = list.iter().map(|f| f.id).collect();
    ids.push("none");
    let schema = json!({
        "type": "object",
        "properties": {
            "because": {"type": "string", "maxLength": 120},
            "factor": {"type": "string", "enum": ids},
        },
        "required": ["because", "factor"],
        "additionalProperties": false,
    });
    let shown: String = list
        .iter()
        .map(|f| format!("- {}: {}\n", f.id, f.about))
        .collect();
    let user = format!(
        "Purchase: {line}\n\nWhich line of the table is about the same thing?\n{shown}- none: nothing in the table is about this\n\n\
         The country, the material and the means of transport must match. A flight of more than 3,700 km is long haul."
    );
    let v = match llm::ask_json(
        llm,
        "You match purchases with a table of emission factors. You do not calculate.",
        &user,
        &schema,
    ) {
        Ok(v) => v,
        Err(Error::Invalid(_)) => {
            return Ok(Estimate::Person("the answer could not be read".into()));
        }
        Err(e) => return Err(e),
    };
    let Some(f) = list.iter().find(|f| f.id == v["factor"]) else {
        return Ok(Estimate::Person("nothing in the table fits".into()));
    };
    let amount = amount_for(&found, f.unit).unwrap_or(0.0);
    // One thing about flights code can check.
    let long = amount > 3_700.0;
    if f.id.starts_with("flight") && long == (f.id == "flight-short") {
        return Ok(Estimate::Person(format!(
            "{} does not fit a flight of {amount:.0} km",
            f.id
        )));
    }
    Ok(Estimate::Done {
        factor: f.id,
        amount,
        kg: amount * f.kg,
    })
}

/// What many people do: ask for the number, as in a chat. The model works it out in words first.
/// `None` if there is no number in the last line.
pub fn ask_for_number(llm: &dyn Llm, line: &str) -> Result<Option<f64>, Error> {
    let text = llm::ask_text(
        llm,
        "You are an expert for carbon footprints. You always give your best estimate.",
        &format!(
            "How many kg CO2e does this purchase cause? {line}\nWork it out in at most four short lines. Then write one last line with nothing but the number of kilograms."
        ),
        llm::Effort::Low,
    )?;
    let last = text.lines().rev().find(|l| !l.trim().is_empty());
    Ok(last.and_then(|l| {
        // "2.5 t x 1.9 = 4,750 kg CO2e": the result is what comes after the last equals sign.
        let l = l
            .rsplit('=')
            .next()
            .unwrap_or(l)
            .replace("CO2", "")
            .replace("CO₂", "");
        czai::text::numbers_in(&l).first().copied()
    }))
}

pub struct Purchase {
    pub line: &'static str,
    /// "person": there is no right factor, or no amount.
    pub factor: &'static str,
    pub amount: f64,
}

const fn p(line: &'static str, factor: &'static str, amount: f64) -> Purchase {
    Purchase {
        line,
        factor,
        amount,
    }
}

/// Invented invoice lines. Used while writing the question.
pub const PURCHASES: [Purchase; 20] = [
    p(
        "Electricity, Warsaw office, October: 1,240 kWh",
        "power-pl",
        1_240.0,
    ),
    p("Strom Büro Hamburg, 0.86 MWh", "power-de", 860.0),
    p("Data centre Stockholm, power 3.4 MWh", "power-se", 3_400.0),
    p("Diesel for delivery vans, 340 l", "diesel", 340.0),
    p(
        "Fuel card US, regular gasoline, 52 gallons",
        "petrol",
        196.82,
    ),
    p("Natural gas boiler house Lyon, 18.2 MWh", "gas", 18_200.0),
    p(
        "Flight Frankfurt to New York and back, economy, 2 x 6,200 km",
        "flight-long",
        12_400.0,
    ),
    p("Flight Lisbon to Madrid, 500 km", "flight-short", 500.0),
    p(
        "Business class Singapore to London, 10,900 km",
        "flight-business",
        10_900.0,
    ),
    p("Train Paris to Brussels, 310 km", "train", 310.0),
    p("Taxi to the airport, 38 km", "car", 38.0),
    p("Hotel Athena, Athens, 3 nights", "hotel", 3.0),
    p("Steel sheet S235, 2.5 t", "steel", 2_500.0),
    p("Copy paper A4, 40 boxes of 12.5 kg", "paper", 500.0),
    p("Stretch film for pallets, 85 kg", "plastic-film", 85.0),
    p(
        "Container Shanghai to Rotterdam by sea, 14 t over 19,500 km",
        "ship",
        273_000.0,
    ),
    p("Pallets by lorry to Vienna, 6 t, 740 km", "truck", 4_440.0),
    p("12 laptops for the new office", "laptop", 12.0),
    p("Team lunch, 14 people", "person", 0.0),
    p(
        "Green electricity from our own solar roof, 9,100 kWh",
        "power-wind",
        9_100.0,
    ),
];

/// Written afterwards, never used to change the question.
pub const UNSEEN: [Purchase; 12] = [
    p(
        "Electricity for the workshop in Lille, November, 3,180 kWh",
        "power-fr",
        3_180.0,
    ),
    p("Heizöl Lager, 2,400 l", "heating-oil", 2_400.0),
    p("Grid power Pune plant, 41.5 MWh", "power-in", 41_500.0),
    p("Aluminium profiles 6060, 780 kg", "aluminium", 780.0),
    p(
        "Air cargo Hanoi to Frankfurt, 0.4 t over 9,000 km",
        "air-freight",
        3_600.0,
    ),
    p(
        "Economy flight Madrid to Bogota, 8,000 km",
        "flight-long",
        8_000.0,
    ),
    p("Mileage claim, own car, 212 miles", "car", 341.108),
    p("25 smartphones for the field team", "phone", 25.0),
    p("Ready-mix for the loading ramp, 18 t", "concrete", 18_000.0),
    p(
        "Rail cargo Duisburg to Milan, 22 t, 830 km",
        "rail-freight",
        18_260.0,
    ),
    p("Green tea for the kitchen, 12 kg", "person", 0.0),
    p("Cloud hosting, October, €1,960", "services", 1_960.0),
];

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    fn one(text: &str, unit: Unit) -> Option<f64> {
        amount_for(&amounts(text), unit)
    }

    #[test]
    fn amounts_are_read_and_converted() {
        assert_eq!(one("0.86 MWh", Unit::KWh), Some(860.0));
        assert_eq!(one("Diesel 340l", Unit::Litre), Some(340.0));
        assert_eq!(one("2 x 6,200 km", Unit::Km), Some(12_400.0));
        assert_eq!(one("40 boxes of 12.5 kg", Unit::Kg), Some(500.0));
        assert_eq!(one("14 t over 19,500 km", Unit::TonneKm), Some(273_000.0));
        assert!((one("100 miles", Unit::Km).unwrap() - 160.9).abs() < 1e-9);
        assert_eq!(one("Legal advice €4,500", Unit::Euro), Some(4_500.0));
        // Two weights: which one? A person decides.
        assert_eq!(one("20 kg net, 22 kg gross", Unit::Kg), None);
        assert_eq!(one("Meeting room 14", Unit::Kg), None);
    }

    #[test]
    fn code_calculates_whatever_the_model_says() {
        let llm = Scripted::new().json(json!({"because": "about 9,999 kg", "factor": "diesel"}));
        let e = estimate(&llm, "Diesel for delivery vans, 340 l").unwrap();
        assert_eq!(
            e,
            Estimate::Done {
                factor: "diesel",
                amount: 340.0,
                kg: 340.0 * 2.6
            }
        );
    }

    #[test]
    fn a_line_without_an_amount_never_reaches_the_model() {
        assert_eq!(
            estimate(&Scripted::new(), "Team lunch").unwrap(),
            Estimate::Person("no amount with a unit".into())
        );
    }

    #[test]
    fn factors_with_another_unit_are_not_offered() {
        assert!(
            candidates("Diesel 340 l", 12)
                .iter()
                .all(|f| f.unit == Unit::Litre)
        );
    }

    #[test]
    fn a_short_flight_cannot_be_long_haul() {
        let llm = Scripted::new().json(json!({"because": "", "factor": "flight-long"}));
        assert!(matches!(
            estimate(&llm, "Flight Lisbon to Madrid, 500 km").unwrap(),
            Estimate::Person(_)
        ));
    }

    #[test]
    fn the_expected_amounts_come_out_of_the_lines() {
        for p in PURCHASES
            .iter()
            .chain(&UNSEEN)
            .filter(|p| p.factor != "person")
        {
            let f = FACTORS.iter().find(|f| f.id == p.factor).expect(p.factor);
            let a = one(p.line, f.unit).unwrap_or_else(|| panic!("{}", p.line));
            assert!((a - p.amount).abs() < 1e-6 * p.amount, "{}: {a}", p.line);
            assert!(
                candidates(p.line, 12).iter().any(|c| c.id == p.factor),
                "{}",
                p.line
            );
        }
    }
}
