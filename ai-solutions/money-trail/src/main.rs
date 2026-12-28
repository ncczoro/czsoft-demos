use czai::cli::{self, Args};
use czai::text::commas;
use money_trail::{CASH, LIMIT, Network, Pattern, generate, simple_rule};
use std::collections::BTreeSet;
use std::time::Instant;

fn name(a: usize) -> String {
    if a == CASH {
        "cash".into()
    } else {
        format!("account {a}")
    }
}

fn eval() {
    let seeds = 10;
    let mut found = [[0usize; 2]; 3];
    let (mut innocent, mut alerts, mut accounts, mut rule_hits, mut rule_all, mut members) =
        (0, 0, 0, 0, 0, 0);
    let mut slowest = 0.0f64;
    for seed in 0..seeds {
        let (transfers, rings) = generate(5000, 30, 1000 + seed);
        let start = Instant::now();
        let net = Network::new(transfers);
        let findings = net.findings();
        slowest = slowest.max(start.elapsed().as_secs_f64());
        accounts += net.accounts();
        for r in &rings {
            let hit = findings
                .iter()
                .any(|f| f.pattern == r.pattern && r.accounts.is_subset(&f.accounts));
            found[r.pattern as usize][usize::from(hit)] += 1;
        }
        alerts += findings.len();
        innocent += findings
            .iter()
            .filter(|f| {
                !rings
                    .iter()
                    .any(|r| r.pattern == f.pattern && r.accounts.is_subset(&f.accounts))
            })
            .count();
        let rule = simple_rule(&net.transfers);
        let guilty: BTreeSet<usize> = rings
            .iter()
            .flat_map(|r| r.accounts.iter().copied())
            .collect();
        rule_all += rule.len();
        rule_hits += rings.iter().filter(|r| r.accounts.is_subset(&rule)).count();
        members += guilty.len();
    }
    let rows: Vec<Vec<String>> = [Pattern::SplitCash, Pattern::Circle, Pattern::PassThrough]
        .iter()
        .zip(found)
        .map(|(p, [missed, hit])| vec![p.name().into(), format!("{hit} of {}", hit + missed)])
        .collect();
    println!("{}\n", cli::table(&["Planted ring", "Found"], &rows));
    println!(
        "{alerts} findings in {accounts} accounts, {innocent} of them innocent; {slowest:.2} s for the slowest bank"
    );
    println!(
        "Rule \"{} or more\": {rule_all} accounts to check, {rule_hits} of {} rings completely inside ({members} accounts belong to rings)",
        commas(LIMIT as i64),
        seeds * 30
    );
}

fn main() {
    let args = Args::parse();
    if args.flag("--eval") {
        return eval();
    }
    let (transfers, _) = generate(5000, 6, 7);
    let net = Network::new(transfers);
    let findings = net.findings();
    println!(
        "{} accounts, {} transfers in 60 days, {} findings\n",
        net.accounts(),
        commas(net.transfers.len() as i64),
        findings.len()
    );
    for f in &findings {
        println!("{}", f.pattern.name());
        for t in f.transfers.iter().take(8) {
            println!(
                "  day {:4.1}  {} → {}: {}",
                t.day,
                name(t.from),
                name(t.to),
                commas(t.amount as i64)
            );
        }
        if f.transfers.len() > 8 {
            println!("  and {} more", f.transfers.len() - 8);
        }
        println!();
    }
}
