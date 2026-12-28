use battery_scheduler::{SHOP, day, forecast, levels};
use czai::cli::{self, Args};
use czai::ml::Rng;

const START: f64 = 4.0;

fn eval() {
    let mut rng = Rng::new(2026);
    let mut rows = Vec::new();
    let mut year = [0.0; 5];
    // The two usual ways take over what is left in the battery the evening before. The plan returns to
    // where it began every midnight, so nobody gains from an emptier battery.
    let (mut own, mut timed) = (START, START);
    let mut planning = 0.0;
    for (season, title) in [(0.0, "winter"), (0.5, "spring and autumn"), (1.0, "summer")] {
        let days = if season == 0.5 { 182 } else { 91 };
        let mut sum = [0.0; 5];
        for _ in 0..days {
            let season = (season + rng.normal(0.0, 0.1)).clamp(0.0, 1.0);
            let d = day(&mut rng, season);
            let (a, b) = (SHOP.own_use(&d, own), SHOP.timer(&d, timed));
            own = levels(own, &a.moves)[23];
            timed = levels(timed, &b.moves)[23];
            // Prices are published the day before; sun and use are only guessed.
            let guess = forecast(&mut rng, &d);
            let start = std::time::Instant::now();
            let p = SHOP.plan(&guess, START);
            planning += start.elapsed().as_secs_f64();
            let costs = [
                SHOP.total(&d, &[0.0; 24]),
                a.cost,
                b.cost,
                SHOP.total(&d, &p.moves),
                SHOP.plan(&d, START).cost,
            ];
            for (s, c) in sum.iter_mut().zip(costs) {
                *s += c;
            }
        }
        for (y, s) in year.iter_mut().zip(sum) {
            *y += s;
        }
        rows.push(
            std::iter::once(format!("{title}, {days} days"))
                .chain(sum.map(|s| format!("{s:.0}")))
                .collect::<Vec<_>>(),
        );
    }
    rows.push(
        std::iter::once("year".to_string())
            .chain(year.map(|s| format!("{s:.0}")))
            .collect(),
    );
    println!(
        "{}",
        cli::table(
            &[
                "Cost in euros",
                "No battery",
                "Own sun first",
                "Timer",
                "This plan",
                "If the forecast were right"
            ],
            &rows
        )
    );
    println!(
        "\nSaved in a year: own sun first {:.0}, timer {:.0}, this plan {:.0} euros",
        year[0] - year[1],
        year[0] - year[2],
        year[0] - year[3]
    );
    println!("{:.2} ms to plan a day", planning * 1_000.0 / 364.0);
}

fn main() {
    let args = Args::parse();
    if args.flag("--eval") {
        return eval();
    }
    let mut rng = Rng::new(
        args.value("--seed")
            .and_then(|s| s.parse().ok())
            .unwrap_or(8),
    );
    if args.flag("--json") {
        // Days and our plans, for an outside program to solve again.
        for i in 0..200 {
            let d = day(&mut rng, f64::from(i % 10) / 9.0);
            let p = SHOP.plan(&d, START);
            println!(
                "{}",
                serde_json::json!({"price": d.price, "sun": d.sun, "load": d.load, "fee": d.fee, "start": START, "moves": p.moves, "cost": p.cost})
            );
        }
        return;
    }
    let d = day(&mut rng, 0.7);
    let p = SHOP.plan(&d, START);
    let l = levels(START, &p.moves);
    let rows: Vec<Vec<String>> = (0..24)
        .map(|h| {
            let what = match p.moves[h] {
                m if m > 0.0 => format!("charge {m:.1}"),
                m if m < 0.0 => format!("give {:.1}", -m),
                _ => String::new(),
            };
            let bar = "█".repeat((l[h]).round() as usize);
            vec![
                format!("{h:02}:00"),
                format!("{:.3}", d.price[h]),
                format!("{:.1}", d.sun[h]),
                format!("{:.1}", d.load[h]),
                what,
                format!("{:.1}", l[h]),
                bar,
            ]
        })
        .collect();
    println!(
        "{}",
        cli::table(
            &["Hour", "Price", "Sun", "Use", "Battery (kWh)", "Charge", ""],
            &rows
        )
    );
    let none = SHOP.total(&d, &[0.0; 24]);
    println!(
        "\nThe day costs {:.2} euros: {:.2} without a battery, {:.2} when it only stores the sun, {:.2} on a timer",
        p.cost,
        none,
        SHOP.own_use(&d, START).cost,
        SHOP.timer(&d, START).cost
    );
}
