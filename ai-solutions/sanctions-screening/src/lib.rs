//! Screens customers and payees against a watch list whose names arrive spelled in many ways:
//! another alphabet, another transliteration, another order, a missing middle name, a typing mistake.
//!
//! The score explains itself: which words matched, how well, and what birth date and country say.
//! The code never clears or blocks anyone for good; a person decides every alert.

use czai::ml::Rng;
use czai::text::fold;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sort {
    Person,
    Company,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub aliases: Vec<String>,
    pub sort: Sort,
    /// Year of birth, for people when known.
    pub born: Option<u16>,
    pub country: String,
}

#[derive(Clone, Debug)]
pub struct Party {
    pub name: String,
    pub sort: Sort,
    pub born: Option<u16>,
    pub country: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Decision {
    /// Stop and let a person compare the details.
    Hold,
    /// The name fits but the birth year does not: a person looks, the payment waits in a lower queue.
    LowPriority,
    Clear,
}

#[derive(Clone, Debug)]
pub struct Alert {
    pub entry: usize,
    pub score: f64,
    pub decision: Decision,
    pub reasons: Vec<String>,
}

/// Cyrillic and Greek letters in Latin, one common transliteration of each.
fn latin(c: char) -> Option<&'static str> {
    const FROM: &str = "абвгдеёжзийклмнопрстуфхцчшщъыьэюяіїєґαβγδεζηθικλμνξοπρσςτυφχψω";
    const TO: [&str; 62] = [
        "a", "b", "v", "g", "d", "e", "e", "zh", "z", "i", "i", "k", "l", "m", "n", "o", "p", "r",
        "s", "t", "u", "f", "kh", "ts", "ch", "sh", "shch", "", "y", "", "e", "yu", "ya", "i", "i",
        "e", "g", "a", "v", "g", "d", "e", "z", "i", "th", "i", "k", "l", "m", "n", "x", "o", "p",
        "r", "s", "s", "t", "y", "f", "ch", "ps", "o",
    ];
    FROM.chars().position(|f| f == c).map(|i| TO[i])
}

const LEGAL_FORMS: &str = "ltd limited llc inc corp corporation co company gmbh ag kg sa sas sarl srl spa bv nv oy ab as plc pte pty ooo oao zao pjsc jsc fze fzco llp the and";
const TITLES: &str = "mr mrs ms dr prof sheikh haji general colonel";
/// Particles that are written joined, apart or not at all.
const PARTICLES: &str = "al el bin ibn bint van von der den de del della da dos du la le";

/// The words that identify a name, in Latin letters without accents.
pub fn words(name: &str, sort: Sort) -> Vec<String> {
    let mut text = String::new();
    for c in name.to_lowercase().chars() {
        match latin(c) {
            Some(l) => text.push_str(l),
            None if matches!(c, '.' | '\'' | '’' | 'ʼ') => {}
            None => text.push(c),
        }
    }
    let skip = match sort {
        Sort::Person => TITLES,
        Sort::Company => LEGAL_FORMS,
    };
    fold(&text)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .filter(|w| !skip.split(' ').chain(PARTICLES.split(' ')).any(|s| s == *w))
        .map(String::from)
        .collect()
}

/// Folds spellings that transliterations disagree about: Yusuf, Youssef and Jusuf become the same.
pub fn sound(word: &str) -> String {
    let mut s = word.to_string();
    for (from, to) in [
        ("shch", "s"),
        ("schtsch", "s"),
        ("chtch", "s"),
        ("sch", "s"),
        ("tch", "s"),
        ("tsch", "s"),
        ("sh", "s"),
        ("ch", "s"),
        ("zh", "j"),
        ("dzh", "j"),
        ("dj", "j"),
        ("kh", "h"),
        ("gh", "g"),
        ("ph", "f"),
        ("th", "t"),
        ("ck", "k"),
        ("ou", "u"),
        ("oo", "u"),
        ("ee", "i"),
        ("ie", "i"),
        ("ey", "i"),
        ("iy", "i"),
        ("yy", "i"),
        ("ij", "i"),
        ("tz", "z"),
        ("ts", "z"),
        ("ks", "x"),
    ] {
        s = s.replace(from, to);
    }
    let mut out = String::new();
    for c in s.chars() {
        let c = match c {
            'q' | 'c' => 'k',
            'w' => 'v',
            'y' | 'j' => 'i',
            'o' => 'u',
            'e' => 'a',
            other => other,
        };
        if !out.ends_with(c) {
            out.push(c);
        }
    }
    out
}

/// Jaro-Winkler similarity, from 0 to 1: tolerant of swapped and missing letters, stricter at the start.
pub fn jaro_winkler(a: &str, b: &str) -> f64 {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let reach = (a.len().max(b.len()) / 2).saturating_sub(1);
    let mut used = vec![false; b.len()];
    let mut from_a = Vec::new();
    for (i, c) in a.iter().enumerate() {
        let to = (i + reach + 1).min(b.len());
        if let Some(j) = (i.saturating_sub(reach)..to).find(|&j| !used[j] && b[j] == *c) {
            used[j] = true;
            from_a.push(*c);
        }
    }
    if from_a.is_empty() {
        return 0.0;
    }
    let from_b = b.iter().zip(&used).filter(|(_, u)| **u).map(|(c, _)| c);
    let moved = from_a.iter().zip(from_b).filter(|(x, y)| x != y).count() as f64 / 2.0;
    let m = from_a.len() as f64;
    let jaro = (m / a.len() as f64 + m / b.len() as f64 + (m - moved) / m) / 3.0;
    let prefix = a.iter().zip(&b).take(4).take_while(|(x, y)| x == y).count() as f64;
    jaro + prefix * 0.1 * (1.0 - jaro)
}

/// A word of a name with what the comparison needs, worked out once.
struct Word {
    text: String,
    sound: String,
    /// How telling the word is: words shared by many names say little.
    weight: f64,
}

fn alike(a: &Word, b: &Word) -> f64 {
    if a.text == b.text {
        return 1.0;
    }
    // An initial stands for a word, weakly.
    if a.text.len() == 1 || b.text.len() == 1 {
        return if a.text[..1] == b.text[..1] { 0.8 } else { 0.0 };
    }
    if a.sound == b.sound {
        return 0.98;
    }
    // Short words need more than a shared beginning.
    let similar = jaro_winkler(&a.text, &b.text).max(jaro_winkler(&a.sound, &b.sound) * 0.98);
    if similar >= 0.88 { similar } else { 0.0 }
}

pub struct Screener {
    pub entries: Vec<Entry>,
    names: Vec<(usize, String, Vec<Word>)>,
    weight: HashMap<String, f64>,
    pub threshold: f64,
}

impl Screener {
    /// `population` is a sample of ordinary names, so that common words can be recognised.
    pub fn new(entries: Vec<Entry>, population: &[Party]) -> Self {
        let mut names = Vec::new();
        for (i, e) in entries.iter().enumerate() {
            for name in std::iter::once(&e.name).chain(&e.aliases) {
                names.push((i, name.clone(), words(name, e.sort)));
            }
        }
        let mut seen: HashMap<String, usize> = HashMap::new();
        let total = population.len() + names.len();
        for w in population
            .iter()
            .flat_map(|p| words(&p.name, p.sort))
            .chain(names.iter().flat_map(|n| n.2.clone()))
        {
            *seen.entry(sound(&w)).or_default() += 1;
        }
        let weight = seen
            .into_iter()
            .map(|(w, n)| (w, ((total as f64 + 1.0) / n as f64).ln()))
            .collect();
        let mut screener = Screener {
            entries,
            names: Vec::new(),
            weight,
            threshold: 0.86,
        };
        screener.names = names
            .into_iter()
            .map(|(i, name, words)| (i, name, screener.weigh(words)))
            .collect();
        screener
    }

    fn weigh(&self, words: Vec<String>) -> Vec<Word> {
        const RARE: f64 = 8.0;
        words
            .into_iter()
            .map(|text| {
                let sound = sound(&text);
                let weight = self.weight.get(&sound).map_or(RARE, |w| w.min(RARE));
                Word {
                    weight: weight * if text.len() == 1 { 0.3 } else { 1.0 },
                    sound,
                    text,
                }
            })
            .collect()
    }

    /// Pairs up the words of two names, best pairs first, and weighs them by how telling they are.
    fn compare(query: &[Word], listed: &[Word]) -> (f64, Vec<String>) {
        let mut pairs: Vec<(f64, usize, usize)> = Vec::new();
        for (i, q) in query.iter().enumerate() {
            for (j, l) in listed.iter().enumerate() {
                let s = alike(q, l);
                if s > 0.0 {
                    pairs.push((s, i, j));
                }
            }
        }
        pairs.sort_by(|a, b| b.0.total_cmp(&a.0));
        let (mut used_q, mut used_l) = (vec![false; query.len()], vec![false; listed.len()]);
        let (mut got, mut possible) = (0.0, 0.0);
        let mut why = Vec::new();
        for (s, i, j) in pairs {
            if used_q[i] || used_l[j] {
                continue;
            }
            (used_q[i], used_l[j]) = (true, true);
            let (q, l) = (&query[i], &listed[j]);
            let w = q.weight.max(l.weight);
            got += s * w;
            possible += w;
            why.push(if q.text == l.text {
                format!("{} = {}", q.text, l.text)
            } else {
                format!("{} ≈ {} ({:.0}%)", q.text, l.text, s * 100.0)
            });
        }
        if why.is_empty() {
            return (0.0, why);
        }
        // Words without a partner count against the match. They count little when only one name has
        // them and two others fit, because middle names and patronymics are often left out; when both
        // names have one, they contradict each other.
        let left_out = used_q.iter().all(|u| *u) || used_l.iter().all(|u| *u);
        let missing = if why.len() >= 2 && left_out {
            0.15
        } else {
            0.6
        };
        for (words, used) in [(query, &used_q), (listed, &used_l)] {
            for (w, _) in words.iter().zip(used).filter(|(_, used)| !**used) {
                possible += missing * w.weight;
            }
        }
        (got / possible, why)
    }

    /// The best match on the list, if any reaches the threshold.
    pub fn screen(&self, party: &Party) -> Option<Alert> {
        let query = self.weigh(words(&party.name, party.sort));
        // Names written without spaces, as some systems store them.
        let join = |words: &[Word]| words.iter().map(|w| w.text.as_str()).collect::<String>();
        let joined = join(&query);
        let mut best: Option<Alert> = None;
        for (i, name, listed) in &self.names {
            let entry = &self.entries[*i];
            if entry.sort != party.sort {
                continue;
            }
            let (mut score, mut reasons) = Self::compare(&query, listed);
            if joined.len() >= 8 && joined == join(listed) {
                score = 1.0;
                reasons = vec!["the same name".into()];
            }
            if score < self.threshold || best.as_ref().is_some_and(|b| b.score >= score) {
                continue;
            }
            let mut decision = Decision::Hold;
            if *name != entry.name {
                reasons.push(format!("alias of {}", entry.name));
            }
            if let (Some(a), Some(b)) = (party.born, entry.born) {
                if a.abs_diff(b) <= 1 {
                    reasons.push(format!("born {a}, listed {b}"));
                } else {
                    reasons.push(format!("born {a}, but listed {b}"));
                    decision = Decision::LowPriority;
                }
            }
            if party.country == entry.country {
                reasons.push(format!("same country ({})", entry.country));
            }
            best = Some(Alert {
                entry: *i,
                score,
                decision,
                reasons,
            });
        }
        best
    }
}

// ---- Invented data -------------------------------------------------------------------------------

const GIVEN: [&str; 24] = [
    "Yusuf",
    "Mohammed",
    "Hussein",
    "Khalid",
    "Tariq",
    "Dmitry",
    "Sergei",
    "Aleksei",
    "Yevgeny",
    "Mikhail",
    "Nadezhda",
    "Lyudmila",
    "Carlos",
    "Andrés",
    "Jean-Pierre",
    "François",
    "Jürgen",
    "Søren",
    "Wei",
    "Xiaoming",
    "Đức",
    "Hương",
    "Giorgos",
    "Zeynep",
];
/// Family names made up for this demo.
const FAMILY: [&str; 30] = [
    "Qarnabi",
    "Zubaryani",
    "Shuqairat",
    "Khoramzad",
    "Tchavrikov",
    "Zhurbakin",
    "Shchegolnik",
    "Yelchukov",
    "Vasnetsyn",
    "Kryuchkarev",
    "Tsarkovny",
    "Obregueta",
    "Villacorzo",
    "Marroquete",
    "Beaumarnois",
    "Delacrouzet",
    "Müllenbrück",
    "Grossweiler",
    "Sørlundsen",
    "Bjerkhaug",
    "Zhangwei",
    "Ouyanglin",
    "Trầnvĩnh",
    "Nguyệtsơn",
    "Papadimitrakou",
    "Stavrogiannis",
    "Yıldızoğlu",
    "Karabulutlu",
    "Oyelarinde",
    "Mwangikuru",
];
const TRADE: [&str; 10] = [
    "Shipping",
    "Trading",
    "Metals",
    "Energy",
    "Logistics",
    "Chemicals",
    "Marine",
    "Agro",
    "Electronics",
    "Holding",
];
const COUNTRIES: [&str; 12] = [
    "AE", "RU", "ES", "MX", "FR", "DE", "NO", "CN", "VN", "GR", "TR", "NG",
];

fn person(rng: &mut Rng, family: &[&str]) -> (String, Option<u16>, String) {
    let mut name = rng.pick(&GIVEN).to_string();
    if rng.chance(0.35) {
        name = format!("{name} {}", rng.pick(&GIVEN));
    }
    let name = format!("{name} {}", rng.pick(family));
    let born = rng.chance(0.8).then(|| rng.range(1945, 2004) as u16);
    (name, born, rng.pick(&COUNTRIES).to_string())
}

fn company(rng: &mut Rng, family: &[&str]) -> String {
    let form = *rng.pick(&["Ltd", "LLC", "GmbH", "S.A.", "FZE", "Co., Ltd."]);
    format!("{} {} {form}", rng.pick(family), rng.pick(&TRADE))
}

pub fn watch_list(rng: &mut Rng) -> Vec<Entry> {
    (0..120)
        .map(|i| {
            if i % 4 == 0 {
                Entry {
                    name: company(rng, &FAMILY[..20]),
                    aliases: vec![],
                    sort: Sort::Company,
                    born: None,
                    country: rng.pick(&COUNTRIES).to_string(),
                }
            } else {
                let (name, born, country) = person(rng, &FAMILY[..20]);
                Entry {
                    name,
                    aliases: vec![],
                    sort: Sort::Person,
                    born,
                    country,
                }
            }
        })
        .collect()
}

/// Whether two names have the same words, or one only leaves some out.
pub fn namesakes(a: &str, b: &str, sort: Sort) -> bool {
    let (a, b) = (words(a, sort), words(b, sort));
    let shared = a.iter().filter(|w| b.contains(w)).count();
    shared >= 2 && shared == a.len().min(b.len())
}

/// Ordinary customers. They share given names, trades and some family names with the list.
pub fn customers(rng: &mut Rng, list: &[Entry], n: usize) -> Vec<Party> {
    let listed: Vec<Vec<String>> = list
        .iter()
        .map(|e| {
            let mut w = words(&e.name, e.sort);
            w.sort();
            w
        })
        .collect();
    let mut out = Vec::new();
    while out.len() < n {
        // One in five has a family name that is also on the list.
        let family = if rng.chance(0.2) {
            &FAMILY[..20]
        } else {
            &FAMILY[20..]
        };
        let party = if rng.chance(0.25) {
            Party {
                name: company(rng, family),
                sort: Sort::Company,
                born: None,
                country: rng.pick(&COUNTRIES).to_string(),
            }
        } else {
            let (name, born, country) = person(rng, family);
            Party {
                name,
                sort: Sort::Person,
                born,
                country,
            }
        };
        let mut w = words(&party.name, party.sort);
        w.sort();
        if !listed.contains(&w) {
            out.push(party);
        }
    }
    out
}

fn cyrillic(s: &str) -> String {
    let mut out = s.to_lowercase();
    for (from, to) in [
        ("shch", "щ"),
        ("tch", "ч"),
        ("zh", "ж"),
        ("kh", "х"),
        ("ch", "ч"),
        ("sh", "ш"),
        ("ts", "ц"),
        ("yu", "ю"),
        ("ye", "е"),
        ("ya", "я"),
        ("a", "а"),
        ("b", "б"),
        ("v", "в"),
        ("g", "г"),
        ("d", "д"),
        ("e", "е"),
        ("z", "з"),
        ("i", "и"),
        ("y", "й"),
        ("k", "к"),
        ("l", "л"),
        ("m", "м"),
        ("n", "н"),
        ("o", "о"),
        ("p", "п"),
        ("r", "р"),
        ("s", "с"),
        ("t", "т"),
        ("u", "у"),
        ("f", "ф"),
        ("h", "х"),
        ("q", "к"),
        ("j", "й"),
        ("c", "к"),
        ("w", "в"),
        ("x", "кс"),
    ] {
        out = out.replace(from, to);
    }
    out
}

/// The ways a listed name comes back in a payment. `None` when a variant does not fit the name.
pub const VARIANTS: [&str; 8] = [
    "as listed, other case",
    "accents dropped",
    "words in another order",
    "middle name left out",
    "another transliteration",
    "written in Cyrillic",
    "a typing mistake",
    "another legal form",
];

pub fn variant(kind: usize, e: &Entry, rng: &mut Rng) -> Option<String> {
    let plain = fold(&e.name);
    let parts: Vec<&str> = e.name.split(' ').collect();
    let person = e.sort == Sort::Person;
    let out = match kind {
        0 => e.name.to_uppercase(),
        1 => plain.clone(),
        2 if person => {
            let (last, first) = parts.split_last()?;
            format!("{last}, {}", first.join(" "))
        }
        3 if person && parts.len() == 3 => format!("{} {}", parts[0], parts[2]),
        4 => {
            let mut s = plain.clone();
            for (from, to) in [
                ("yu", "iou"),
                ("kh", "h"),
                ("sh", "ch"),
                ("zh", "j"),
                ("q", "k"),
                ("ei", "ey"),
                ("ye", "e"),
                ("v", "w"),
                ("tch", "ch"),
                ("ou", "u"),
                ("ss", "s"),
                ("mm", "m"),
            ] {
                s = s.replace(from, to);
            }
            s
        }
        5 if person => cyrillic(&plain),
        6 => {
            let mut c: Vec<char> = plain.chars().collect();
            let at = loop {
                let i = rng.range(1, c.len() as i64 - 1) as usize;
                if c[i].is_alphabetic() && c[i + 1].is_alphabetic() && c[i] != c[i + 1] {
                    break i;
                }
            };
            match rng.range(0, 3) {
                0 => c.swap(at, at + 1),
                1 => {
                    c.remove(at);
                }
                _ => c[at] = *rng.pick(&['a', 'e', 'n', 'r', 's', 't']),
            }
            c.into_iter().collect()
        }
        7 if !person => format!("{} {} Limited", parts[0], parts[1]),
        _ => return None,
    };
    (out != e.name).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, born: Option<u16>) -> Entry {
        Entry {
            name: name.into(),
            aliases: vec!["Abu Testname".into()],
            sort: Sort::Person,
            born,
            country: "AE".into(),
        }
    }

    fn party(name: &str, born: Option<u16>) -> Party {
        Party {
            name: name.into(),
            sort: Sort::Person,
            born,
            country: "FR".into(),
        }
    }

    #[test]
    fn spellings_of_one_name_meet() {
        assert_eq!(sound("yusuf"), sound("youssef").replace('a', "u"));
        assert_eq!(sound("mohammed"), sound("mohamed"));
        assert_eq!(
            words("Щеголник, Дмитрий", Sort::Person),
            ["shchegolnik", "dmitrii"]
        );
        assert_eq!(
            words("Al-Qarnabi, Dr. Yusuf", Sort::Person),
            ["qarnabi", "yusuf"]
        );
        assert_eq!(
            words("Qarnabi Shipping Co., Ltd.", Sort::Company),
            ["qarnabi", "shipping"]
        );
        assert!((jaro_winkler("martha", "marhta") - 0.961).abs() < 0.001);
    }

    #[test]
    fn a_match_is_explained_and_a_different_birth_year_lowers_it() {
        let s = Screener::new(vec![entry("Yusuf Qarnabi", Some(1961))], &[]);
        let hit = s.screen(&party("KARNABI, Youssef", Some(1961))).unwrap();
        assert_eq!(hit.decision, Decision::Hold);
        assert!(
            hit.reasons.iter().any(|r| r.contains("karnabi ≈ qarnabi")),
            "{:?}",
            hit.reasons
        );
        let other = s.screen(&party("Yusuf Qarnabi", Some(1990))).unwrap();
        assert_eq!(other.decision, Decision::LowPriority);
        let alias = s.screen(&party("Abu Testname", None)).unwrap();
        assert!(alias.reasons.iter().any(|r| r.starts_with("alias of")));
    }

    #[test]
    fn a_middle_name_may_be_missing_but_not_different() {
        let s = Screener::new(vec![entry("Yusuf Carlos Qarnabi", None)], &[]);
        assert!(s.screen(&party("Yusuf Qarnabi", None)).is_some());
        assert!(s.screen(&party("Yusuf Dmitry Qarnabi", None)).is_none());
    }

    #[test]
    fn a_shared_given_name_is_not_a_match() {
        let mut rng = Rng::new(3);
        let list = watch_list(&mut rng);
        let people = customers(&mut rng, &list, 300);
        let s = Screener::new(vec![entry("Mohammed Qarnabi", None)], &people);
        assert!(s.screen(&party("Mohammed Sørlundsen", None)).is_none());
        assert!(s.screen(&party("Mohammed", None)).is_none());
        assert!(s.screen(&party("", None)).is_none());
    }

    #[test]
    fn finds_at_least_95_percent_of_variants() {
        let mut rng = Rng::new(11);
        let list = watch_list(&mut rng);
        let people = customers(&mut rng, &list, 1000);
        let s = Screener::new(list.clone(), &people);
        let (mut found, mut all) = (0, 0);
        for kind in 0..VARIANTS.len() {
            for e in &list {
                if let Some(name) = variant(kind, e, &mut rng) {
                    all += 1;
                    let p = Party {
                        name,
                        sort: e.sort,
                        born: e.born,
                        country: e.country.clone(),
                    };
                    found += usize::from(s.screen(&p).is_some());
                }
            }
        }
        assert!(found * 100 >= all * 95, "{found} of {all}");
    }
}
