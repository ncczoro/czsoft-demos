use czai::cli::{self, Args};
use language_router::{DESKS, NAMES, Profile, Route, detect, everyday, name, route};
use std::time::Instant;

/// File names of FLORES-200 for our languages.
const FLORES: [(&str, &str); 35] = [
    ("ar", "arb_Arab"),
    ("bg", "bul_Cyrl"),
    ("ca", "cat_Latn"),
    ("cs", "ces_Latn"),
    ("da", "dan_Latn"),
    ("de", "deu_Latn"),
    ("el", "ell_Grek"),
    ("en", "eng_Latn"),
    ("es", "spa_Latn"),
    ("et", "est_Latn"),
    ("fi", "fin_Latn"),
    ("fr", "fra_Latn"),
    ("he", "heb_Hebr"),
    ("hi", "hin_Deva"),
    ("hr", "hrv_Latn"),
    ("hu", "hun_Latn"),
    ("id", "ind_Latn"),
    ("it", "ita_Latn"),
    ("ja", "jpn_Jpan"),
    ("ko", "kor_Hang"),
    ("lt", "lit_Latn"),
    ("nl", "nld_Latn"),
    ("no", "nob_Latn"),
    ("pl", "pol_Latn"),
    ("pt", "por_Latn"),
    ("ro", "ron_Latn"),
    ("ru", "rus_Cyrl"),
    ("sk", "slk_Latn"),
    ("sl", "slv_Latn"),
    ("sv", "swe_Latn"),
    ("th", "tha_Thai"),
    ("tr", "tur_Latn"),
    ("uk", "ukr_Cyrl"),
    ("vi", "vie_Latn"),
    ("zh", "zho_Hans"),
];

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("{path}: {e}");
        std::process::exit(1);
    })
}

/// The first words of a sentence, as in a short message. Chinese, Japanese and Thai have no blanks.
fn beginning(s: &str, words: usize) -> String {
    let t: String = s
        .split_whitespace()
        .take(words)
        .collect::<Vec<_>>()
        .join(" ");
    if words > 0 { t } else { s.to_string() }
}

fn measure(dir: &str, part: &str, pairs: bool) {
    let mut rows = Vec::new();
    for words in [0, 8, 5, 3] {
        let (mut n, mut right, mut sure, mut sure_right, mut offered) = (0, 0, 0, 0, 0);
        let mut mixed: std::collections::BTreeMap<(&str, &str), usize> = Default::default();
        let start = Instant::now();
        for (code, file) in FLORES {
            for line in read(&format!("{dir}/{file}.{part}")).lines() {
                let found = detect(&beginning(line, words));
                n += 1;
                right += usize::from(found.first() == Some(&code));
                offered += usize::from(found.contains(&code));
                if found.len() == 1 {
                    sure += 1;
                    sure_right += usize::from(found[0] == code);
                }
                if let Some(f) = found.first().filter(|f| **f != code) {
                    *mixed.entry((code, f)).or_default() += 1;
                }
            }
        }
        let pc = |a: usize, b: usize| format!("{:.1}%", 100.0 * a as f64 / b as f64);
        rows.push(vec![
            if words == 0 {
                "whole sentence".into()
            } else {
                format!("first {words} words")
            },
            n.to_string(),
            pc(right, n),
            pc(sure, n),
            pc(sure_right, sure),
            pc(offered, n),
            format!("{:.0} µs", start.elapsed().as_secs_f64() * 1e6 / n as f64),
        ]);
        if pairs {
            let mut m: Vec<_> = mixed.into_iter().collect();
            m.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
            println!(
                "{words} words: {}",
                m.iter()
                    .take(12)
                    .map(|((a, b), n)| format!("{a} taken for {b}: {n}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
    }
    println!(
        "{}",
        cli::table(
            &[
                "Text",
                "All",
                "First guess right",
                "Sure",
                "Right when sure",
                "Truth offered",
                "Time"
            ],
            &rows
        )
    );
}

fn main() {
    let args = Args::parse();
    if let Some(dir) = args.value("--learn") {
        // One plain text per language, named after its code.
        for (code, _) in NAMES {
            let path = format!("{dir}/{code}.txt");
            if std::path::Path::new(&path).is_file() {
                // Everyday words count as if they stood in the text five times.
                let text = format!(
                    "{} {}",
                    read(&path),
                    format!("{} ", everyday(code)).repeat(5)
                );
                println!("{}", Profile::learn(code, &text).write());
            }
        }
        return;
    }
    if let Some(dir) = args.value("--check") {
        return measure(
            &dir,
            &args.value("--part").unwrap_or("devtest".into()),
            args.flag("--verbose"),
        );
    }
    let own = args.positional();
    let messages: Vec<&str> = if own.is_empty() {
        vec![
            "Guten Tag, meine Bestellung ist noch nicht angekommen.",
            "Hvor er min bestilling?",
            "Hola, ¿dónde está mi pedido?",
            "Dobrý deň, kde je moja objednávka?",
            "注文した商品がまだ届いていません。",
            "Xin chào, đơn hàng của tôi vẫn chưa tới.",
            "Sveiki, mano užsakymas dar neatvyko.",
            "ok",
        ]
    } else {
        own.iter().map(String::as_str).collect()
    };
    let list = |l: &[&str]| l.iter().map(|c| name(c)).collect::<Vec<_>>().join(" or ");
    let rows: Vec<Vec<String>> = messages
        .iter()
        .map(|m| {
            let (language, to) = match route(m, &DESKS) {
                Route::To(d, l) => (list(&l), d.to_string()),
                Route::Ask(l) => (list(&l), "ask the customer".into()),
                Route::Nobody(l) if l.is_empty() => ("?".into(), "no text to go by".into()),
                Route::Nobody(l) => (list(&l), "no desk speaks it".into()),
            };
            vec![m.to_string(), language, to]
        })
        .collect();
    println!("{}", cli::table(&["Message", "Language", "Goes to"], &rows));
}
