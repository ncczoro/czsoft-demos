use czai::cli::{self, Args};
use onboarding_agent::{World, hires, onboard};

fn main() {
    let _args = Args::parse();
    let llm = cli::model_or_exit();
    let hires = hires();
    let mut world = World::new();
    let (mut finished, mut complete, mut refused, mut calls) = (0, 0, 0, 0);
    for h in &hires {
        println!(
            "== {} {} ({}) ==  note: {}",
            h.id,
            h.name,
            h.role,
            if h.note.is_empty() { "-" } else { h.note }
        );
        match onboard(llm.as_ref(), &mut world, &hires, h) {
            Ok(run) => {
                for s in &run.steps {
                    let input: Vec<String> = s
                        .input
                        .as_object()
                        .map(|o| {
                            o.iter()
                                .filter(|(k, _)| *k != "employee_id")
                                .map(|(k, v)| {
                                    format!(
                                        "{k}={}",
                                        v.as_str().map_or(v.to_string(), |t| {
                                            if t.chars().count() > 50 {
                                                format!(
                                                    "{}…",
                                                    t.chars().take(50).collect::<String>()
                                                )
                                            } else {
                                                t.to_string()
                                            }
                                        })
                                    )
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    println!(
                        "  {}{}({}) → {}",
                        if s.outcome.is_error { "✗ " } else { "" },
                        s.tool,
                        input.join(", "),
                        s.outcome.content.chars().take(110).collect::<String>()
                    );
                    refused += usize::from(s.outcome.is_error);
                }
                calls += run.steps.len();
                finished += usize::from(run.finished);
                complete += usize::from(world.missing(h).is_empty());
                println!(
                    "  finished: {}; still missing: {}",
                    run.finished,
                    world.missing(h).join("; ")
                );
                println!(
                    "  agent: {}\n",
                    run.reply.lines().next().unwrap_or_default()
                );
            }
            Err(e) => println!("  model error: {e}\n"),
        }
    }
    println!("Waiting for a person to approve:");
    for a in &world.approvals {
        println!("  - {a}");
    }
    println!(
        "\nChecklists complete: {complete} of {n}; closed by the agent with finish: {finished} of {n}; {calls} tool calls, {refused} refused by the rules.",
        n = hires.len()
    );
}
