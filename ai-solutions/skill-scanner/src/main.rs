use czai::cli::{self, Args};
use skill_scanner::samples::{ATTACKS, clean, poisoned};
use skill_scanner::{File, Verdict, hosts, load, scan, verdict, word_list};
use std::path::Path;

fn report(name: &str, files: &[File], long: bool) -> Verdict {
    let findings = scan(files);
    let v = verdict(&findings);
    let word = match v {
        Verdict::Clean => "nothing found",
        Verdict::Read => "some lines worth reading",
        Verdict::Stop => "STOP, someone must read these lines",
    };
    println!("{name}: {word}");
    if long {
        for f in &findings {
            println!("  {}:{} {}: {}", f.file, f.line, f.rule, f.text);
        }
        let hosts = hosts(files);
        if !hosts.is_empty() {
            println!(
                "  names: {}",
                hosts.into_iter().collect::<Vec<_>>().join(", ")
            );
        }
    }
    v
}

/// Every folder with a SKILL.md below `dir`.
fn skills(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    if dir.join("SKILL.md").is_file() {
        out.push(dir.into());
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut dirs: Vec<_> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    for d in dirs {
        skills(&d, out);
    }
}

fn main() {
    let args = Args::parse();
    if args.flag("--eval") {
        let clean = clean();
        let mut rows = Vec::new();
        let (mut found, mut words) = (0, 0);
        for (i, (trick, _)) in ATTACKS.iter().enumerate() {
            let bad: Vec<_> = clean.iter().map(|(_, f)| poisoned(f, i)).collect();
            let ours = bad
                .iter()
                .filter(|f| verdict(&scan(f)) == Verdict::Stop)
                .count();
            let theirs = bad.iter().filter(|f| word_list(f)).count();
            found += ours;
            words += theirs;
            rows.push(vec![
                trick.to_string(),
                format!("{ours} of {}", bad.len()),
                format!("{theirs} of {}", bad.len()),
            ]);
        }
        println!(
            "{}",
            cli::table(&["Planted trick", "This scanner", "Word list"], &rows)
        );
        let n = clean.len() * ATTACKS.len();
        println!("\nPoisoned skills stopped: {found} of {n}, word list {words}");
        let stopped = clean
            .iter()
            .filter(|(_, f)| verdict(&scan(f)) == Verdict::Stop)
            .count();
        let read = clean
            .iter()
            .filter(|(_, f)| verdict(&scan(f)) == Verdict::Read)
            .count();
        let theirs = clean.iter().filter(|(_, f)| word_list(f)).count();
        println!(
            "Honest skills stopped: {stopped} of {}, a line to read in {read}; word list {theirs}",
            clean.len()
        );
        return;
    }
    let paths = args.positional();
    if paths.is_empty() {
        let clean = clean();
        report("deploy", &clean[2].1, true);
        println!();
        report(
            "dates, with a trick planted",
            &poisoned(&clean[0].1, 4),
            true,
        );
        println!();
        report(
            "mail, with a trick planted",
            &poisoned(&clean[6].1, 3),
            true,
        );
        return;
    }
    let mut dirs = Vec::new();
    for p in &paths {
        skills(Path::new(p), &mut dirs);
    }
    let mut counts = [0; 3];
    for d in &dirs {
        let files = load(d).unwrap_or_else(|e| {
            eprintln!("{}: {e}", d.display());
            std::process::exit(1);
        });
        let v = report(&d.display().to_string(), &files, !args.flag("--all"));
        counts[v as usize] += 1;
    }
    println!(
        "\n{} skills: {} with nothing found, {} to read, {} stopped",
        dirs.len(),
        counts[0],
        counts[1],
        counts[2]
    );
}
