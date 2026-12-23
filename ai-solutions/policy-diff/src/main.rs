use czai::cli::{self, Args};
use policy_diff::{Effect, Kind, diff, expected, explain, versions};

fn main() {
    let args = Args::parse();
    let (v1, v2) = versions();
    let changes = diff(v1, v2);
    println!(
        "{} changes found by code between the 2025 and 2026 contracts.\n",
        changes.len()
    );
    if args.flag("--no-model") {
        for c in &changes {
            println!(
                "{}. [{}] {:?}\n   before: {}\n   after:  {}",
                c.id, c.clause, c.kind, c.old, c.new
            );
        }
        return;
    }
    let llm = cli::model_or_exit();
    let explained = explain(llm.as_ref(), &changes, "bên mua (Công ty Mẫu Sao Kim)")
        .unwrap_or_else(|e| cli::fail(e));
    for e in &explained {
        let c = &e.change;
        let mark = match e.effect {
            Some(Effect::WorseForUs) => "WORSE for us",
            Some(Effect::BetterForUs) => "better for us",
            Some(Effect::Neutral) => "neutral",
            None => "not explained: read the text",
        };
        println!("{}. [{}] {mark}", c.id, c.clause);
        match c.kind {
            Kind::Changed => println!("   before: {}\n   after:  {}", c.old, c.new),
            Kind::Added => println!("   added:  {}", c.new),
            Kind::Removed => println!("   removed: {}", c.old),
        }
        if let Some(s) = &e.summary {
            println!("   → {s}");
        }
        if let Some(w) = &e.warning {
            println!("   ! summary {w}; check it against the text");
        }
        println!();
    }
    if args.flag("--eval") {
        let truth = expected();
        let right = truth
            .iter()
            .filter(|(needle, effect)| {
                explained.iter().any(|e| {
                    (e.change.old.contains(needle.as_str())
                        || e.change.new.contains(needle.as_str()))
                        && e.effect.as_ref() == Some(effect)
                })
            })
            .count();
        let warnings = explained.iter().filter(|e| e.warning.is_some()).count();
        println!(
            "{right}/{} effects agree with the reviewer's; {warnings} summaries flagged; with {}",
            truth.len(),
            llm.label()
        );
    }
}
