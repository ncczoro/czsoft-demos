use czai::cli::{self, Args};
use czai::ml::Rng;
use model_router::{Question, Router, accuracy, generate, share_for};

/// One question per line, JSON: {"text": "...", "subject": "...", "small": true, "large": true}.
fn load(path: &str) -> Vec<Question> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("{path}: {e}");
        std::process::exit(1);
    });
    text.lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .map(|v| Question {
            text: v["text"].as_str().unwrap_or_default().into(),
            subject: v["subject"].as_str().unwrap_or_default().into(),
            small_right: v["small"] == true,
            large_right: v["large"] == true,
        })
        .collect()
}

fn pc(x: f64) -> String {
    format!("{:.1}%", x * 100.0)
}

/// `price`: how many times as much the large model costs.
fn report(title: &str, train: &[Question], test: &[Question], price: f64) {
    let start = std::time::Instant::now();
    let router = Router::learn(train);
    let learned = start.elapsed().as_secs_f64();
    let start = std::time::Instant::now();
    let scores: Vec<f64> = test.iter().map(|q| router.gain(&q.text)).collect();
    let each = start.elapsed().as_secs_f64() / test.len() as f64;
    let (small, large) = (accuracy(test, &scores, 0.0), accuracy(test, &scores, 1.0));
    println!(
        "{title}: learned from {} questions in {learned:.1} s, tested on {} others; {:.0} µs per question",
        train.len(),
        test.len(),
        each * 1e6
    );
    let cost = |share: f64| (share * price + 1.0 - share) / price;
    let rows: Vec<Vec<String>> = [0.0, 0.2, 0.4, 0.6, 1.0]
        .map(|share| {
            // Sending the same share by chance lies on the line between the two models.
            let chance = small + share * (large - small);
            vec![
                pc(share),
                pc(accuracy(test, &scores, share)),
                pc(chance),
                pc(cost(share)),
            ]
        })
        .to_vec();
    println!(
        "{}",
        cli::table(&["To the large model", "Right", "By chance", "Cost"], &rows)
    );
    for part in [0.5, 0.8] {
        let wanted = small + part * (large - small);
        if let Some(share) = share_for(test, &scores, wanted) {
            println!(
                "{}% of the large model's lead with {} of the questions, by chance it takes {}",
                part * 100.0,
                pc(share),
                pc(part)
            );
        }
    }
    println!();
}

fn main() {
    let args = Args::parse();
    let price = args
        .value("--price")
        .and_then(|p| p.parse().ok())
        .unwrap_or(20.0);
    if let Some(path) = args.value("--data") {
        let mut all = load(&path);
        Rng::new(1).shuffle(&mut all);
        // Questions like the ones it knows: every second one.
        let (train, test): (Vec<_>, Vec<_>) = all
            .iter()
            .cloned()
            .enumerate()
            .partition(|(i, _)| i % 2 == 0);
        let strip = |v: Vec<(usize, Question)>| v.into_iter().map(|(_, q)| q).collect::<Vec<_>>();
        report("Known subjects", &strip(train), &strip(test), price);
        // Subjects it has never seen: every second subject.
        let mut subjects: Vec<String> = all.iter().map(|q| q.subject.clone()).collect();
        subjects.sort();
        subjects.dedup();
        let known = |q: &Question| {
            subjects
                .iter()
                .position(|s| *s == q.subject)
                .is_some_and(|i| i % 2 == 0)
        };
        let (train, test): (Vec<_>, Vec<_>) = all.into_iter().partition(known);
        report("New subjects", &train, &test, price);
        return;
    }
    let router = Router::learn(&generate(2_000, 1));
    let own = args.positional();
    if own.is_empty() {
        report(
            "Invented questions",
            &generate(2_000, 1),
            &generate(2_000, 2),
            price,
        );
    }
    let examples = ["What does the word invoice mean?".to_string(), "Calculate: a battery costs 840 euros, minus 15% discount, plus 20% tax, split between 4 departments. How much does each pay?".into()];
    for q in if own.is_empty() {
        &examples[..]
    } else {
        &own[..]
    } {
        let p = router.easy(q);
        println!(
            "{} ({:.0}% that the small model is right): {q}",
            if p >= 0.7 {
                "small model"
            } else {
                "large model"
            },
            p * 100.0
        );
    }
}
