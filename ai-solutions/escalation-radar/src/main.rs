use czai::cli;
use czai::ml::auc;
use escalation_radar::{Radar, generate, hidden_rule, simple_rule, top_share};

fn main() {
    let history = generate(3000, 1);
    let radar = Radar::train(&history);
    let open = generate(1000, 2);
    let scores: Vec<f64> = open.iter().map(|c| radar.risk(c).probability).collect();
    let labels: Vec<bool> = open.iter().map(|c| c.escalated).collect();
    let escalations = labels.iter().filter(|l| **l).count();

    println!("Trained on 3,000 past cases; tested on 1,000 others ({escalations} escalated).\n");
    let mut order: Vec<usize> = (0..open.len()).collect();
    order.sort_by(|&a, &b| scores[b].total_cmp(&scores[a]));
    let rows: Vec<Vec<String>> = order
        .iter()
        .take(8)
        .map(|&i| {
            let r = radar.risk(&open[i]);
            let why: Vec<String> = r
                .reasons
                .iter()
                .map(|(n, v)| {
                    format!(
                        "{n}: {}",
                        if v.fract() == 0.0 {
                            format!("{v:.0}")
                        } else {
                            format!("{v:.1}")
                        }
                    )
                })
                .collect();
            vec![
                open[i].id.clone(),
                cli::percent(r.probability),
                why.join("; "),
                if open[i].escalated { "yes" } else { "no" }.into(),
            ]
        })
        .collect();
    println!(
        "Riskiest open cases:\n{}",
        cli::table(&["Case", "Risk", "Why", "Escalated?"], &rows)
    );

    let best: Vec<f64> = open.iter().map(|c| hidden_rule(&c.signals)).collect();
    println!(
        "\nAUC: {:.3} (0.5 is chance, 1.0 is perfect; the rule that generated the data scores {:.3})",
        auc(&scores, &labels),
        auc(&best, &labels)
    );
    let flagged = open.iter().filter(|c| simple_rule(c)).count();
    let rule_hits = open
        .iter()
        .filter(|c| simple_rule(c) && c.escalated)
        .count();
    let (p, r) = top_share(&scores, &labels, flagged as f64 / open.len() as f64);
    println!(
        "Simple rule (threat, or 4+ contacts): flags {flagged} cases, {rule_hits} escalated ({} precision, {} of escalations).",
        cli::percent(rule_hits as f64 / flagged.max(1) as f64),
        cli::percent(rule_hits as f64 / escalations.max(1) as f64)
    );
    println!(
        "Radar, same number of cases: {} precision, {} of escalations.",
        cli::percent(p),
        cli::percent(r)
    );
    let (p10, r10) = top_share(&scores, &labels, 0.1);
    println!(
        "Radar, riskiest 10%: {} precision, {} of escalations.\n",
        cli::percent(p10),
        cli::percent(r10)
    );
    let rows: Vec<Vec<String>> = radar
        .weights()
        .into_iter()
        .map(|(n, w)| vec![n, format!("{w:+.2}")])
        .collect();
    println!(
        "What the model learnt (weight per standard deviation):\n{}",
        cli::table(&["Signal", "Weight"], &rows)
    );
}
