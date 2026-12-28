use accessibility_audit::audit;
use czai::cli::Args;

const SAMPLE: &str = r#"<html>
<head>
  <title>Example Bikes</title>
  <meta name="viewport" content="width=device-width, maximum-scale=1">
  <style>.hint { color: #9a9a9a; background: #ffffff } .buy { background: #ffb400; color: #ffffff }</style>
</head>
<body>
  <h1>Example Bikes</h1>
  <img src="/city-one.jpg">
  <h3>City One</h3>
  <p class="hint">Delivery in two weeks</p>
  <img src="/frame.jpg" alt="frame.jpg">
  <div class="buy" onclick="buy()">Buy</div>
  <a href="/city-one">Read more</a>
  <form>
    <input type="email" placeholder="Your e-mail">
    <button><svg viewBox="0 0 10 10"></svg></button>
  </form>
  <iframe src="https://example.org/map"></iframe>
</body>
</html>"#;

/// The rules of the W3C test cases that these checks cover, and the check for each.
const ACT: [(&str, &str); 13] = [
    ("23a2a8", "image-text"),
    ("7d6734", "image-text"),
    ("59796f", "button-name"),
    ("97a4e1", "button-name"),
    ("c487ae", "link-name"),
    ("e086e5", "field-name"),
    ("ffd0e9", "empty-heading"),
    ("afw4f7", "contrast"),
    ("b5c3f8", "page-language"),
    ("2779a5", "page-title"),
    ("b4f0c3", "no-zoom"),
    ("cae760", "frame-title"),
    ("674b10", "unknown-role"),
];

/// Compares the verdicts with the test cases of the W3C. Files are named rule_id_expected.html.
fn act(folder: &str, verbose: bool) {
    let mut files: Vec<_> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|f| f.path())
        .collect();
    files.sort();
    let mut rows = Vec::new();
    let (mut agree, mut all) = (0, 0);
    for (rule, check) in ACT {
        let (mut right, mut missed, mut wrong) = (0, 0, 0);
        for f in &files {
            let name = f.file_stem().and_then(|n| n.to_str()).unwrap_or_default();
            if !name.starts_with(rule) {
                continue;
            }
            let html = std::fs::read_to_string(f).unwrap_or_default();
            let found = audit(&html).findings.iter().any(|x| x.rule == check);
            match (found, name.ends_with("_failed")) {
                (true, true) | (false, false) => right += 1,
                (false, true) => missed += 1,
                (true, false) => wrong += 1,
            }
            if verbose && found != name.ends_with("_failed") {
                println!("{name}: {}", if found { "reported" } else { "missed" });
            }
        }
        let n = right + missed + wrong;
        agree += right;
        all += n;
        rows.push(vec![
            rule.to_string(),
            check.to_string(),
            format!("{right} of {n}"),
            missed.to_string(),
            wrong.to_string(),
        ]);
    }
    println!(
        "{}",
        czai::cli::table(
            &[
                "W3C rule",
                "Check",
                "Same verdict",
                "Missed",
                "Reported wrongly"
            ],
            &rows
        )
    );
    println!("\n{agree} of {all} test cases");
}

fn main() {
    let args = Args::parse();
    if let Some(folder) = args.value("--act") {
        return act(&folder, args.flag("--verbose"));
    }
    let files = args.positional();
    let pages: Vec<(String, String)> = if files.is_empty() {
        vec![("sample page".into(), SAMPLE.into())]
    } else {
        files
            .iter()
            .map(|f| {
                let text = std::fs::read_to_string(f).unwrap_or_else(|e| {
                    eprintln!("{f}: {e}");
                    std::process::exit(1);
                });
                (f.clone(), text)
            })
            .collect()
    };
    let mut total = 0;
    for (name, html) in &pages {
        let r = audit(html);
        total += r.findings.len();
        if r.findings.is_empty() && pages.len() > 1 {
            continue;
        }
        println!("{name}: {} barriers\n", r.findings.len());
        for f in &r.findings {
            println!(
                "  line {:3}  {}\n            {} (WCAG {}, {})",
                f.line, f.message, f.fix, f.criterion, f.rule
            );
        }
        if !r.to_judge.is_empty() {
            println!("\n  For a person to judge:");
            for j in r.to_judge.iter().take(10) {
                println!("  {j}");
            }
        }
        println!();
    }
    if pages.len() > 1 {
        println!("{} pages, {total} barriers", pages.len());
    }
    // Useful in a build: a page with barriers stops it.
    if args.flag("--strict") && total > 0 {
        std::process::exit(1);
    }
}
