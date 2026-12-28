use czai::cli::{self, Args};
use policy_conflicts::{DOCUMENTS, REAL, TOPICS, TRUTH, conflicts, read};

fn main() {
    let args = Args::parse();
    let llm = cli::model_or_exit();
    println!("Model: {}\n", llm.label());
    let mut rules = Vec::new();
    let mut dropped = 0;
    for (i, d) in DOCUMENTS.iter().enumerate() {
        let (r, n) = read(llm.as_ref(), i, d).unwrap_or_else(|e| cli::fail(e));
        rules.extend(r);
        dropped += n;
    }
    let found = conflicts(&rules);
    for (title, scope) in [
        ("Contradictions", false),
        (
            "Different figures for different groups, probably intended",
            true,
        ),
    ] {
        println!("{title}:");
        for c in found.iter().filter(|c| c.only_scope == scope) {
            let topic = TOPICS.iter().find(|t| t.id == c.topic).expect("a topic");
            println!("\n  {}", topic.about);
            let mut list: Vec<_> = c.rules.iter().collect();
            list.sort_by_key(|r| std::cmp::Reverse(DOCUMENTS[r.document].date));
            for r in list {
                let d = &DOCUMENTS[r.document];
                println!("    {} ({}): \"{}\"", d.name, d.date, r.quote);
            }
        }
        println!();
    }
    if args.flag("--eval") {
        let right = TRUTH
            .iter()
            .filter(|(d, t, v)| {
                rules
                    .iter()
                    .any(|r| r.document == *d && r.topic == *t && r.value == *v)
            })
            .count();
        let wrong: Vec<_> = rules
            .iter()
            .filter(|r| !TRUTH.contains(&(r.document, r.topic, r.value)))
            .collect();
        for r in &wrong {
            println!(
                "WRONG: {} {} = {}: \"{}\"",
                DOCUMENTS[r.document].name, r.topic, r.value, r.quote
            );
        }
        for (d, t, v) in TRUTH.iter().filter(|(d, t, v)| {
            !rules
                .iter()
                .any(|r| r.document == *d && r.topic == *t && r.value == *v)
        }) {
            println!("MISSED: {} {t} = {v}", DOCUMENTS[*d].name);
        }
        let real: Vec<_> = found
            .iter()
            .filter(|c| !c.only_scope)
            .map(|c| c.topic)
            .collect();
        println!(
            "\nFigures read rightly: {right} of {}, wrong: {}, dropped without proof: {dropped}",
            TRUTH.len(),
            wrong.len()
        );
        println!(
            "Contradictions found: {} of {}, false: {}",
            REAL.iter().filter(|t| real.contains(t)).count(),
            REAL.len(),
            real.iter().filter(|t| !REAL.contains(t)).count()
        );
    }
}
