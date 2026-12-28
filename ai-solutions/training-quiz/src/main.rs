use czai::cli::{self, Args};
use czai::ml::Rng;
use training_quiz::{DOCUMENT, examine, write};

fn main() {
    let args = Args::parse();
    let llm = cli::model_or_exit();
    let own = args.positional();
    // Your own text: paragraphs separated by an empty line.
    let sections: Vec<(String, String)> = match own.first() {
        Some(f) => std::fs::read_to_string(f)
            .unwrap_or_else(|e| {
                eprintln!("{f}: {e}");
                std::process::exit(1);
            })
            .split("\n\n")
            .filter(|p| p.split_whitespace().count() > 15)
            .enumerate()
            .map(|(i, p)| (format!("Part {}", i + 1), p.trim().to_string()))
            .collect(),
        None => DOCUMENT
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect(),
    };
    let (each, take) = if args.flag("--eval") {
        (2, sections.len())
    } else {
        (1, sections.len().min(4))
    };
    let mut rng = Rng::new(1);
    let (mut kept, mut dropped) = (0, 0);
    let start = std::time::Instant::now();
    for (i, (title, text)) in sections.iter().take(take).enumerate() {
        let mut asked = Vec::new();
        for _ in 0..each {
            let Some(q) = write(llm.as_ref(), i, text, &asked).unwrap_or_else(|e| cli::fail(e))
            else {
                continue;
            };
            asked.push(q.text.clone());
            let fault = examine(llm.as_ref(), &q, text, &mut rng).unwrap_or_else(|e| cli::fail(e));
            println!("{title}: {}", q.text);
            println!("  * {}\n  - {}", q.right, q.wrong.join("\n  - "));
            println!("  Proof: \"{}\"", q.proof);
            match fault {
                Some(f) => {
                    dropped += 1;
                    println!("  DROPPED: {f}\n");
                }
                None => {
                    kept += 1;
                    println!("  kept\n");
                }
            }
        }
    }
    println!(
        "{kept} questions kept, {dropped} dropped, {:.0} s",
        start.elapsed().as_secs_f64()
    );
}
