use czai::cli::{self, Args};
use localisation_check::plural::{LANGUAGES, Number, examples, form};
use localisation_check::{
    FAULTS, Finding, Level, SOURCE, TARGETS, Texts, check, flatten, limits, source, texts,
};
use std::collections::BTreeMap;

fn json(path: &str) -> serde_json::Value {
    std::fs::read_to_string(path)
        .map_err(|e| e.to_string())
        .and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string()))
        .unwrap_or_else(|e| {
            eprintln!("{path}: {e}");
            std::process::exit(1);
        })
}

fn show(findings: &[Finding]) {
    let rows: Vec<Vec<String>> = findings
        .iter()
        .map(|f| {
            vec![
                if f.level == Level::Error {
                    "error"
                } else {
                    "look"
                }
                .into(),
                f.key.clone(),
                f.rule.into(),
                f.note.chars().take(70).collect(),
            ]
        })
        .collect();
    println!("{}", cli::table(&["", "Key", "Rule", "Note"], &rows));
}

/// CLDR gives examples for every form of every language: do our rules agree?
fn cldr(path: &str) {
    let all = json(path);
    let rules = &all["supplemental"]["plurals-type-cardinal"];
    let (mut right, mut wrong) = (0, 0);
    for language in LANGUAGES {
        for (name, text) in rules[language].as_object().into_iter().flatten() {
            let expected = name.trim_start_matches("pluralRule-count-");
            for list in text.as_str().unwrap_or_default().split('@').skip(1) {
                for x in examples(
                    list.trim_start_matches("integer")
                        .trim_start_matches("decimal"),
                ) {
                    let ours = Number::read(&x).and_then(|n| form(language, n));
                    if ours == Some(expected) {
                        right += 1;
                    } else {
                        wrong += 1;
                        println!(
                            "{language} {x}: CLDR says {expected}, we say {}",
                            ours.unwrap_or("-")
                        );
                    }
                }
            }
        }
    }
    println!(
        "{} languages: {right} of {} CLDR examples get the right form",
        LANGUAGES.len(),
        right + wrong
    );
}

fn eval() {
    let mut rows = Vec::new();
    let (mut all, mut hit, mut keys_only) = (0, 0, 0);
    for (name, fault) in FAULTS {
        let (mut n, mut found, mut plain) = (0, 0, 0);
        for (language, list) in &TARGETS {
            for (i, (key, _)) in SOURCE.iter().enumerate() {
                let Some(text) = fault(language, list[i]) else {
                    continue;
                };
                let mut t = texts(list);
                t.insert(key.to_string(), text.clone());
                n += 1;
                found += usize::from(
                    check(language, &source(), &t, &limits())
                        .iter()
                        .any(|f| f.key == *key),
                );
                plain += usize::from(text.is_empty());
            }
        }
        rows.push(vec![
            name.to_string(),
            format!("{found} of {n}"),
            format!("{plain} of {n}"),
        ]);
        all += n;
        hit += found;
        keys_only += plain;
    }
    println!(
        "{}",
        cli::table(&["Planted fault", "Found", "Missing keys only"], &rows)
    );
    let clean: usize = TARGETS
        .iter()
        .map(|(l, t)| check(l, &source(), &texts(t), &limits()).len())
        .sum();
    println!(
        "\n{hit} of {all} faults in {} languages found, comparing keys only {keys_only}; false alarms in correct texts: {clean}",
        TARGETS.len()
    );
}

fn main() {
    let args = Args::parse();
    if let Some(path) = args.value("--cldr") {
        return cldr(&path);
    }
    if args.flag("--eval") {
        return eval();
    }
    let paths = args.positional();
    if let [original, others @ ..] = paths.as_slice()
        && !others.is_empty()
    {
        let from = flatten(&json(original));
        let limits: BTreeMap<String, usize> = args
            .value("--limits")
            .map(|p| {
                json(&p)
                    .as_object()
                    .into_iter()
                    .flatten()
                    .filter_map(|(k, v)| Some((k.clone(), v.as_u64()? as usize)))
                    .collect()
            })
            .unwrap_or_default();
        let mut total: BTreeMap<(Level, &'static str), (usize, usize)> = BTreeMap::new();
        for path in others {
            let language = path
                .rsplit('/')
                .next()
                .unwrap_or(path)
                .trim_end_matches(".json");
            let to: Texts = flatten(&json(path));
            let findings = check(language, &from, &to, &limits);
            if others.len() == 1 {
                show(&findings);
            }
            let mut seen = std::collections::BTreeSet::new();
            for f in &findings {
                let t = total.entry((f.level, f.rule)).or_default();
                t.0 += 1;
                t.1 += usize::from(seen.insert(f.rule));
            }
        }
        if others.len() > 1 {
            let rows: Vec<Vec<String>> = total
                .iter()
                .map(|((l, r), (n, k))| {
                    vec![
                        format!("{l:?}").to_lowercase(),
                        r.to_string(),
                        n.to_string(),
                        k.to_string(),
                    ]
                })
                .collect();
            println!(
                "{} texts, {} languages\n\n{}",
                from.len(),
                others.len(),
                cli::table(&["", "Rule", "Texts", "Languages"], &rows)
            );
        }
        return;
    }
    // One mistake per language, as they happen.
    for (l, key, text) in [
        ("de", "greeting", "Hallo {vorname}"),
        ("pl", "files", "{n, plural, one {# plik} other {# pliki}}"),
        (
            "fr",
            "terms",
            "J’accepte les <a>conditions</a> et l’<b>avis de confidentialité",
        ),
        ("es", "trial", "Pruébalo gratis durante 14 días"),
        ("ja", "save", "変更内容を保存して次へ進んでください"),
    ] {
        let list = &TARGETS.iter().find(|(x, _)| *x == l).expect("a language").1;
        let mut t = texts(list);
        t.insert(key.into(), text.into());
        println!("{l}");
        show(&check(l, &source(), &t, &limits()));
        println!();
    }
}
