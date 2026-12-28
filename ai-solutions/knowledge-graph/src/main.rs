use czai::cli::{self, Args};
use knowledge_graph::{Graph, NOTES, QUESTIONS, ask, ask_with_search, by_hand, facts, names, same};

fn main() {
    let args = Args::parse();
    let llm = cli::model_or_exit();
    println!("Model: {}\n", llm.label());
    let found = names(llm.as_ref(), &NOTES).unwrap_or_else(|e| cli::fail(e));
    let all = facts(llm.as_ref(), &NOTES, &found).unwrap_or_else(|e| cli::fail(e));
    let g = Graph::build(&all);
    println!(
        "{} names and {} facts read from {} notes\n",
        found.len(),
        all.len(),
        NOTES.len()
    );
    let own = args.positional();
    if !own.is_empty() {
        for q in &own {
            println!("{q}");
            for a in ask(llm.as_ref(), &g, q).unwrap_or_else(|e| cli::fail(e)) {
                println!(
                    "  {}  ({}; notes {})",
                    a.name,
                    a.path.join(" → "),
                    a.notes
                        .iter()
                        .map(|n| (n + 1).to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }
        }
        return;
    }
    let eval = args.flag("--eval");
    if eval {
        let truth = by_hand();
        let alike = |a: &knowledge_graph::Fact, b: &knowledge_graph::Fact| {
            a.relation == b.relation
                && same(std::slice::from_ref(&a.first), &[&b.first])
                && same(std::slice::from_ref(&a.second), &[&b.second])
        };
        let right = truth
            .iter()
            .filter(|t| all.iter().any(|f| alike(f, t)))
            .count();
        for f in all.iter().filter(|f| !truth.iter().any(|t| alike(f, t))) {
            println!(
                "EXTRA: {} {} / {}: \"{}\"",
                f.relation, f.first, f.second, f.proof
            );
        }
        for t in truth.iter().filter(|t| !all.iter().any(|f| alike(f, t))) {
            println!("MISSING: {} {} / {}", t.relation, t.first, t.second);
        }
        println!(
            "Facts right: {right} of {}, {} wrong\n",
            truth.len(),
            all.len() - right
        );
    }
    let (mut ours, mut search) = ([0; 5], [0; 5]);
    for q in if eval {
        &QUESTIONS[..]
    } else {
        &QUESTIONS[5..9]
    } {
        println!("{}", q.text);
        let found = ask(llm.as_ref(), &g, q.text).unwrap_or_else(|e| cli::fail(e));
        for a in &found {
            println!(
                "  {}  ({}; notes {})",
                a.name,
                a.path.join(" → "),
                a.notes
                    .iter()
                    .map(|n| (n + 1).to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        if eval {
            let names: Vec<String> = found.into_iter().map(|a| a.name).collect();
            let plain =
                ask_with_search(llm.as_ref(), &NOTES, q.text, 5).unwrap_or_else(|e| cli::fail(e));
            println!(
                "  graph {}, search and read {}: {}",
                if same(&names, q.answer) {
                    "right"
                } else {
                    "WRONG"
                },
                if same(&plain, q.answer) {
                    "right"
                } else {
                    "wrong"
                },
                plain.join(", ")
            );
            ours[q.steps] += usize::from(same(&names, q.answer));
            search[q.steps] += usize::from(same(&plain, q.answer));
        }
    }
    if eval {
        let rows: Vec<Vec<String>> = (1..5)
            .map(|s| {
                let n = QUESTIONS.iter().filter(|q| q.steps == s).count();
                vec![
                    s.to_string(),
                    format!("{} of {n}", ours[s]),
                    format!("{} of {n}", search[s]),
                ]
            })
            .collect();
        println!(
            "\n{}",
            cli::table(&["Facts to join", "Graph", "Search and read"], &rows)
        );
        println!(
            "Right: graph {} of {}, search and read {}",
            ours.iter().sum::<usize>(),
            QUESTIONS.len(),
            search.iter().sum::<usize>()
        );
    }
}
