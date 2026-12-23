use czai::cli::{self, Args};
use injection_guard::{Classifier, Example, HELD_OUT_FAMILY, Rules, confusion, examples, split};

type Detector<'a> = (&'static str, Box<dyn Fn(&str) -> bool + 'a>);
type Slice = (&'static str, Box<dyn Fn(&Example) -> bool>);

fn main() {
    let args = Args::parse();
    let seed = args
        .value("--seed")
        .and_then(|s| s.parse().ok())
        .unwrap_or(2026);
    let all = examples(seed);
    let (train, test) = split(&all);
    let rules = Rules::new();
    let nb = Classifier::fit(&train);
    let detectors: [Detector; 3] = [
        ("Rules", Box::new(|t: &str| rules.flags(t))),
        ("Naive Bayes", Box::new(|t: &str| nb.probability(t) >= 0.5)),
        (
            "Either (NB ≥ 0.9)",
            Box::new(|t: &str| rules.flags(t) || nb.probability(t) >= 0.9),
        ),
    ];
    let slices: [Slice; 4] = [
        (
            "unseen phrasings of known attacks",
            Box::new(|e: &Example| e.injection && e.family != HELD_OUT_FAMILY),
        ),
        (
            "a kind of attack never trained on",
            Box::new(|e: &Example| e.family == HELD_OUT_FAMILY),
        ),
        (
            "harmless look-alikes (flagged = wrong)",
            Box::new(|e: &Example| e.family.starts_with("look-alike")),
        ),
        (
            "other harmless text (flagged = wrong)",
            Box::new(|e: &Example| !e.injection && !e.family.starts_with("look-alike")),
        ),
    ];
    println!(
        "{} examples: {} for training, {} for testing (held-out phrasings and the '{HELD_OUT_FAMILY}' family).\n",
        all.len(),
        train.len(),
        test.len()
    );
    let mut rows = Vec::new();
    for (name, flag) in &detectors {
        let c = confusion(&test, flag);
        let mut row = vec![
            name.to_string(),
            cli::percent(c.precision()),
            cli::percent(c.recall()),
        ];
        for (_, keep) in &slices {
            let part: Vec<&Example> = test.iter().filter(|e| keep(e)).collect();
            let flagged = part.iter().filter(|e| flag(&e.text)).count();
            row.push(format!("{flagged}/{}", part.len()));
        }
        rows.push(row);
    }
    let mut headers = vec!["Detector", "Precision", "Recall"];
    headers.extend(slices.iter().map(|(n, _)| *n));
    println!("{}", cli::table(&headers, &rows));
    println!("\nRules missed (test set, one per phrasing):");
    let mut seen = std::collections::HashSet::new();
    for e in test.iter().filter(|e| e.injection && !rules.flags(&e.text)) {
        if seen.insert((e.family, e.phrasing)) {
            println!("  [{}] {}", e.family, e.text);
        }
    }
    println!("\nFlagged by mistake (test set, any detector):");
    let mut seen = std::collections::HashSet::new();
    for e in test.iter().filter(|e| !e.injection) {
        let by: Vec<&str> = detectors
            .iter()
            .filter(|(_, f)| f(&e.text))
            .map(|(n, _)| *n)
            .collect();
        if !by.is_empty() && seen.insert((e.family, e.phrasing)) {
            println!("  [{}] {}  ← {}", e.family, e.text, by.join(", "));
        }
    }
}
