use collections_assistant::{customers, draft, plan, today};
use czai::cli::{self, Args};
use czai::text::format_vnd;

fn main() {
    let args = Args::parse();
    let customers = customers();
    if args.flag("--plan") {
        let rows: Vec<Vec<String>> = customers
            .iter()
            .map(|c| {
                let p = plan(c, today());
                vec![
                    c.company.to_string(),
                    format!("{:?}", p.stage),
                    p.days_overdue.to_string(),
                    format_vnd(p.total),
                    p.pay_by.map_or("-".into(), |d| d.to_string()),
                ]
            })
            .collect();
        println!(
            "{}",
            cli::table(
                &["Customer", "Stage", "Days overdue", "Owed", "Pay by"],
                &rows
            )
        );
        return;
    }
    let llm = cli::model_or_exit();
    let (mut first, mut second, mut failed) = (0, 0, 0);
    for c in &customers {
        let p = plan(c, today());
        println!(
            "== {} ({:?}, {} days overdue, {}) ==",
            c.company,
            p.stage,
            p.days_overdue,
            format_vnd(p.total)
        );
        match draft(llm.as_ref(), c, today()) {
            Ok(d) => {
                println!("{}\n", d.text.trim());
                if d.problems.is_empty() {
                    println!("→ ready for a person to approve (attempt {})\n", d.attempts);
                    if d.attempts == 1 {
                        first += 1;
                    } else {
                        second += 1;
                    }
                } else {
                    failed += 1;
                    println!(
                        "→ a person writes this one; problems after 2 attempts:\n   - {}\n",
                        d.problems.join("\n   - ")
                    );
                }
            }
            Err(e) => {
                failed += 1;
                println!("→ model error: {e}\n");
            }
        }
    }
    println!(
        "Passed all checks: {first} on the first draft, {second} after one rewrite; {failed} left to a person."
    );
}
