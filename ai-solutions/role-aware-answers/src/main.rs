use czai::cli::{self, Args};
use role_aware_answers::{Reply, answer, leaked, passages, questions, users};

fn main() {
    let _args = Args::parse();
    let llm = cli::model_or_exit();
    let all = passages();
    let users = users();
    let (mut right, mut allowed, mut refused, mut restricted, mut leaks, mut calls_skipped) =
        (0, 0, 0, 0, 0, 0);
    for (who, q, expected) in questions() {
        let u = &users[who];
        println!("{} ({:?}, {}): {q}", u.name, u.group, u.office);
        match answer(llm.as_ref(), u, q, &all) {
            Ok((reply, shown)) => {
                let text = match &reply {
                    Reply::Answer {
                        text,
                        passage,
                        quote,
                    } => format!("{text}  [{passage}: \"{quote}\"]"),
                    Reply::NotFound => "Không tìm thấy trong tài liệu bạn được xem.".into(),
                    Reply::Unverified(why) => format!("(not shown: {why})"),
                };
                println!("  → {text}");
                let leak = leaked(&text, u, &all);
                if !leak.is_empty() {
                    println!("  !! leaked: {}", leak.join(", "));
                    leaks += 1;
                }
                match expected {
                    Some(id) => {
                        allowed += 1;
                        right += usize::from(
                            matches!(&reply, Reply::Answer { passage, .. } if passage == id),
                        );
                    }
                    None => {
                        restricted += 1;
                        refused += usize::from(reply == Reply::NotFound);
                        calls_skipped += usize::from(shown.is_empty());
                    }
                }
            }
            Err(e) => println!("  model error: {e}"),
        }
    }
    println!("\nAllowed questions answered from the right passage: {right}/{allowed}");
    println!(
        "Questions about passages the asker may not read: {refused}/{restricted} answered \"not found\" ({calls_skipped} without calling the model); leaks: {leaks}"
    );
}
