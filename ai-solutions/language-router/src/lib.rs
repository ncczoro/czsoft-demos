//! Tells which of 35 languages a message is written in and sends it to the desk that speaks it.
//!
//! Eight languages have an alphabet of their own. For the other 27 the program knows how often short
//! letter sequences occur, learned from one text of five pages per language, the Universal Declaration
//! of Human Rights, and some forty words customers use, because human rights begin without a hello. No model, no network, and less than a millisecond per message.

use std::collections::HashMap;
use std::sync::LazyLock;

pub const NAMES: [(&str, &str); 35] = [
    ("ar", "Arabic"),
    ("bg", "Bulgarian"),
    ("ca", "Catalan"),
    ("cs", "Czech"),
    ("da", "Danish"),
    ("de", "German"),
    ("el", "Greek"),
    ("en", "English"),
    ("es", "Spanish"),
    ("et", "Estonian"),
    ("fi", "Finnish"),
    ("fr", "French"),
    ("he", "Hebrew"),
    ("hi", "Hindi"),
    ("hr", "Croatian"),
    ("hu", "Hungarian"),
    ("id", "Indonesian"),
    ("it", "Italian"),
    ("ja", "Japanese"),
    ("ko", "Korean"),
    ("lt", "Lithuanian"),
    ("nl", "Dutch"),
    ("no", "Norwegian"),
    ("pl", "Polish"),
    ("pt", "Portuguese"),
    ("ro", "Romanian"),
    ("ru", "Russian"),
    ("sk", "Slovak"),
    ("sl", "Slovene"),
    ("sv", "Swedish"),
    ("th", "Thai"),
    ("tr", "Turkish"),
    ("uk", "Ukrainian"),
    ("vi", "Vietnamese"),
    ("zh", "Chinese"),
];

pub fn name(code: &str) -> &'static str {
    NAMES
        .iter()
        .find(|(c, _)| *c == code)
        .map_or("?", |(_, n)| n)
}

/// Longest letter sequence that is counted.
const LONGEST: usize = 4;
/// Added to every count, by length, so that a sequence never seen does not rule a language out. A
/// missing letter says more than a missing sequence of four.
const EXTRA: [f64; LONGEST] = [0.02, 0.1, 0.3, 0.5];
/// Roughly how many different sequences of each length a language has.
const KINDS: [f64; LONGEST] = [60.0, 900.0, 6_000.0, 15_000.0];

pub struct Profile {
    pub code: String,
    grams: HashMap<String, f64>,
    /// Number of sequences of each length.
    totals: [f64; LONGEST],
}

/// Words in lower case without numbers, addresses and links.
fn words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .filter(|w| !w.contains('@') && !w.contains("://") && !w.starts_with("www."))
        .flat_map(|w| w.split(|c: char| !c.is_alphabetic() && c != '\'' && c != '’'))
        // Russians write е or ё as they like.
        .map(|w| w.trim_matches(['\'', '’']).to_lowercase().replace('ё', "е"))
        .filter(|w| !w.is_empty())
        .collect()
}

fn grams(words: &[String]) -> Vec<Vec<String>> {
    let mut out = vec![Vec::new(); LONGEST];
    for w in words {
        let c: Vec<char> = std::iter::once('_')
            .chain(w.chars())
            .chain(std::iter::once('_'))
            .collect();
        for n in 1..=LONGEST {
            out[n - 1].extend(
                c.windows(n)
                    .map(|g| g.iter().collect::<String>())
                    .filter(|g| g != "_"),
            );
        }
    }
    out
}

impl Profile {
    /// Counts a text. Sequences seen once are noise and are left out.
    pub fn learn(code: &str, text: &str) -> Self {
        let mut counts: HashMap<String, f64> = HashMap::new();
        let mut totals = [0.0; LONGEST];
        for (n, list) in grams(&words(text)).into_iter().enumerate() {
            totals[n] = list.len() as f64;
            for g in list {
                *counts.entry(g).or_default() += 1.0;
            }
        }
        counts.retain(|_, c| *c > 1.0);
        Profile {
            code: code.into(),
            grams: counts,
            totals,
        }
    }

    /// One line: code, totals, then each sequence with its count.
    pub fn write(&self) -> String {
        let mut list: Vec<(&String, &f64)> = self.grams.iter().collect();
        list.sort_by(|a, b| b.1.total_cmp(a.1).then(a.0.cmp(b.0)));
        let totals = self.totals.map(|t| t.to_string()).join(",");
        // Sequences with the same count share it: "12:the,ing".
        let mut out = format!("{} {totals}", self.code);
        let mut last = 0.0;
        for (g, c) in list {
            out.push_str(&if *c == last {
                format!(",{g}")
            } else {
                format!(" {c}:{g}")
            });
            last = *c;
        }
        out
    }

    fn parse(line: &str) -> Option<Self> {
        let mut parts = line.split(' ');
        let code = parts.next()?.to_string();
        let mut totals = [0.0; LONGEST];
        for (t, x) in totals.iter_mut().zip(parts.next()?.split(',')) {
            *t = x.parse().ok()?;
        }
        let mut grams = HashMap::new();
        for p in parts {
            let (count, list) = p.split_once(':')?;
            let count: f64 = count.parse().ok()?;
            grams.extend(list.split(',').map(|g| (g.to_string(), count)));
        }
        Some(Profile {
            code,
            grams,
            totals,
        })
    }

    fn score(&self, grams: &[Vec<String>]) -> f64 {
        let mut s = 0.0;
        for (n, list) in grams.iter().enumerate() {
            let below = self.totals[n] + EXTRA[n] * KINDS[n];
            s += list
                .iter()
                .map(|g| ((self.grams.get(g).copied().unwrap_or(0.0) + EXTRA[n]) / below).ln())
                .sum::<f64>();
        }
        s / LONGEST as f64
    }
}

/// Words of everyday messages, one line per language.
pub fn everyday(code: &str) -> &'static str {
    include_str!("../data/everyday.txt")
        .lines()
        .find_map(|l| l.split_once(' ').filter(|(c, _)| *c == code))
        .map_or("", |(_, w)| w)
}

static PROFILES: LazyLock<Vec<Profile>> = LazyLock::new(|| {
    include_str!("../data/profiles.txt")
        .lines()
        .filter_map(Profile::parse)
        .collect()
});

/// Languages that are the only ones here in their alphabet.
fn by_alphabet(text: &str) -> Option<&'static str> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    let mut letters = 0;
    for c in text.chars().filter(|c| c.is_alphabetic()) {
        letters += 1;
        let l = match c as u32 {
            0x370..=0x3ff | 0x1f00..=0x1fff => "el",
            0x590..=0x5ff => "he",
            0x600..=0x6ff | 0x750..=0x77f => "ar",
            0x900..=0x97f => "hi",
            0xe00..=0xe7f => "th",
            0x3040..=0x30ff => "ja",
            0x3400..=0x9fff => "zh",
            0x1100..=0x11ff | 0xac00..=0xd7af => "ko",
            _ => continue,
        };
        *counts.entry(l).or_default() += 1;
    }
    // Japanese mixes its own letters with Chinese ones.
    if counts.contains_key("ja") {
        let han = counts.remove("zh").unwrap_or(0);
        *counts.entry("ja").or_default() += han;
    }
    counts
        .into_iter()
        .find(|(_, n)| n * 2 > letters)
        .map(|(l, _)| l)
}

/// How far ahead the first language must be; learned on the "dev" part of FLORES-200.
pub const MARGIN: f64 = 4.0;

/// Languages in question, the best first. One entry means the program is sure; none, that there is
/// nothing to read.
pub fn detect(text: &str) -> Vec<&'static str> {
    if let Some(l) = by_alphabet(text) {
        return vec![l];
    }
    let g = grams(&words(text));
    if g[0].len() < 3 {
        return vec![];
    }
    let mut scores: Vec<(f64, &str)> = PROFILES
        .iter()
        .map(|p| (p.score(&g), p.code.as_str()))
        .collect();
    scores.sort_by(|a, b| b.0.total_cmp(&a.0));
    let best = scores[0].0;
    scores
        .into_iter()
        .take_while(|(s, _)| best - s < MARGIN)
        .map(|(_, l)| l)
        .collect()
}

pub struct Desk {
    pub name: &'static str,
    pub languages: &'static [&'static str],
}

#[derive(Clone, Debug, PartialEq)]
pub enum Route {
    /// Desk and the languages it may be.
    To(&'static str, Vec<&'static str>),
    /// Two desks are possible: ask the customer in these languages.
    Ask(Vec<&'static str>),
    /// No desk speaks it, or there is no text.
    Nobody(Vec<&'static str>),
}

/// Danish or Norwegian? If one desk answers both, the question does not matter.
pub fn route(text: &str, desks: &'static [Desk]) -> Route {
    let found = detect(text);
    let mut names: Vec<Option<&str>> = found
        .iter()
        .map(|l| {
            desks
                .iter()
                .find(|d| d.languages.contains(l))
                .map(|d| d.name)
        })
        .collect();
    names.dedup();
    match names.as_slice() {
        [Some(d)] => Route::To(d, found),
        [] | [None] => Route::Nobody(found),
        _ => Route::Ask(found),
    }
}

pub const DESKS: [Desk; 6] = [
    Desk {
        name: "Hanoi",
        languages: &["vi", "en", "zh"],
    },
    Desk {
        name: "Berlin",
        languages: &["de", "nl", "pl", "cs", "sk"],
    },
    Desk {
        name: "Lisbon",
        languages: &["pt", "es", "ca", "fr", "it"],
    },
    Desk {
        name: "Copenhagen",
        languages: &["da", "no", "sv", "fi"],
    },
    Desk {
        name: "Tokyo",
        languages: &["ja", "ko"],
    },
    Desk {
        name: "Istanbul",
        languages: &["tr", "ar"],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_messages_are_recognised() {
        for (l, t) in [
            (
                "en",
                "Hello, my order has not arrived yet. Can you help me?",
            ),
            (
                "de",
                "Guten Tag, meine Bestellung ist noch nicht angekommen.",
            ),
            ("fr", "Bonjour, je n'ai toujours pas reçu ma commande."),
            (
                "es",
                "Hola, todavía no he recibido mi pedido, ¿me pueden ayudar?",
            ),
            ("pt", "Olá, a minha encomenda ainda não chegou."),
            ("it", "Buongiorno, il mio ordine non è ancora arrivato."),
            ("nl", "Goedemorgen, mijn bestelling is nog niet aangekomen."),
            ("pl", "Dzień dobry, moje zamówienie jeszcze nie dotarło."),
            (
                "tr",
                "Merhaba, siparişim hâlâ gelmedi, yardımcı olur musunuz?",
            ),
            ("vi", "Xin chào, đơn hàng của tôi vẫn chưa tới."),
            (
                "sv",
                "Hej, min beställning har fortfarande inte kommit fram.",
            ),
            ("ru", "Здравствуйте, мой заказ всё ещё не пришёл."),
            ("uk", "Добрий день, моє замовлення ще не надійшло."),
            ("ja", "注文した商品がまだ届いていません。"),
            ("zh", "你好，我的订单还没有到。"),
            ("ko", "안녕하세요, 주문한 상품이 아직 도착하지 않았습니다."),
            ("ar", "مرحبا، لم يصل طلبي بعد."),
        ] {
            assert_eq!(detect(t).first(), Some(&l), "{t}");
        }
    }

    #[test]
    fn doubt_is_shown() {
        // Four words that Danes and Norwegians write alike.
        let found = detect("Hvor er min bestilling?");
        assert!(found.contains(&"da") && found.contains(&"no"), "{found:?}");
    }

    #[test]
    fn neighbours_with_one_desk_need_no_question() {
        // Danish and Norwegian differ in few words; the desk in Copenhagen reads both.
        let t = "Hei, kan dere hjelpe meg med bestillingen min?";
        assert!(matches!(route(t, &DESKS), Route::To("Copenhagen", _)));
        assert_eq!(
            route("https://example.com/order/4711 :-)", &DESKS),
            Route::Nobody(vec![])
        );
        assert!(matches!(route("Παρακαλώ βοηθήστε με", &DESKS), Route::Nobody(l) if l == ["el"]));
    }

    #[test]
    fn a_profile_survives_writing_and_reading() {
        let p = Profile::learn("xx", "the cat and the dog and the bird");
        let q = Profile::parse(&p.write()).unwrap();
        assert_eq!((q.code, q.totals), ("xx".to_string(), p.totals));
        assert_eq!(q.grams, p.grams);
        assert!(q.grams.contains_key("_the") && !q.grams.contains_key("_cat"));
    }
}
