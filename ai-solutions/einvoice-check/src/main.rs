use czai::cli::{self, Args};
use czai::ml::Rng;
use einvoice_check::xml::{self, Node};
use einvoice_check::{
    FAULTS, Finding, Severity, broken, check, from_node, read, reports, sample, write,
};

fn show(findings: &[Finding]) {
    if findings.is_empty() {
        println!("  No problems found.");
    }
    for f in findings {
        let mark = if f.severity == Severity::Error {
            "✗"
        } else {
            "!"
        };
        println!("  {mark} {}: {}\n    → {}", f.rule, f.message, f.fix);
    }
}

fn load(path: &std::path::Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("{}: {e}", path.display());
        std::process::exit(1);
    })
}

/// The .xml files of a folder, in name order.
fn files(folder: &str) -> Vec<std::path::PathBuf> {
    let entries = std::fs::read_dir(folder).unwrap_or_else(|e| {
        eprintln!("{folder}: {e}");
        std::process::exit(1);
    });
    let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    paths.retain(|p| p.extension().is_some_and(|x| x == "xml"));
    paths.sort();
    paths
}

/// Compares this checker with the official unit tests: small invoices, each with the rules that
/// must pass or fail on it.
fn official(folder: &str) {
    let (mut agree, mut total, mut skipped) = (0, 0, 0);
    let mut rules = std::collections::BTreeSet::new();
    for path in files(folder) {
        let Ok(tests) = xml::parse(&load(&path)) else {
            println!("{}: cannot be read", path.display());
            continue;
        };
        for test in tests.all("test") {
            let is_document = |n: &&Node| matches!(n.name.as_str(), "Invoice" | "CreditNote");
            let (Some(verdicts), Some(document)) =
                (test.child("assert"), test.children.iter().find(is_document))
            else {
                continue;
            };
            let found = from_node(document).map(|inv| check(&inv));
            for verdict in &verdicts.children {
                let should_fail = verdict.name == "error";
                if !should_fail && verdict.name != "success" {
                    continue;
                }
                let rule = verdict.text.trim();
                if !reports(rule) {
                    skipped += 1;
                    continue;
                }
                rules.insert(rule.to_string());
                total += 1;
                let failed = match &found {
                    Ok(f) => f
                        .iter()
                        .any(|f| f.rule == rule && f.severity == Severity::Error),
                    Err(_) => true,
                };
                if failed == should_fail {
                    agree += 1;
                } else {
                    let name = path.file_name().unwrap_or_default().to_string_lossy();
                    let expected = if should_fail { "fail" } else { "pass" };
                    println!("{name}: {rule} should {expected}; {found:?}");
                }
            }
        }
    }
    println!(
        "Agrees with {agree} of {total} official verdicts on {} rules ({skipped} verdicts on other rules skipped)",
        rules.len()
    );
}

fn eval() {
    let mut rng = Rng::new(2026);
    let good = 1000;
    let false_alarms = (0..good)
        .filter(|_| !check(&read(&write(&sample(&mut rng))).expect("valid XML")).is_empty())
        .count();
    println!("Correct invoices flagged: {false_alarms} of {good}\n");
    let trials = 100;
    let mut caught = 0;
    let rows: Vec<Vec<String>> = FAULTS
        .iter()
        .map(|fault| {
            let (what, rule, _) = fault;
            let found = (0..trials)
                .filter(|_| {
                    let inv = read(&write(&broken(&mut rng, fault))).expect("valid XML");
                    check(&inv).iter().any(|f| f.rule == *rule)
                })
                .count();
            caught += found;
            vec![
                what.to_string(),
                rule.to_string(),
                format!("{found} of {trials}"),
            ]
        })
        .collect();
    println!("{}", cli::table(&["Mistake", "Rule", "Found"], &rows));
    println!(
        "\n{caught} of {} broken invoices caught by the right rule",
        trials * FAULTS.len()
    );
}

fn main() {
    let args = Args::parse();
    if let Some(folder) = args.value("--official") {
        return official(&folder);
    }
    if args.flag("--eval") {
        return eval();
    }
    if let Some(path) = args.positional().first() {
        println!("{path}");
        match read(&load(path.as_ref())) {
            Ok(inv) => show(&check(&inv)),
            Err(e) => println!("  ✗ cannot be read: {e}"),
        }
        return;
    }
    let mut rng = Rng::new(7);
    let good = sample(&mut rng);
    println!(
        "{} from {} ({} {})",
        good.number,
        good.seller.name,
        good.currency,
        czai::text::cents(good.with_vat)
    );
    show(&check(&good));
    for pick in [2, 4, 7] {
        let (what, _, break_it) = FAULTS[pick];
        let mut inv = good.clone();
        break_it(&mut inv);
        println!("\nThe same invoice. Mistake: {what}");
        show(&check(&read(&write(&inv)).expect("valid XML")));
    }
}
