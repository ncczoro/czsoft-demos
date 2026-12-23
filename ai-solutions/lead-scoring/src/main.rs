use czai::cli;
use czai::ml::auc;
use lead_scoring::{ATTRIBUTES, Scorecard, bands, generate};

fn main() {
    let history = generate(4000, 1);
    let card = Scorecard::learn(&history);
    println!(
        "Scorecard learnt from 4,000 past leads ({} won). Base: {} points.\n",
        history.iter().filter(|l| l.won).count(),
        card.base
    );
    let mut rows = Vec::new();
    for (g, (name, options)) in ATTRIBUTES.iter().enumerate() {
        for (v, option) in options.iter().enumerate() {
            rows.push(vec![
                if v == 0 {
                    name.to_string()
                } else {
                    String::new()
                },
                option.to_string(),
                format!("{:+}", card.points[g][v]),
            ]);
        }
    }
    println!("{}", cli::table(&["Attribute", "Value", "Points"], &rows));

    let new = generate(2000, 3);
    let labels: Vec<bool> = new.iter().map(|l| l.won).collect();
    let scores: Vec<f64> = new.iter().map(|l| card.score(&l.values).0 as f64).collect();
    let probs: Vec<f64> = new.iter().map(|l| card.probability(&l.values)).collect();
    println!(
        "\nOn 2,000 other leads: AUC {:.3} with whole points, {:.3} with the exact model.\n",
        auc(&scores, &labels),
        auc(&probs, &labels)
    );
    let rows: Vec<Vec<String>> = bands(&card, &new, &[80, 100, 120, 140])
        .into_iter()
        .map(|(band, n, won)| {
            vec![
                band,
                n.to_string(),
                won.to_string(),
                cli::percent(if n == 0 { 0.0 } else { won as f64 / n as f64 }),
            ]
        })
        .collect();
    println!(
        "{}",
        cli::table(&["Score", "Leads", "Won", "Win rate"], &rows)
    );

    let best = new
        .iter()
        .max_by_key(|l| card.score(&l.values).0)
        .expect("leads");
    let (score, parts) = card.score(&best.values);
    println!("\nTop lead {} scores {score}:", best.id);
    for (name, value, points) in parts {
        println!("  {name}: {value} ({points:+})");
    }
}
