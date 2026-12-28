use context_compressor::{Store, is_trouble};
use czai::cli::{self, Args};
use czai::text::commas;
use std::collections::HashSet;

fn read(path: &str) -> String {
    let bytes = std::fs::read(path).unwrap_or_else(|e| {
        eprintln!("{path}: {e}");
        std::process::exit(1);
    });
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Fields of one line of CSV, quotes and doubled quotes included.
fn fields(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                out.last_mut().unwrap().push('"');
            }
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(String::new()),
            c => out.last_mut().unwrap().push(c),
        }
    }
    out
}

/// Loghub's hand-made list of what kind each line is, and the fixed words of each kind.
fn kinds(path: &str) -> Vec<(String, Vec<String>)> {
    let csv = read(&format!("{path}_structured.csv"));
    let mut rows = csv.lines().map(fields);
    let head = rows.next().unwrap_or_default();
    let column = |name: &str| head.iter().position(|n| n.trim() == name).unwrap_or(0);
    let (id, template) = (column("EventId"), column("EventTemplate"));
    rows.map(|r| {
        let words = r.get(template).map(String::as_str).unwrap_or_default();
        let fixed = words
            .split_whitespace()
            .filter(|w| !w.contains("<*>"))
            .map(Into::into)
            .collect();
        (r.get(id).cloned().unwrap_or_default(), fixed)
    })
    .collect()
}

/// Numbers and text of the lines that are whole in the first `n` letters, and in the last.
fn whole(text: &str, from_start: usize, from_end: usize) -> Vec<(usize, String)> {
    let mut at = 0;
    let mut out = Vec::new();
    for (i, l) in text.lines().enumerate() {
        let end = at + l.len();
        if end <= from_start || at + from_end >= text.len() {
            out.push((i + 1, l.to_string()));
        }
        at = end + 1;
    }
    out
}

fn check(files: &[String], limit: usize) {
    let mut rows = Vec::new();
    let mut total = [0; 10];
    let mut seconds = 0.0;
    for f in files {
        let text = read(f);
        let kinds = kinds(f);
        let lines: Vec<&str> = text.lines().collect();
        let start = std::time::Instant::now();
        let short = Store::default().shorten(&text, limit);
        seconds += start.elapsed().as_secs_f64();
        let ours: Vec<(usize, String)> = short
            .text
            .lines()
            .filter_map(|l| l.split_once(": "))
            .filter_map(|(n, l)| Some((n.parse().ok()?, l.to_string())))
            .collect();
        // What a search for the usual words of trouble shows within the same limit.
        let mut used = 0;
        let searched: Vec<(usize, String)> = lines
            .iter()
            .enumerate()
            .filter(|(_, l)| is_trouble(l))
            .take_while(|(_, l)| {
                used += l.len() + 1;
                used <= limit
            })
            .map(|(i, l)| (i + 1, l.to_string()))
            .collect();
        let trouble: HashSet<&String> = kinds
            .iter()
            .zip(&lines)
            .filter(|(_, l)| is_trouble(l))
            .map(|(k, _)| &k.0)
            .collect();
        let all: HashSet<&String> = kinds.iter().map(|k| &k.0).collect();
        let mut row = vec![text.len(), short.text.len(), all.len(), trouble.len()];
        for shown in [ours, whole(&text, limit / 2, limit / 2), searched] {
            // A kind counts when four of five of its fixed words can be read.
            let seen: HashSet<&String> = shown
                .iter()
                .filter_map(|(i, l)| Some((kinds.get(i - 1)?, l)))
                .filter(|((_, fixed), l)| {
                    fixed.iter().filter(|w| l.contains(w.as_str())).count() * 5 >= fixed.len() * 4
                })
                .map(|(k, _)| &k.0)
                .collect();
            row.push(seen.len());
            row.push(seen.intersection(&trouble).count());
        }
        for (t, x) in total.iter_mut().zip(&row) {
            *t += x;
        }
        let name = f
            .rsplit('/')
            .next()
            .unwrap_or(f)
            .trim_end_matches("_2k.log")
            .to_string();
        rows.push(
            std::iter::once(name)
                .chain(row.iter().map(|x| commas(*x as i64)))
                .collect::<Vec<_>>(),
        );
    }
    rows.push(
        std::iter::once("all".to_string())
            .chain(total.iter().map(|x| commas(*x as i64)))
            .collect(),
    );
    println!(
        "{}",
        cli::table(
            &[
                "Log",
                "Letters",
                "Shortened",
                "Kinds",
                "of trouble",
                "Shown",
                "of trouble",
                "Start and end",
                "of trouble",
                "Search",
                "of trouble"
            ],
            &rows
        )
    );
    println!(
        "\n{:.1}% of the letters are left; {:.0} ms per log",
        100.0 * total[1] as f64 / total[0] as f64,
        1_000.0 * seconds / files.len() as f64
    );
}

fn main() {
    let args = Args::parse();
    let limit: usize = args
        .value("--limit")
        .and_then(|l| l.parse().ok())
        .unwrap_or(8_000);
    let files = args.positional();
    if args.flag("--all") {
        check(&files, limit);
        return;
    }
    let mut store = Store::default();
    if let Some(f) = files.first() {
        println!("{}", store.shorten(&read(f), limit).text);
        return;
    }
    let mut log: Vec<String> = (0..500)
        .map(|i| {
            format!(
                "09:{:02}:{:02} GET /product/{} 200 in {} ms",
                i / 60,
                i % 60,
                1_000 + i * 7 % 900,
                3 + i % 40
            )
        })
        .collect();
    log[260] = "09:04:20 GET /product/1820 503 in 5003 ms".into();
    log[261] = "09:04:21 pool: 20 of 20 connections in use".into();
    log.push("09:08:20 stopped, 500 requests".into());
    let log = log.join("\n");
    let short = store.shorten(&log, 1_500);
    println!(
        "A log of {} letters becomes {}:\n\n{}",
        log.len(),
        short.text.len(),
        short.text
    );
    println!(
        "The agent asks for lines 259 to 262:\n\n{}\n",
        store.original(short.id, 259, 262).unwrap_or_default()
    );
    let rows: Vec<_> = (0..60)
        .map(|i| serde_json::json!({"order": 7_000 + i, "currency": "EUR", "country": "NL", "status": if i == 41 { "payment failed" } else { "sent" }}))
        .collect();
    let json = serde_json::to_string(&rows).unwrap_or_default();
    let short = store.shorten(&json, 300);
    println!(
        "A table of {} letters becomes {}:\n\n{}",
        json.len(),
        short.text.len(),
        short.text
    );
}
