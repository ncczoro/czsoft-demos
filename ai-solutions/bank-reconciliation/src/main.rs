use bank_reconciliation::{Decision, evaluate, generate, reconcile};
use czai::cli::{self, Args};
use czai::text::format_vnd;

fn main() {
    let args = Args::parse();
    let seeds: Vec<u64> = if args.flag("--eval") {
        (1..=20).collect()
    } else {
        vec![2026]
    };
    let (mut auto, mut correct, mut payments, mut review, mut alarms) = (0, 0, 0, 0, 0);
    for &seed in &seeds {
        let g = generate(seed);
        let decisions = reconcile(&g.invoices, &g.transfers);
        if seeds.len() == 1 {
            let rows: Vec<Vec<String>> = g
                .transfers
                .iter()
                .zip(&decisions)
                .take(25)
                .map(|(t, d)| {
                    let decision = match d {
                        Decision::Matched(n, s) => {
                            format!("matched {} (score {s:.1})", n.join("+"))
                        }
                        Decision::Review(c) => format!("REVIEW: {}", c.join(" / ")),
                        Decision::NoInvoice => "no invoice".into(),
                    };
                    vec![
                        t.date.to_string(),
                        format_vnd(t.amount),
                        t.memo.chars().take(48).collect(),
                        decision,
                    ]
                })
                .collect();
            println!(
                "{}\n(first 25 of {} transfers)\n",
                cli::table(&["Date", "Amount", "Memo", "Decision"], &rows),
                g.transfers.len()
            );
        }
        let s = evaluate(&g, &decisions);
        auto += s.auto_matched;
        correct += s.correct;
        payments += s.payments;
        review += s.review;
        alarms += s.false_alarms;
    }
    println!("Over {} generated month(s):", seeds.len());
    println!(
        "  automatic matches right: {correct}/{auto} ({})",
        cli::percent(correct as f64 / auto as f64)
    );
    println!(
        "  payments matched automatically: {correct}/{payments} ({})",
        cli::percent(correct as f64 / payments as f64)
    );
    println!("  sent to a person: {review}; non-payments matched to an invoice: {alarms}");
}
