use agent_memory::{Answer, MESSAGES, Memory, QUESTIONS, answer, from_messages, read, right};
use czai::cli::{self, Args};
use czai::date::Date;

fn say(a: &Answer) -> String {
    match a {
        Answer::Known(f) => f
            .iter()
            .map(|f| format!("{} (since {}, message {})", f.value, f.from, f.source))
            .collect::<Vec<_>>()
            .join(", "),
        Answer::NotThen => "not known for that day".into(),
        Answer::NotKnown => "not known".into(),
    }
}

fn main() {
    let args = Args::parse();
    let llm = cli::model_or_exit();
    let today = Date::new(2026, 12, 28).expect("a date");
    let messages: Vec<(Date, &str)> = MESSAGES
        .iter()
        .map(|(d, m)| (Date::parse(d).expect("a date"), *m))
        .collect();
    let mut memory = Memory::default();
    let start = std::time::Instant::now();
    for (i, (d, m)) in messages.iter().enumerate() {
        let done = read(llm.as_ref(), &mut memory, m, *d, i + 1).unwrap_or_else(|e| cli::fail(e));
        if !done.is_empty() {
            println!("{d}  {m}\n            {}", done.join("; "));
        }
    }
    println!("\nIn the memory");
    let rows: Vec<Vec<String>> = memory
        .facts
        .iter()
        .map(|f| {
            vec![
                f.topic.into(),
                f.value.clone(),
                f.from.to_string(),
                f.until.map_or("now".into(), |d| d.to_string()),
                f.source.to_string(),
            ]
        })
        .collect();
    println!(
        "{}\n\nRead in {:.0} s\n",
        cli::table(&["Topic", "Value", "From", "Until", "Message"], &rows),
        start.elapsed().as_secs_f64()
    );
    let own = args.positional().join(" ");
    if !own.is_empty() {
        println!(
            "{own}\n  {}",
            say(&answer(llm.as_ref(), &memory, &own, today).unwrap_or_else(|e| cli::fail(e)))
        );
        return;
    }
    let all = args.flag("--eval");
    let mut score = [0; 3];
    let list = if all { &QUESTIONS[..] } else { &QUESTIONS[..6] };
    for q in list {
        let a = answer(llm.as_ref(), &memory, q.text, today).unwrap_or_else(|e| cli::fail(e));
        println!("{}\n  {}", q.text, say(&a));
        if !all {
            continue;
        }
        // The dates we print with an answer are not part of it.
        let bare = match &a {
            Answer::Known(f) => f
                .iter()
                .map(|f| f.value.clone())
                .collect::<Vec<_>>()
                .join(", "),
            other => say(other),
        };
        let last = from_messages(llm.as_ref(), &messages[messages.len() - 8..], q.text, today)
            .unwrap_or_else(|e| cli::fail(e));
        let whole =
            from_messages(llm.as_ref(), &messages, q.text, today).unwrap_or_else(|e| cli::fail(e));
        for (s, (name, a)) in score.iter_mut().zip([
            ("memory", &bare),
            ("last 8 messages", &last),
            ("all messages", &whole),
        ]) {
            let ok = right(q, a);
            *s += usize::from(ok);
            if !ok {
                println!("  WRONG, {name}: {}", a.replace('\n', " "));
            }
        }
    }
    if all {
        println!(
            "\nRight of {}: memory {}, last 8 messages {}, all messages in the prompt {}",
            list.len(),
            score[0],
            score[1],
            score[2]
        );
        println!(
            "Deleted on request: {} phone numbers; asked again: {}",
            memory.forget("phone"),
            say(&memory.ask("phone", today))
        );
    }
}
