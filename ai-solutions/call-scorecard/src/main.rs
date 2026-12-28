use call_scorecard::{CALLS, Call, Card, FORBIDDEN, Mark, NEW_CALLS, POINTS, by_keywords, check};
use czai::cli::{self, Args};

fn show(c: &Card) {
    for (p, m) in POINTS.iter().zip(&c.marks) {
        match m {
            Mark::Met(n, words) => println!("  ✓ {}  (line {n}: \"{words}\")", p.question),
            Mark::NotMet => println!("  ✗ {}", p.question),
            Mark::Unproven => println!("  ? {}: listen to the call", p.question),
        }
    }
    println!("  Score {} of 100", c.score);
    for p in &c.problems {
        println!("  ! {p}");
    }
}

fn main() {
    let args = Args::parse();
    let llm = cli::model_or_exit();
    println!("Model: {}\n", llm.label());
    if let Some(path) = args.positional().first() {
        let text = std::fs::read_to_string(path).unwrap_or_else(|e| {
            eprintln!("{path}: {e}");
            std::process::exit(1);
        });
        show(&check(llm.as_ref(), &text).unwrap_or_else(|e| cli::fail(e)));
        return;
    }
    if args.flag("--eval") {
        measure(
            llm.as_ref(),
            "Calls used while writing the instructions",
            &CALLS,
        );
        measure(llm.as_ref(), "Calls written afterwards", &NEW_CALLS);
        return;
    }
    for call in &CALLS[..3] {
        println!("{}", call.name);
        show(&check(llm.as_ref(), call.text).unwrap_or_else(|e| cli::fail(e)));
        println!();
    }
}

fn measure(llm: &dyn czai::llm::Llm, title: &str, calls: &[Call]) {
    let (mut right, mut unproven, mut keywords, mut early, mut flagged) = (0, 0, 0, 0, 0);
    println!("{title}\n");
    for call in calls {
        let c = check(llm, call.text).unwrap_or_else(|e| cli::fail(e));
        println!("{}: {} of 100", call.name, c.score);
        for p in &c.problems {
            println!("  ! {p}");
        }
        let by_words = by_keywords(call.text);
        for (i, m) in c.marks.iter().chain(&c.forbidden).enumerate() {
            let name = POINTS
                .iter()
                .map(|p| p.id)
                .chain(FORBIDDEN.map(|f| f.0))
                .nth(i)
                .expect("an item");
            match m {
                Mark::Unproven => unproven += 1,
                _ if matches!(m, Mark::Met(..)) == call.truth[i] => right += 1,
                _ => println!("  WRONG: {name} should be {}: {m:?}", call.truth[i]),
            }
            keywords += usize::from(by_words[i] == call.truth[i]);
        }
        let told = c.problems.iter().any(|p| p.starts_with("account"));
        early += usize::from(told && call.too_early);
        flagged += usize::from(told && !call.too_early);
    }
    let all = calls.len() * 9;
    println!(
        "\nItems right: {right} of {all}, left to the team lead: {unproven}, wrong: {}. Key words alone: {keywords}",
        all - right - unproven
    );
    println!(
        "Account details given too early: {early} of {} found, {flagged} false\n",
        calls.iter().filter(|c| c.too_early).count()
    );
}
