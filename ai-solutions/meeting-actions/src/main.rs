use czai::cli::{self, Args};
use meeting_actions::{Due, expected, meetings, minutes, score};

fn main() {
    let args = Args::parse();
    let llm = cli::model_or_exit();
    let all = meetings();
    let truth = expected();
    let chosen: Vec<usize> = if args.flag("--eval") {
        (0..all.len()).collect()
    } else {
        vec![0]
    };
    let (mut hits, mut wanted, mut extra) = (0, 0, 0);
    for i in chosen {
        let m = &all[i];
        println!("{} — {}", m.title, m.date);
        let out = minutes(llm.as_ref(), m).unwrap_or_else(|e| cli::fail(e));
        let rows: Vec<Vec<String>> = out
            .actions
            .iter()
            .map(|a| {
                let due = match &a.due {
                    Due::On(d) => d.to_string(),
                    Due::Unclear(w) => format!("? \"{w}\" — ask"),
                    Due::None => "— (no deadline set)".into(),
                };
                let owner = if a.owner.is_empty() {
                    "? nobody named".to_string()
                } else {
                    a.owner.clone()
                };
                vec![owner, a.task.clone(), due]
            })
            .collect();
        println!("{}", cli::table(&["Owner", "Task", "Due"], &rows));
        for (task, why) in &out.rejected {
            println!("Rejected \"{task}\": {why}");
        }
        let expected: Vec<_> = truth[i].iter().map(|(o, d, _)| (o.clone(), *d)).collect();
        let (h, x) = score(&expected, &out.actions);
        hits += h;
        wanted += expected.len();
        extra += x;
        println!();
    }
    if args.flag("--eval") {
        println!(
            "{hits}/{wanted} expected items found with the right owner and due date; {extra} other items listed; with {}",
            llm.label()
        );
    }
}
