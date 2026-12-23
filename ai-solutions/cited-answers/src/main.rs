use cited_answers::{Reply, Retriever, ask, policy, questions};
use czai::cli::{self, Args};

fn main() {
    let args = Args::parse();
    let retriever = Retriever::new(policy());
    let all = questions();

    if args.flag("--retrieval") {
        // No model needed: does the right passage reach the top three?
        let answerable: Vec<_> = all.iter().filter(|(_, p)| !p.is_empty()).collect();
        let hits = answerable
            .iter()
            .filter(|(q, p)| retriever.top(q, 3).iter().any(|x| &x.id == p))
            .count();
        if args.flag("--verbose") {
            for (q, expected) in &all {
                let found: Vec<String> = retriever
                    .scored(q, 3)
                    .iter()
                    .map(|(p, s)| format!("{} {s:.1}", p.id))
                    .collect();
                println!(
                    "{q}\n   expected [{expected}]  found {}",
                    if found.is_empty() {
                        "nothing".into()
                    } else {
                        found.join(", ")
                    }
                );
            }
        }
        let declined = all
            .iter()
            .filter(|(q, p)| p.is_empty() && retriever.top(q, 3).is_empty())
            .count();
        let unanswerable = all.iter().filter(|(_, p)| p.is_empty()).count();
        println!("Right passage in the top 3: {hits}/{}", answerable.len());
        println!("Unrelated questions stopped before the model: {declined}/{unanswerable}");
        return;
    }

    let llm = cli::model_or_exit();
    let asked: Vec<(String, String)> = match args.positional() {
        words if !words.is_empty() => vec![(words.join(" "), String::new())],
        _ if args.flag("--eval") => all.clone(),
        _ => all
            .iter()
            .take(3)
            .cloned()
            .chain(all.iter().rev().take(1).cloned())
            .collect(),
    };
    let mut good = 0;
    for (question, expected) in &asked {
        let reply = ask(llm.as_ref(), &retriever, question).unwrap_or_else(|e| cli::fail(e));
        let ok = match &reply {
            Reply::Answer { citations, .. } => {
                !expected.is_empty() && citations.iter().any(|(id, _)| id == expected)
            }
            Reply::NotInPolicy => expected.is_empty(),
            Reply::Unverified(_) => false,
        };
        good += usize::from(ok);
        println!("Q: {question}");
        match reply {
            Reply::Answer { text, citations } => {
                println!("A: {text}");
                for (id, quote) in citations {
                    println!("   [{id}] \"{quote}\"");
                }
            }
            Reply::NotInPolicy => {
                println!("A: Chính sách không nói về điều này; nhân viên sẽ trả lời bạn.")
            }
            Reply::Unverified(text) => println!("A: (held for staff: could not verify \"{text}\")"),
        }
        println!();
    }
    if args.flag("--eval") {
        println!(
            "{good}/{} questions answered from the right passage, or correctly declined, with {}",
            asked.len(),
            llm.label()
        );
    }
}
