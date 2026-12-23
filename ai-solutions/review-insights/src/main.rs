use czai::cli::{self, Args};
use review_insights::{ASPECTS, evaluate, generate, handwritten, opinions, summarise};

fn main() {
    let args = Args::parse();
    let words = args.positional();
    if !words.is_empty() {
        for o in opinions(&words.join(" ")) {
            println!(
                "{:<10} {}  \"{}\"",
                o.aspect,
                if o.sign > 0 { "+" } else { "−" },
                o.clause
            );
        }
        return;
    }
    let reviews: Vec<String> = generate(1000, 11).into_iter().map(|(r, _)| r).collect();
    let summary = summarise(&reviews);
    println!("1,000 generated reviews, by aspect:\n");
    let rows: Vec<Vec<String>> = ASPECTS
        .iter()
        .map(|(key, label, _)| {
            let t = summary.get(key).cloned().unwrap_or_default();
            let total = t.positive + t.negative;
            vec![
                label.to_string(),
                t.positive.to_string(),
                t.negative.to_string(),
                cli::percent(if total == 0 {
                    0.0
                } else {
                    t.negative as f64 / total as f64
                }),
                t.examples.first().cloned().unwrap_or_default(),
            ]
        })
        .collect();
    println!(
        "{}",
        cli::table(
            &[
                "Aspect",
                "Positive",
                "Negative",
                "Negative share",
                "Example complaint"
            ],
            &rows
        )
    );

    let (r, e, x) = evaluate(&generate(1000, 99));
    println!("\nGenerated test set: {r}/{e} aspect opinions read right, {x} extra.");
    let hand = handwritten();
    let (r, e, x) = evaluate(&hand);
    println!("Hand-written reviews: {r}/{e} aspect opinions read right, {x} extra.");
    if args.flag("--verbose") {
        for (review, labels) in &hand {
            let found: Vec<String> = opinions(review)
                .iter()
                .map(|o| format!("{}{}", o.aspect, if o.sign > 0 { "+" } else { "−" }))
                .collect();
            let want: Vec<String> = labels
                .iter()
                .map(|(a, s)| format!("{a}{}", if *s > 0 { "+" } else { "−" }))
                .collect();
            println!(
                "{review}\n   expected {}  found {}",
                want.join(" "),
                found.join(" ")
            );
        }
    }
}
