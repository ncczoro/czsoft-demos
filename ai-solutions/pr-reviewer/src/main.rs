use czai::cli::{self, Args};
use czai::llm::Llm;
use pr_reviewer::{Finding, SAMPLES, Sample, UNSEEN, in_one_go, review};
use std::io::Read;

fn show(f: &Finding) {
    println!(
        "  {}:{} {}{}",
        f.file,
        f.line,
        f.text,
        if f.sure { " (rule)" } else { "" }
    );
}

#[derive(Default)]
struct Score {
    found: usize,
    noise: usize,
    quiet: usize,
}

impl Score {
    fn add(&mut self, s: &Sample, lines: &[usize]) {
        // One line off still points at the place.
        let hit = lines
            .iter()
            .any(|l| s.lines.iter().any(|w| w.abs_diff(*l) <= 1));
        self.found += usize::from(hit);
        self.noise += lines
            .iter()
            .filter(|l| !s.lines.iter().any(|w| w.abs_diff(**l) <= 1))
            .count();
        self.quiet += usize::from(s.lines.is_empty() && lines.is_empty());
    }
}

fn eval(llm: &dyn Llm, title: &str, samples: &[Sample]) {
    let (mut ours, mut plain) = (Score::default(), Score::default());
    for s in samples {
        println!("{}", s.name);
        let r = review(llm, s.diff).unwrap_or_else(|e| cli::fail(e));
        r.findings.iter().for_each(show);
        if r.withdrawn > 0 {
            println!("  ({} remark withdrawn)", r.withdrawn);
        }
        ours.add(s, &r.findings.iter().map(|f| f.line).collect::<Vec<_>>());
        let one = in_one_go(llm, s.diff).unwrap_or_else(|e| cli::fail(e));
        plain.add(s, &one.iter().map(|f| f.line).collect::<Vec<_>>());
    }
    let bad = samples.iter().filter(|s| !s.lines.is_empty()).count();
    let row = |name: &str, s: &Score| {
        vec![
            name.into(),
            format!("{} of {bad}", s.found),
            s.noise.to_string(),
            format!("{} of {}", s.quiet, samples.len() - bad),
        ]
    };
    println!(
        "\n{title}\n{}\n",
        cli::table(
            &[
                "",
                "Mistakes found",
                "Remarks beside the point",
                "Good changes left alone"
            ],
            &[
                row("this reviewer", &ours),
                row("one question for all", &plain)
            ]
        )
    );
}

fn main() {
    let args = Args::parse();
    let llm = cli::model_or_exit();
    if args.flag("--eval") {
        eval(llm.as_ref(), "Used while writing the questions", &SAMPLES);
        eval(llm.as_ref(), "Written afterwards", &UNSEEN);
        return;
    }
    let files = args.positional();
    let diffs: Vec<(String, String)> = if files.is_empty() {
        SAMPLES[..4]
            .iter()
            .map(|s| (s.name.to_string(), s.diff.to_string()))
            .collect()
    } else {
        files
            .iter()
            .map(|f| {
                let mut text = String::new();
                let read = if f == "-" {
                    std::io::stdin().read_to_string(&mut text).map(|_| text)
                } else {
                    std::fs::read_to_string(f)
                };
                (
                    f.clone(),
                    read.unwrap_or_else(|e| {
                        eprintln!("{f}: {e}");
                        std::process::exit(1);
                    }),
                )
            })
            .collect()
    };
    for (name, diff) in diffs {
        println!("{name}");
        let r = review(llm.as_ref(), &diff).unwrap_or_else(|e| cli::fail(e));
        if r.findings.is_empty() {
            println!("  nothing to say");
        }
        r.findings.iter().for_each(show);
    }
}
