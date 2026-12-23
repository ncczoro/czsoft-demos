use czai::cli::{self, Args};
use feedback_themes::{TRUE_THEMES, find_themes, generate, purity};

fn main() {
    let args = Args::parse();
    let n: usize = args
        .value("--answers")
        .and_then(|v| v.parse().ok())
        .unwrap_or(600);
    let data = generate(n, 2026);
    let answers: Vec<String> = data.iter().map(|(a, _)| a.clone()).collect();
    let truth: Vec<usize> = data.iter().map(|(_, t)| *t).collect();
    let started = std::time::Instant::now();
    let groups: usize = args
        .value("--groups")
        .and_then(|v| v.parse().ok())
        .unwrap_or(12);
    let result = find_themes(&answers, groups, 1);
    println!(
        "{n} generated answers: k-means made {} groups, similar ones merged into {} themes, in {:.1} s.\n",
        result.started_with,
        result.themes.len(),
        started.elapsed().as_secs_f64()
    );
    let rows: Vec<Vec<String>> = result
        .themes
        .iter()
        .map(|t| {
            vec![
                t.name.clone(),
                t.size.to_string(),
                cli::percent(t.size as f64 / n as f64),
                t.example.clone(),
            ]
        })
        .collect();
    println!(
        "{}",
        cli::table(
            &[
                "Theme (heaviest terms)",
                "Answers",
                "Share",
                "Most typical answer"
            ],
            &rows
        )
    );
    println!(
        "\nPurity against the {} themes the answers were generated from: {}",
        TRUE_THEMES.len(),
        cli::percent(purity(&result, &truth))
    );
}
