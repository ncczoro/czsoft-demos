use czai::cli::{self, Args};
use czai::ml::Rng;
use czai::text::commas;
use model_drift::{Column, Monitor, ks};

const COUNTRIES: [&str; 6] = ["DE", "DE", "DE", "FR", "FR", "IT"];

/// Twelve columns of invented loan requests. `change` is applied to column `which`.
fn week(rng: &mut Rng, n: usize, which: usize, change: Change, strength: f64) -> Vec<Column> {
    (0..12)
        .map(|c| {
            let hit = c == which;
            if c >= 9 {
                return Column::Words(
                    (0..n)
                        .map(|_| match change {
                            Change::NewValue if hit && rng.chance(0.08 * strength) => "ES".into(),
                            _ => rng.pick(&COUNTRIES).to_string(),
                        })
                        .collect(),
                );
            }
            Column::Numbers(
                (0..n)
                    .map(|_| {
                        // Incomes and amounts have a long tail, ages do not.
                        let z = rng.normal(0.0, 1.0);
                        let z = if hit && matches!(change, Change::Slow) {
                            z + 0.5 * strength
                        } else {
                            z
                        };
                        let x = if c % 2 == 0 {
                            (z * 0.6 + 3.0).exp()
                        } else {
                            40.0 + 12.0 * z
                        };
                        match change {
                            Change::Unit if hit && rng.chance(0.3) => Some(x * 1_000.0),
                            Change::Missing if hit && rng.chance(0.1 * strength) => None,
                            _ => Some(x),
                        }
                    })
                    .collect(),
            )
        })
        .collect()
}

#[derive(Clone, Copy)]
enum Change {
    None,
    /// Half a standard deviation within ten weeks.
    Slow,
    /// Some rows in thousandths.
    Unit,
    Missing,
    NewValue,
}

fn learn(rng: &mut Rng, quiet: f64) -> (Monitor, Vec<Column>) {
    let base = week(rng, 20_000, 99, Change::None, 0.0);
    let names: Vec<String> = (1..=12).map(|i| format!("column {i}")).collect();
    let named: Vec<(&str, Column)> = names
        .iter()
        .map(String::as_str)
        .zip(base.iter().cloned())
        .collect();
    (Monitor::learn(&named, quiet), base)
}

/// Rings by the usual rules: index over 0.2, or a test at five percent for number columns.
fn usual(m: &Monitor, base: &[Column], w: &[Column]) -> (bool, bool) {
    let index = m.shapes.iter().zip(w).any(|(s, c)| s.index(c) > 0.2);
    let test = base.iter().zip(w).any(|(b, c)| match (b, c) {
        (Column::Numbers(b), Column::Numbers(c)) => {
            // 2,000 rows of the old data are plenty and keep it quick.
            let old: Vec<f64> = b.iter().take(2_000).flatten().copied().collect();
            let new: Vec<f64> = c.iter().flatten().copied().collect();
            ks(&old, &new).1 < 0.05
        }
        _ => false,
    });
    (index, test)
}

fn eval() {
    let mut rows = Vec::new();
    for n in [100usize, 1_000, 10_000] {
        let mut rng = Rng::new(n as u64);
        let (mut m, base) = learn(&mut rng, 104.0);
        let weeks = 300;
        let mut quiet = [0; 3];
        for _ in 0..weeks {
            let w = week(&mut rng, n, 99, Change::None, 0.0);
            let (index, test) = usual(&m, &base, &w);
            for (q, x) in quiet.iter_mut().zip([!m.check(&w).is_empty(), index, test]) {
                *q += usize::from(x);
            }
        }
        rows.push(
            vec![
                commas(n as i64),
                "nothing changes: false alarms a year".into(),
            ]
            .into_iter()
            .chain(quiet.map(|q| format!("{:.1}", q as f64 * 52.0 / weeks as f64)))
            .collect::<Vec<_>>(),
        );
        for (name, change) in [
            ("slow shift", Change::Slow),
            ("thousandths in a third of rows", Change::Unit),
            ("gaps", Change::Missing),
            ("new country", Change::NewValue),
        ] {
            let trials = 40;
            let mut found = [Vec::new(), Vec::new(), Vec::new()];
            for t in 0..trials {
                let which = if matches!(change, Change::NewValue) {
                    9 + t % 3
                } else {
                    t % 9
                };
                let mut done = [false; 3];
                for i in 1..=10 {
                    let w = week(&mut rng, n, which, change, f64::from(i) / 10.0);
                    let (index, test) = usual(&m, &base, &w);
                    // Only an alarm about the right column counts.
                    let name = format!("column {}", which + 1);
                    let ours = m.check(&w).iter().any(|a| a.column == name);
                    for (k, x) in [ours, index, test].into_iter().enumerate() {
                        if x && !done[k] {
                            done[k] = true;
                            found[k].push(f64::from(i));
                        }
                    }
                }
            }
            let cell = |f: &Vec<f64>| {
                if f.is_empty() {
                    return "never".to_string();
                }
                format!(
                    "{} of {trials}, week {:.1}",
                    f.len(),
                    f.iter().sum::<f64>() / f.len() as f64
                )
            };
            rows.push(vec![
                commas(n as i64),
                name.into(),
                cell(&found[0]),
                cell(&found[1]),
                cell(&found[2]),
            ]);
        }
    }
    println!(
        "{}",
        cli::table(
            &[
                "Rows a week",
                "What happens",
                "This monitor",
                "Index over 0.2",
                "Test at 5%"
            ],
            &rows
        )
    );
}

fn main() {
    let args = Args::parse();
    if args.flag("--eval") {
        return eval();
    }
    if args.flag("--json") {
        // Pairs of samples with our distance and probability, for an outside program.
        let mut rng = Rng::new(5);
        for _ in 0..300 {
            let (n, m, d) = (rng.range(20, 400), rng.range(20, 400), rng.f64() * 0.5);
            let a: Vec<f64> = (0..n).map(|_| rng.normal(0.0, 1.0)).collect();
            let b: Vec<f64> = (0..m).map(|_| rng.normal(d, 1.0)).collect();
            let (d, p) = ks(&a, &b);
            println!("{}", serde_json::json!({"a": a, "b": b, "d": d, "p": p}));
        }
        return;
    }
    let mut rng = Rng::new(11);
    let (mut m, _) = learn(&mut rng, 104.0);
    println!(
        "A model for loan requests, 800 requests a week, at most one false alarm in two years\n"
    );
    for w in 1..=12 {
        let (which, change, strength) = match w {
            4 => (2, Change::Unit, 1.0),
            7..=8 => (10, Change::NewValue, 1.0),
            9.. => (5, Change::Slow, f64::from(w - 8) / 4.0),
            _ => (99, Change::None, 0.0),
        };
        let alarms = m.check(&week(&mut rng, 800, which, change, strength));
        if alarms.is_empty() {
            println!("Week {w:>2}: quiet");
        }
        for a in alarms {
            println!(
                "Week {w:>2}: {} changed: {} (index {:.3}, by chance up to {:.3})",
                a.column, a.why, a.index, a.limit
            );
        }
    }
}
