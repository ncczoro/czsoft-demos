use czai::cli::{self, Args};
use route_planner::{Plan, Problem, benchmark, nearest, plan, sample, verify};
use std::time::Instant;

fn clock(minutes: f64) -> String {
    format!("{:02}:{:02}", minutes as u32 / 60, minutes as u32 % 60)
}

fn checked(p: &Problem, result: Plan) -> Plan {
    verify(p, &result).unwrap_or_else(|e| {
        eprintln!("the plan is wrong: {e}");
        std::process::exit(1);
    });
    result
}

fn main() {
    let args = Args::parse();
    if args.flag("--eval") {
        let mut rows = Vec::new();
        for stops in [40, 80, 160] {
            let mut sums = [0.0f64; 5];
            let seeds = 6;
            for seed in 0..seeds {
                let p = sample(stops, seed);
                let simple = checked(&p, nearest(&p));
                let start = Instant::now();
                let ours = checked(&p, plan(&p, 40_000, seed));
                let values = [
                    simple.rounds.len() as f64,
                    simple.distance,
                    ours.rounds.len() as f64,
                    ours.distance,
                    start.elapsed().as_secs_f64(),
                ];
                for (s, v) in sums.iter_mut().zip(values) {
                    *s += v / seeds as f64;
                }
            }
            rows.push(vec![
                stops.to_string(),
                format!("{:.1}", sums[0]),
                format!("{:.0}", sums[1]),
                format!("{:.1}", sums[2]),
                format!(
                    "{:.0} ({:+.0}%)",
                    sums[3],
                    (sums[3] / sums[1] - 1.0) * 100.0
                ),
                format!("{:.1} s", sums[4]),
            ]);
        }
        println!(
            "{}",
            cli::table(
                &[
                    "Stops",
                    "Vans, nearest first",
                    "Driving minutes",
                    "Vans, planned",
                    "Driving minutes",
                    "Time"
                ],
                &rows
            )
        );
        return;
    }
    let files = args.positional();
    if !files.is_empty() {
        let steps = args
            .value("--steps")
            .and_then(|s| s.parse().ok())
            .unwrap_or(150_000);
        for file in files {
            let text = std::fs::read_to_string(&file).unwrap_or_else(|e| {
                eprintln!("{file}: {e}");
                std::process::exit(1);
            });
            // Benchmarks count vans first, then distance.
            let p = benchmark(&text, 1000.0).unwrap_or_else(|e| {
                eprintln!("{file}: {e}");
                std::process::exit(1);
            });
            let start = Instant::now();
            let best = checked(&p, plan(&p, steps, 1));
            let name = file.rsplit('/').next().unwrap_or(&file).to_string();
            println!(
                "{name}: {} vans, distance {:.2}, {:.1} s",
                best.rounds.len(),
                best.distance,
                start.elapsed().as_secs_f64()
            );
        }
        return;
    }
    let p = sample(40, 3);
    let simple = checked(&p, nearest(&p));
    let best = checked(&p, plan(&p, 40_000, 1));
    println!(
        "40 shops. Nearest first: {} vans, {:.0} minutes of driving. Planned: {} vans, {:.0} minutes.\n",
        simple.rounds.len(),
        simple.distance,
        best.rounds.len(),
        best.distance
    );
    for (i, round) in best.rounds.iter().enumerate() {
        let load: f64 = round.iter().map(|s| p.stops[*s].load).sum();
        println!("Van {}: {load:.0} of {:.0} pallets", i + 1, p.capacity);
        let (mut at, mut time) = (0, p.stops[0].open);
        for &s in round {
            let stop = &p.stops[s];
            time = (time + p.stops[at].service + p.distance(at, s)).max(stop.open);
            println!(
                "  {} {:8} {:.0} pallets, open {} to {}",
                clock(time),
                stop.name,
                stop.load,
                clock(stop.open),
                clock(stop.close)
            );
            at = s;
        }
        println!(
            "  {} back",
            clock(time + p.stops[at].service + p.distance(at, 0))
        );
    }
}
