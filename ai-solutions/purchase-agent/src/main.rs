use czai::cli::{self, Args};
use purchase_agent::{BUDGETS, Ledger, REQUESTS, decide, describe, lines_right, read_request};

fn main() {
    let _args = Args::parse();
    let llm = cli::model_or_exit();
    let mut ledger = Ledger::default();
    let (mut right, mut flags_right, mut calls, mut sent_back) = (0, 0, 0, 0);
    for (n, r) in REQUESTS.iter().enumerate() {
        println!("#{} [{}] {}", n + 1, r.department, r.text);
        let run = match read_request(llm.as_ref(), r.text) {
            Ok(run) => run,
            Err(e) => {
                println!("  model error: {e}\n");
                continue;
            }
        };
        calls += run.calls.len();
        let lines: Vec<String> = run
            .lines
            .iter()
            .map(|(i, q)| format!("{q} × {i}"))
            .collect();
        let ok = lines_right(&run, r);
        right += usize::from(ok);
        let flagged = !run.flags.is_empty();
        flags_right += usize::from(flagged == r.expect_flag);
        println!(
            "  lines: {} {}",
            if lines.is_empty() {
                "-".to_string()
            } else {
                lines.join(", ")
            },
            if ok { "✓" } else { "✗" }
        );
        for f in &run.flags {
            println!("  flag: {f}");
        }
        for c in run.calls.iter().filter(|c| c.starts_with('✗')) {
            println!("  refused: {}", &c['✗'.len_utf8() + 1..]);
        }
        if run.sent_back {
            sent_back += 1;
            println!("  (asked once to add or flag an item it left out)");
        }
        if flagged != r.expect_flag {
            println!(
                "  ✗ {}",
                if r.expect_flag {
                    "should have flagged part of it"
                } else {
                    "flagged without reason"
                }
            );
        }
        for line in describe(&decide(&mut ledger, r.department, &run.lines)) {
            println!("  → {line}");
        }
        println!();
    }
    println!("Remaining budgets:");
    for (d, _) in BUDGETS {
        println!(
            "  {d}: {} đ",
            czai::text::group_thousands(ledger.remaining(d))
        );
    }
    println!(
        "\nLines exactly right: {right} of {n}; flags right: {flags_right} of {n}; reminded once: {sent_back}; {calls} tool calls.",
        n = REQUESTS.len()
    );
}
