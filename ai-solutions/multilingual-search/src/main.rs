use czai::cli::{self, Args};
use czai::embed::{Embedder, OllamaEmbed};
use multilingual_search::{ARTICLES, Index, NEAR, QUESTIONS, library};
use std::collections::BTreeMap;

/// XQuAD: the same 240 paragraphs and questions, translated by people into eleven languages.
/// English paragraphs, questions in the other languages: is the right paragraph found?
fn check(e: &dyn Embedder, dir: &str, each: usize) {
    let load = |language: &str| -> Vec<(String, Vec<String>)> {
        let path = format!("{dir}/xquad.{language}.json");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
            eprintln!("{path}: {e}");
            std::process::exit(1);
        });
        let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
        v["data"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|a| a["paragraphs"].as_array().into_iter().flatten())
            .map(|p| {
                let questions = p["qas"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|q| q["question"].as_str())
                    .map(Into::into)
                    .collect();
                (
                    p["context"].as_str().unwrap_or_default().to_string(),
                    questions,
                )
            })
            .collect()
    };
    let english = load("en");
    let start = std::time::Instant::now();
    // The paragraphs have no titles.
    let articles: Vec<(String, String)> = english
        .iter()
        .map(|(c, _)| (String::new(), c.clone()))
        .collect();
    let index = Index::build(e, &articles).unwrap_or_else(|e| cli::fail(e));
    println!(
        "{} paragraphs, {} passages, indexed in {:.0} s",
        articles.len(),
        index.passages.len(),
        start.elapsed().as_secs_f64()
    );
    let mut rows = Vec::new();
    let mut total = [0usize; 5];
    for (code, name) in [
        ("en", "English"),
        ("es", "Spanish"),
        ("de", "German"),
        ("ru", "Russian"),
        ("tr", "Turkish"),
        ("ar", "Arabic"),
        ("hi", "Hindi"),
        ("vi", "Vietnamese"),
        ("th", "Thai"),
        ("zh", "Chinese"),
    ] {
        let mut asked: Vec<(usize, String)> = load(code)
            .into_iter()
            .enumerate()
            .flat_map(|(i, (_, q))| q.into_iter().map(move |q| (i, q)))
            .collect();
        let step = (asked.len() / each).max(1);
        asked = asked.into_iter().step_by(step).take(each).collect();
        let mut n = [0usize; 5];
        for part in asked.chunks(32) {
            let points = e
                .embed(&part.iter().map(|(_, q)| q.as_str()).collect::<Vec<_>>())
                .unwrap_or_else(|e| cli::fail(e));
            for ((right, q), p) in part.iter().zip(&points) {
                let near = index.nearest(p, 3);
                let words = index.by_words(q, 3);
                n[0] += 1;
                n[1] += usize::from(near[0].article == *right);
                n[2] += usize::from(near.iter().any(|h| h.article == *right));
                n[3] += usize::from(words.first().is_some_and(|h| h.article == *right));
                n[4] += usize::from(words.iter().any(|h| h.article == *right));
            }
        }
        if code != "en" {
            total.iter_mut().zip(n).for_each(|(t, x)| *t += x);
        }
        rows.push(row(name, n));
    }
    rows.push(row("all but English", total));
    println!(
        "{}",
        cli::table(
            &[
                "Questions in",
                "Asked",
                "Right one first",
                "Among three",
                "By words: first",
                "Among three"
            ],
            &rows
        )
    );
    println!("{:.0} s", start.elapsed().as_secs_f64());
}

fn row(name: &str, n: [usize; 5]) -> Vec<String> {
    let pc = |x: usize| format!("{:.1}%", 100.0 * x as f64 / n[0].max(1) as f64);
    vec![
        name.into(),
        n[0].to_string(),
        pc(n[1]),
        pc(n[2]),
        pc(n[3]),
        pc(n[4]),
    ]
}

fn main() {
    let args = Args::parse();
    let e = OllamaEmbed::from_env();
    println!("Model: {}", e.label());
    if let Some(dir) = args.value("--check") {
        let each = args
            .value("--each")
            .and_then(|n| n.parse().ok())
            .unwrap_or(120);
        return check(&e, &dir, each);
    }
    let index = Index::build(&e, &library()).unwrap_or_else(|e| cli::fail(e));
    let own = args.positional().join(" ");
    if !own.is_empty() {
        match index.answer(&e, &own).unwrap_or_else(|e| cli::fail(e)) {
            Some(h) => println!(
                "{} ({:.2})\n  {}",
                ARTICLES[h.article].title, h.score, h.passage
            ),
            None => println!("No article is near enough. A person should answer."),
        }
        return;
    }
    let all = args.flag("--eval");
    let list = if all { &QUESTIONS[..] } else { &QUESTIONS[..8] };
    let mut by: BTreeMap<&str, [usize; 4]> = BTreeMap::new();
    for q in list {
        let point = e
            .embed(&[q.text])
            .unwrap_or_else(|e| cli::fail(e))
            .remove(0);
        let near = index.nearest(&point, 1).remove(0);
        let shown = (near.score >= NEAR).then_some(near.article);
        let words = index.by_words(q.text, 1).first().map(|h| h.article);
        let title = |a: Option<usize>| a.map_or("(no article)", |i| ARTICLES[i].title);
        println!(
            "{:<10} {}\n           {} ({:.2}){}",
            q.language,
            q.text,
            title(shown),
            near.score,
            if shown == q.article {
                String::new()
            } else {
                format!("  WRONG: {}", title(q.article))
            }
        );
        let n = by.entry(q.language).or_default();
        let kind = if q.article.is_some() { 0 } else { 2 };
        n[kind] += usize::from(shown == q.article);
        n[kind + 1] += usize::from(words == q.article);
    }
    if all {
        let sum = by.values().fold([0; 4], |mut s, n| {
            s.iter_mut().zip(n).for_each(|(a, b)| *a += b);
            s
        });
        let (with, without) = (
            list.iter().filter(|q| q.article.is_some()).count(),
            list.iter().filter(|q| q.article.is_none()).count(),
        );
        println!(
            "\nRight article: {} of {with} by meaning, {} by words",
            sum[0], sum[1]
        );
        println!(
            "Nothing to show, and nothing shown: {} of {without} by meaning, {} by words",
            sum[2], sum[3]
        );
    }
}
