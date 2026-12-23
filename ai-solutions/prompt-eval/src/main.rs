//! Runs every prompt version on the test set, compares them, and decides what may be released.

use czai::cli::{self, Args};
use prompt_eval::{Case, Outcome, gate, prompts, report, run, score, test_set};

fn show(case: &Case, o: &Outcome) -> String {
    format!(
        "{} {}",
        o.team.as_deref().unwrap_or("invalid"),
        if o.urgent == Some(true) { "urgent" } else { "" }
    )
    .trim()
    .to_string()
        + if o.right(case) { "" } else { " ✗" }
}

fn main() {
    let args = Args::parse();
    let llm = cli::model_or_exit();
    let model = llm.label();
    let cases = test_set();
    let prompts = prompts();
    println!(
        "Model: {model}. {} messages, {} prompt versions.\n",
        cases.len(),
        prompts.len()
    );

    let mut results = Vec::new();
    for p in &prompts {
        eprintln!(
            "running {} ({} characters)…",
            p.name,
            p.text.chars().count()
        );
        let out = run(llm.as_ref(), p, &cases);
        if let Some(dir) = args.value("--out") {
            let path = format!("{dir}/{}.json", p.name);
            let body =
                serde_json::to_string_pretty(&report(p, &model, &cases, &out)).expect("json");
            std::fs::create_dir_all(&dir)
                .and_then(|_| std::fs::write(&path, body))
                .expect("write report");
        }
        results.push(out);
    }

    let mut rows = Vec::new();
    for (p, out) in prompts.iter().zip(&results) {
        let s = score(&cases, out);
        rows.push(vec![
            format!("{} ({})", p.name, p.hash),
            format!("{} of {}", s.right, s.total),
            format!("{} of {}", s.team_right, s.total),
            format!("{} of {}", s.urgent_caught, s.urgent_total),
            s.false_urgent.to_string(),
            format!("{} of {}", s.held_out_right, s.held_out_total),
            format!(
                "{} of {}",
                s.right - s.held_out_right,
                s.total - s.held_out_total
            ),
            format!("{} of {}", s.valid, s.total),
            format!("{:.1} s", s.mean_ms / 1000.0),
        ]);
    }
    println!(
        "{}",
        cli::table(
            &[
                "Prompt",
                "All right",
                "Team right",
                "Urgent flagged",
                "False urgent",
                "Held-out right",
                "Dev right",
                "Valid JSON",
                "Time per message"
            ],
            &rows
        )
    );

    // Each candidate against the version in production (v1), then v3 against v2.
    let pairs = [(0, 1), (0, 2), (1, 2)];
    for (b, c) in pairs {
        let g = gate(&cases, &results[b], &results[c]);
        println!(
            "{} replacing {}: {}. Better on {}, worse on {} (p = {:.3}).",
            prompts[c].name,
            prompts[b].name,
            if g.pass { "PASS" } else { "BLOCKED" },
            g.improvements.len(),
            g.regressions.len(),
            g.p_value
        );
        for r in &g.reasons {
            println!("  - {r}");
        }
        if g.pass && g.improvements.len() > g.regressions.len() && g.p_value >= 0.05 {
            println!(
                "  - better, but not yet evidence (p ≥ 0.05): add messages before trusting the gain"
            );
        }
        for id in &g.regressions {
            let i = cases.iter().position(|c| &c.id == id).expect("case");
            println!(
                "  worse {id}: \"{}\" expected {}{}; {} said {}, {} says {}",
                cases[i].text,
                cases[i].team,
                if cases[i].urgent { " urgent" } else { "" },
                prompts[b].name,
                show(&cases[i], &results[b][i]),
                prompts[c].name,
                show(&cases[i], &results[c][i]),
            );
        }
        println!();
    }

    // Messages every version gets wrong: the next thing to look at.
    let mut stubborn = Vec::new();
    for (i, case) in cases.iter().enumerate() {
        if results.iter().all(|r| !r[i].right(case)) {
            stubborn.push(vec![
                case.id.clone(),
                case.text.clone(),
                format!("{}{}", case.team, if case.urgent { " urgent" } else { "" }),
                results
                    .iter()
                    .map(|r| show(case, &r[i]))
                    .collect::<Vec<_>>()
                    .join(" | "),
            ]);
        }
    }
    println!("Wrong with every version ({}):", stubborn.len());
    println!(
        "{}",
        cli::table(&["Id", "Message", "Expected", "v1 | v2 | v3"], &stubborn)
    );
}
