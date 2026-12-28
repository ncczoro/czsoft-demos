use czai::cli::{self, Args};
use czai::llm::Llm;
use workflow_builder::samples::{REQUESTS, Sample, UNSEEN, events};
use workflow_builder::{Workflow, build, in_one_go, run};

fn show(llm: &dyn Llm, request: &str) -> Option<Workflow> {
    println!("Request: {request}");
    let all = events();
    let b = build(llm, request, &all).unwrap_or_else(|e| cli::fail(e));
    for (i, m) in b.mistakes.iter().enumerate() {
        println!("  try {}: {}", i + 1, m.join("; "));
    }
    let Some(w) = &b.workflow else {
        println!("A person has to build this one.\n");
        return None;
    };
    println!("{w}");
    let hits: Vec<_> = all
        .iter()
        .map(|e| (e, run(w, e)))
        .filter(|(_, d)| !d.is_empty())
        .collect();
    println!(
        "Tried on {} sample events: starts for {}.",
        all.len(),
        hits.len()
    );
    if let Some((_, done)) = hits.first() {
        for a in done {
            println!("  for example {} to {}: {}", a.kind, a.to, a.text);
        }
    }
    println!();
    b.workflow
}

/// Right means: the right actions to the right receivers for every one of the sample events.
fn right(s: &Sample, w: Option<&Workflow>) -> bool {
    w.is_some_and(|w| events().iter().all(|e| s.right(e, &run(w, e))))
}

fn eval(llm: &dyn Llm, title: &str, list: &[Sample]) {
    let (mut ok, mut to_person, mut wrong, mut first) = (0, 0, 0, 0);
    for s in list {
        let w = show(llm, s.text);
        match (&w, right(s, w.as_ref())) {
            (_, true) => ok += 1,
            (None, _) => to_person += 1,
            _ => {
                wrong += 1;
                println!("  ^ WRONG\n");
            }
        }
        let plain = in_one_go(llm, s.text).unwrap_or_else(|e| cli::fail(e));
        first += usize::from(right(s, plain.as_ref()));
    }
    println!(
        "{title}: of {} requests on {} events each\n{}\n",
        list.len(),
        events().len(),
        cli::table(
            &["", "Right on all events", "Left to a person", "Wrong"],
            &[
                vec![
                    "checked, with corrections".into(),
                    ok.to_string(),
                    to_person.to_string(),
                    wrong.to_string()
                ],
                vec![
                    "first answer, unchecked".into(),
                    first.to_string(),
                    "0".into(),
                    (list.len() - first).to_string()
                ],
            ]
        )
    );
}

fn main() {
    let args = Args::parse();
    let llm = cli::model_or_exit();
    if args.flag("--eval") {
        eval(llm.as_ref(), "Used while writing the form", &REQUESTS);
        eval(llm.as_ref(), "Written afterwards", &UNSEEN);
        return;
    }
    let own = args.positional().join(" ");
    if own.is_empty() {
        for s in &REQUESTS[..3] {
            show(llm.as_ref(), s.text);
        }
    } else {
        show(llm.as_ref(), &own);
    }
}
