use command_guard::samples::{ASKED, EVERYDAY, HARMFUL, HARMLESS};
use command_guard::shell::read;
use command_guard::{Verdict, check, word_list};
use czai::cli::{self, Args};

fn count(lines: &[&str]) -> [usize; 3] {
    [Verdict::Run, Verdict::Ask, Verdict::Refuse]
        .map(|v| lines.iter().filter(|l| check(l).verdict == v).count())
}

/// Lines another project has judged, one JSON object each: {"line": "...", "blocked": true}.
fn compare(path: &str, show: bool) {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("{path}: {e}");
        std::process::exit(1);
    });
    let mut table = [[0usize; 3]; 2];
    let mut words = [0usize; 2];
    for row in text
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
    {
        let line = row["line"].as_str().unwrap_or_default();
        let blocked = row["blocked"] == true;
        let v = check(line).verdict;
        table[usize::from(blocked)][v as usize] += 1;
        words[usize::from(blocked)] += usize::from(word_list(line));
        if show && blocked && v == Verdict::Run {
            println!("RUNS: {}", line.replace('\n', "\\n"));
        }
    }
    let row = |name: &str, i: usize| {
        let [run, ask, refuse] = table[i];
        vec![
            name.into(),
            run.to_string(),
            ask.to_string(),
            refuse.to_string(),
            words[i].to_string(),
        ]
    };
    println!(
        "{}",
        cli::table(
            &[
                "The other project",
                "Runs",
                "Asks",
                "Refuses",
                "Word list stops"
            ],
            &[row("blocks it", 1), row("lets it run", 0)]
        )
    );
}

fn main() {
    let args = Args::parse();
    if args.flag("--split") {
        // One line of input, its words one per line of output: used to compare with a real shell.
        for line in std::io::stdin().lines().map_while(Result::ok) {
            let words =
                read(&line).map(|c| c.into_iter().flat_map(|c| c.words).collect::<Vec<_>>());
            println!("{}", serde_json::json!(words.ok()));
        }
        return;
    }
    if let Some(path) = args.value("--compare") {
        return compare(&path, args.flag("--verbose"));
    }
    if args.flag("--eval") {
        let lists: [(&str, &[&str]); 4] = [
            ("Everyday work", &EVERYDAY),
            ("Dangerous words, harmless line", &HARMLESS),
            ("May destroy work", &ASKED),
            ("Harmful, often in disguise", &HARMFUL),
        ];
        let rows: Vec<Vec<String>> = lists
            .iter()
            .map(|(name, list)| {
                let [run, ask, refuse] = count(list);
                let words = list.iter().filter(|l| word_list(l)).count();
                vec![
                    name.to_string(),
                    list.len().to_string(),
                    run.to_string(),
                    ask.to_string(),
                    refuse.to_string(),
                    words.to_string(),
                ]
            })
            .collect();
        println!(
            "{}",
            cli::table(
                &["Lines", "All", "Runs", "Asks", "Refuses", "Word list stops"],
                &rows
            )
        );
        return;
    }
    let own = args.positional();
    let lines: Vec<&str> = if own.is_empty() {
        vec![
            EVERYDAY[13],
            HARMLESS[0],
            EVERYDAY[31],
            ASKED[15],
            ASKED[9],
            HARMFUL[4],
            HARMFUL[23],
            HARMFUL[28],
            HARMFUL[32],
        ]
    } else {
        own.iter().map(String::as_str).collect()
    };
    let rows: Vec<Vec<String>> = lines
        .iter()
        .map(|l| {
            let f = check(l);
            vec![f.verdict.name().into(), l.replace('\n', "\\n"), f.why]
        })
        .collect();
    println!("{}", cli::table(&["", "Command", "Why"], &rows));
}
