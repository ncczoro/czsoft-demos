use czai::cli::{self, Args};
use czai::ml::Rng;
use czai::text::commas;
use energy_baseline::{Building, Day, Weather, year};

fn sum(d: &[Day]) -> f64 {
    d.iter().map(|d| d.kwh).sum()
}

fn k(x: f64) -> String {
    commas(x.round() as i64)
}

fn eval() {
    let mut rng = Rng::new(2026);
    let n = 500;
    let mut rows = Vec::new();
    for saving in [0.0, 0.1, 0.2] {
        let (mut ours, mut bills, mut inside, mut proven, mut wrong_way, mut fired, mut days) =
            (0.0, 0.0, 0, 0, 0, 0, 0);
        let mut real = 0.0;
        for _ in 0..n {
            let (heat, cool) = (10.0 + 20.0 * rng.f64(), 25.0 * rng.f64());
            let before = year(
                &mut rng,
                &Weather {
                    cold: 0.0,
                    saving: 0.0,
                },
                heat,
                cool,
            );
            let cold = rng.normal(0.0, 1.5);
            // The same weather and the same habits, with and without the measure.
            let seed = rng.range(1, 1 << 40) as u64;
            let after = year(&mut Rng::new(seed), &Weather { cold, saving }, heat, cool);
            let without = year(
                &mut Rng::new(seed),
                &Weather { cold, saving: 0.0 },
                heat,
                cool,
            );
            let truth = sum(&without) - sum(&after);
            let Some(b) = Building::learn(&before) else {
                continue;
            };
            let (saved, margin) = b.saved(&after);
            let share = 100.0 / sum(&without);
            real += truth * share;
            ours += (saved - truth).abs() * share;
            let bill = sum(&before) - sum(&after);
            bills += (bill - truth).abs() * share;
            inside += usize::from((saved - truth).abs() <= margin);
            proven += usize::from(saved > margin);
            wrong_way += usize::from(bill < 0.0);
            fired += b.waste(&after).len();
            days += after.len();
        }
        let pc = |x: usize| format!("{:.1}%", 100.0 * x as f64 / n as f64);
        rows.push(vec![
            format!("{:.0}% less heating", saving * 100.0),
            format!("{:.1}%", real / n as f64),
            format!("{:.1} points", ours / n as f64),
            format!("{:.1} points", bills / n as f64),
            pc(inside),
            pc(proven),
            pc(wrong_way),
            format!("{:.1}", fired as f64 / days as f64 * 365.0),
        ]);
    }
    println!(
        "{}",
        cli::table(
            &[
                "500 invented buildings each",
                "Really saved",
                "Error here",
                "Error comparing bills",
                "Truth within the margin",
                "Saving proven",
                "Bill went up",
                "Waste alarms a year"
            ],
            &rows
        )
    );
}

/// Buildings somebody else has worked out, with and without the measure in the same weather:
/// `building,day,outside,before,after,open`. Learns from every second week, judges the others.
fn check(path: &str) {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("{path}: {e}");
        std::process::exit(1);
    });
    let mut buildings: Vec<(String, Vec<[f64; 4]>)> = Vec::new();
    for l in text.lines().skip(1) {
        let f: Vec<&str> = l.split(',').collect();
        let [id, _, numbers @ ..] = &f[..] else {
            continue;
        };
        let v: Vec<f64> = numbers.iter().filter_map(|x| x.parse().ok()).collect();
        let Ok(v) = <[f64; 4]>::try_from(v) else {
            continue;
        };
        if buildings.last().is_none_or(|b| b.0 != *id) {
            buildings.push((id.to_string(), Vec::new()));
        }
        buildings.last_mut().unwrap().1.push(v);
    }
    let (mut errors, mut plain, mut explained, mut real) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut inside = 0;
    for (_, days) in &buildings {
        let day = |d: &[f64; 4], kwh: f64| Day {
            outside: d[0],
            kwh,
            open: d[3] == 1.0,
        };
        let known: Vec<Day> = days
            .iter()
            .enumerate()
            .filter(|(i, _)| i / 7 % 2 == 0)
            .map(|(_, d)| day(d, d[1]))
            .collect();
        let other: Vec<&[f64; 4]> = days
            .iter()
            .enumerate()
            .filter(|(i, _)| i / 7 % 2 == 1)
            .map(|(_, d)| d)
            .collect();
        let after: Vec<Day> = other.iter().map(|d| day(d, d[2])).collect();
        let Some(b) = Building::learn(&known) else {
            continue;
        };
        let (without, used): (f64, f64) = (
            other.iter().map(|d| d[1]).sum(),
            other.iter().map(|d| d[2]).sum(),
        );
        let (saved, margin) = b.saved(&after);
        let truth = without - used;
        errors.push(100.0 * (saved - truth).abs() / without);
        // Without looking at the weather: as much per day as in the known weeks.
        let mean = sum(&known) / known.len() as f64 * after.len() as f64;
        plain.push(100.0 * (mean - used - truth).abs() / without);
        inside += usize::from((saved - truth).abs() <= margin);
        explained.push(100.0 * b.explained());
        real.push(100.0 * truth / without);
    }
    use czai::stats::{mean, median, quantile};
    println!(
        "{} buildings; the measure really saves {:.1}% on average ({:.1}% to {:.1}%)",
        errors.len(),
        mean(&real),
        quantile(&real, 0.0),
        quantile(&real, 1.0)
    );
    println!(
        "Error of the saving, in points of the use: {:.2} in the middle, {:.2} in the worst tenth, {:.2} at most",
        median(&errors),
        quantile(&errors, 0.9),
        quantile(&errors, 1.0)
    );
    println!(
        "With the average day instead of the weather: {:.2}, {:.2}, {:.2}",
        median(&plain),
        quantile(&plain, 0.9),
        quantile(&plain, 1.0)
    );
    println!(
        "Truth within the margin: {inside}; weather and opening days explain {:.0}% in the middle",
        median(&explained)
    );
}

/// `outside,kwh,open` with a header, one line per day.
fn load(path: &str) -> Vec<Day> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("{path}: {e}");
        std::process::exit(1);
    });
    text.lines()
        .skip(1)
        .filter_map(|l| {
            let f: Vec<&str> = l.split(',').map(str::trim).collect();
            Some(Day {
                outside: f.first()?.parse().ok()?,
                kwh: f.get(1)?.parse().ok()?,
                open: f.get(2).is_none_or(|o| *o != "0"),
            })
        })
        .collect()
}

fn main() {
    let args = Args::parse();
    if args.flag("--eval") {
        return eval();
    }
    if let Some(path) = args.value("--check") {
        return check(&path);
    }
    let files = args.positional();
    let mut rng = Rng::new(3);
    let (before, after) = if let [a, b] = &files[..] {
        (load(a), load(b))
    } else {
        println!("An invented school: new windows in the summer, then a colder winter\n");
        let mut after = year(
            &mut rng,
            &Weather {
                cold: 2.0,
                saving: 0.14,
            },
            24.0,
            6.0,
        );
        for d in &mut after[290..294] {
            d.kwh += 190.0;
        }
        (
            year(
                &mut rng,
                &Weather {
                    cold: 0.0,
                    saving: 0.0,
                },
                24.0,
                6.0,
            ),
            after,
        )
    };
    let Some(b) = Building::learn(&before) else {
        eprintln!("Too few days to learn from");
        std::process::exit(1);
    };
    println!(
        "Before: {} kWh. Heating below {}, cooling above {}, weather explains {:.0}% of the variation",
        k(sum(&before)),
        b.heat_below.map_or("-".into(), |t| format!("{t} °C")),
        b.cool_above.map_or("-".into(), |t| format!("{t} °C")),
        100.0 * b.explained()
    );
    let should: f64 = after.iter().map(|d| b.expected(d)).sum();
    println!(
        "After: {} kWh; in this weather the old building would have used {}",
        k(sum(&after)),
        k(should)
    );
    let (saved, margin) = b.saved(&after);
    println!(
        "Saved: {} kWh ± {} ({:.1}%); the bills alone say {}",
        k(saved),
        k(margin),
        100.0 * saved / should,
        k(sum(&before) - sum(&after))
    );
    for (i, d, more) in b.waste(&after) {
        println!(
            "Day {}: {} kWh at {:.0} °C, {} more than it should be",
            i + 1,
            k(d.kwh),
            d.outside,
            k(more)
        );
    }
}
