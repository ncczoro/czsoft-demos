use czai::cli::{self, Args};
use mcp_business_server::{Client, Era, META_VERSION, Server, ask, grade, questions};
use serde_json::json;
use std::io::{self, BufRead, Write};

fn main() {
    let args = Args::parse();
    if args.positional().first().map(String::as_str) == Some("serve") {
        serve();
        return;
    }
    protocol_check();
    if args.flag("--protocol-only") {
        return;
    }
    let llm = cli::model_or_exit();
    let mut server = Server::new();
    let mut client = Client::connect(&mut server).unwrap_or_else(|e| {
        eprintln!("Could not connect: {e}");
        std::process::exit(1);
    });
    let tools = client.tools().unwrap_or_else(|e| {
        eprintln!("Could not list tools: {e}");
        std::process::exit(1);
    });
    let (mut right, mut ungrounded, mut calls, mut errors) = (0, 0, 0, 0);
    let (mut sent_back, mut withheld) = (0, 0);
    let qs = questions();
    for (i, q) in qs.iter().enumerate() {
        println!("Q{}: {}", i + 1, q.text);
        match ask(llm.as_ref(), &mut client, &tools, q.text) {
            Ok(answer) => {
                for s in &answer.steps {
                    println!(
                        "  {}{}({}) → {}",
                        if s.outcome.is_error { "✗ " } else { "" },
                        s.tool,
                        s.input,
                        s.outcome.content.chars().take(100).collect::<String>()
                    );
                    errors += usize::from(s.outcome.is_error);
                }
                calls += answer.steps.len();
                if let Some(first) = &answer.sent_back {
                    sent_back += 1;
                    println!("  sent back (numbers no tool returned): {first}");
                }
                withheld += usize::from(answer.withheld);
                let g = grade(q, &answer.reply, &answer.steps);
                right += usize::from(g.right);
                ungrounded += g.ungrounded.len();
                println!("  A: {}", answer.reply);
                println!(
                    "  {}{}{}\n",
                    if g.right {
                        "✓ right"
                    } else {
                        "✗ not right"
                    },
                    if g.missing.is_empty() {
                        String::new()
                    } else {
                        format!("; missing {}", g.missing.join(", "))
                    },
                    if g.ungrounded.is_empty() {
                        String::new()
                    } else {
                        format!("; numbers not in any tool result: {:?}", g.ungrounded)
                    }
                );
            }
            Err(e) => println!("  model error: {e}\n"),
        }
    }
    println!(
        "Answered right: {right} of {}; sent back for unchecked numbers: {sent_back}, withheld: {withheld}; numbers not found in tool results in shown answers: {ungrounded}; {calls} tool calls, {errors} returned errors.",
        qs.len()
    );
}

/// Run as an MCP server on stdin and stdout.
fn serve() {
    let mut server = Server::new();
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = server.handle_line(&line)
            && writeln!(out, "{reply}").and_then(|()| out.flush()).is_err()
        {
            break;
        }
    }
}

fn short(line: &str) -> String {
    if line.chars().count() > 150 {
        format!("{}…", line.chars().take(150).collect::<String>())
    } else {
        line.to_string()
    }
}

/// Show both ways a client can open a session, and a request with a version the server lacks.
fn protocol_check() {
    println!("== A 2026-07-28 client and this server ==");
    let mut server = Server::new();
    match Client::connect(&mut server) {
        Ok(mut client) => {
            let _ = client.tools();
            let era = client.era;
            for line in &client.wire {
                println!("  {}", short(line));
            }
            println!("  era: {era:?}\n");
        }
        Err(e) => println!("  failed: {e}\n"),
    }
    println!("== The same client and an older server (2025-11-25 only) ==");
    let mut old = Server::legacy_only();
    match Client::connect(&mut old) {
        Ok(client) => {
            for line in &client.wire {
                println!("  {}", short(line));
            }
            assert_eq!(client.era, Era::Legacy);
            println!("  era: {:?}\n", client.era);
        }
        Err(e) => println!("  failed: {e}\n"),
    }
    println!("== A request with a version this server does not support ==");
    let mut server = Server::new();
    let request = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {"_meta": {META_VERSION: "2099-01-01"}}});
    println!("  → {request}");
    if let Some(reply) = server.handle_line(&request.to_string()) {
        println!("  ← {reply}\n");
    }
}
