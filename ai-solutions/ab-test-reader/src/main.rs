use ab_test_reader::{
    Day, Plan, Verdict, World, chance_b_is_better, first_answer, peeking, read, simulate,
};
use czai::cli::{self, Args};
use czai::ml::Rng;

const NORMAL: World = World {
    visitors_per_day: 6000.0,
    rate: 0.04,
    lift: 0.0,
    share_b: 0.5,
    lost_b: 0.0,
};

fn show(days: &[Day]) {
    let r = read(days, &Plan::default());
    println!(
        "  day {}: A {:.2}%, B {:.2}%, change {:+.1}% (between {:+.1}% and {:+.1}%)",
        days.len(),
        r.rate[0] * 100.0,
        r.rate[1] * 100.0,
        r.lift * 100.0,
        r.interval.0 * 100.0,
        r.interval.1 * 100.0
    );
    println!(
        "  ordinary p {:.3}, p that holds when looked at daily {:.3}, chance B is better {:.0}%",
        r.p_once,
        r.p_always_valid,
        chance_b_is_better(&r, days) * 100.0
    );
    println!("  → {:?}", r.verdict);
}

fn eval() {
    let runs = 2000;
    let days = 42;
    let mut rows = Vec::new();
    for (name, lift, lost) in [
        ("no difference", 0.0, 0.0),
        ("B is 5% better", 0.05, 0.0),
        ("B is 10% better", 0.10, 0.0),
        ("B is 10% worse", -0.10, 0.0),
        ("no difference, 3% of B not recorded", 0.0, 0.03),
    ] {
        let mut rng = Rng::new(2026);
        let mut peek = [0usize; 2];
        let mut ours = [0usize; 4];
        let mut day = 0;
        for _ in 0..runs {
            let t = simulate(
                &World {
                    lift,
                    lost_b: lost,
                    ..NORMAL
                },
                days,
                &mut rng,
            );
            if let Some(d) = peeking(&t) {
                peek[usize::from(read(&t[..d], &Plan::default()).lift > 0.0)] += 1;
            }
            let answer = first_answer(&t, &Plan::default());
            day += answer.as_ref().map_or(days, |a| a.0);
            match answer.map(|a| a.1) {
                Some(Verdict::UseB) => ours[0] += 1,
                Some(Verdict::KeepA) => ours[1] += 1,
                Some(Verdict::Broken(_)) => ours[2] += 1,
                _ => ours[3] += 1,
            }
        }
        let share = |n: usize| format!("{:.1}%", 100.0 * n as f64 / runs as f64);
        rows.push(vec![
            name.into(),
            share(peek[1]),
            share(peek[0]),
            share(ours[0]),
            share(ours[1]),
            share(ours[2]),
            share(ours[3]),
            format!("{:.0}", day as f64 / runs as f64),
        ]);
    }
    let head = [
        "Truth",
        "Peeking: B wins",
        "Peeking: A wins",
        "Reader: use B",
        "Reader: keep A",
        "Reader: broken",
        "No difference seen",
        "Days",
    ];
    println!(
        "{}\n{runs} simulated tests of up to {days} days each",
        cli::table(&head, &rows)
    );
}

fn main() {
    let args = Args::parse();
    if args.flag("--eval") {
        return eval();
    }
    let mut rng = Rng::new(
        args.value("--seed")
            .and_then(|s| s.parse().ok())
            .unwrap_or(4),
    );
    println!("No real difference, looked at every day:");
    let days = loop {
        let days = simulate(&NORMAL, 42, &mut rng);
        if peeking(&days).is_some_and(|d| d > 3) {
            break days;
        }
    };
    let stop = peeking(&days).expect("a false winner");
    println!("  an ordinary test calls a winner on day {stop}. Reading the same day properly:");
    show(&days[..stop]);
    println!("  and after six weeks:");
    show(&days);
    println!("\nB really is 10% better:");
    let days = simulate(
        &World {
            lift: 0.10,
            ..NORMAL
        },
        42,
        &mut rng,
    );
    let (day, _) = first_answer(&days, &Plan::default()).unwrap_or((42, Verdict::NoDifference));
    show(&days[..day]);
    println!("\n3% of B's visitors are not recorded:");
    show(&simulate(
        &World {
            lost_b: 0.03,
            ..NORMAL
        },
        14,
        &mut rng,
    ));
}
