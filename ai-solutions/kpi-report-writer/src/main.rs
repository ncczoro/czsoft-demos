use czai::cli::{self, Args};
use kpi_report_writer::{Problem, check, facts, months, mutate, write_report, written_numbers};

fn main() {
    let args = Args::parse();
    let seed = args
        .value("--seed")
        .and_then(|s| s.parse().ok())
        .unwrap_or(2026);
    let llm = cli::model_or_exit();
    let data = months(seed);
    let (mut first_ok, mut final_ok, mut numbers, mut wrong_first) = (0, 0, 0, 0);
    let (mut mutations, mut caught, mut flips, mut flips_caught) = (0, 0, 0, 0);
    let mut missed: Vec<String> = Vec::new();
    let reports = data.len() - 1;
    for i in 1..data.len() {
        let f = facts(&data[i], &data[i - 1]);
        println!("== Report for {} ==", data[i].name);
        let draft = match write_report(llm.as_ref(), &data[i].name, &f) {
            Ok(d) => d,
            Err(e) => {
                println!("model error: {e}\n");
                continue;
            }
        };
        numbers += written_numbers(&draft.first).len();
        wrong_first += draft
            .first_problems
            .iter()
            .filter(|p| matches!(p, Problem::Unknown(_) | Problem::Direction { .. }))
            .count();
        if draft.rewritten {
            println!("First draft:\n{}\n", draft.first);
            for p in &draft.first_problems {
                println!("  ✗ {}", p.describe());
            }
            println!();
        } else {
            first_ok += 1;
        }
        println!("{}\n", draft.last);
        if draft.last_problems.is_empty() {
            final_ok += 1;
            println!(
                "  ✓ every number matches a fact ({} numbers){}\n",
                written_numbers(&draft.last).len(),
                if draft.rewritten {
                    ", after one rewrite"
                } else {
                    ""
                }
            );
            // Would the check notice if a number or a direction were wrong?
            for w in written_numbers(&draft.last) {
                for factor in [0.9, 1.1] {
                    let changed = mutate(&draft.last, &w, factor);
                    if changed == draft.last {
                        continue; // rounding hides a 10% change in a coarse number like "0,4 triệu"
                    }
                    mutations += 1;
                    if check(&changed, &f).is_empty() {
                        missed.push(w.text.clone());
                    } else {
                        caught += 1;
                    }
                }
            }
            for (from, to) in [("tăng", "giảm"), ("giảm", "tăng")] {
                for (at, _) in draft.last.match_indices(from) {
                    flips += 1;
                    let flipped = format!(
                        "{}{to}{}",
                        &draft.last[..at],
                        &draft.last[at + from.len()..]
                    );
                    flips_caught += usize::from(!check(&flipped, &f).is_empty());
                }
            }
        } else {
            println!("  ✗ needs a person:");
            for p in &draft.last_problems {
                println!("    - {}", p.describe());
            }
            println!();
        }
    }
    println!(
        "Reports passing the check on the first draft: {first_ok} of {reports}; after one rewrite: {final_ok} of {reports}."
    );
    println!(
        "Numbers in first drafts: {numbers}; wrong numbers or directions found in them: {wrong_first}."
    );
    println!(
        "Check sensitivity on the passing reports: {caught} of {mutations} numbers changed by ±10% caught; {flips_caught} of {flips} flipped tăng/giảm caught."
    );
    if !missed.is_empty() {
        println!(
            "Changed numbers the check let through (they matched another fact): {}",
            missed.join(", ")
        );
    }
}
