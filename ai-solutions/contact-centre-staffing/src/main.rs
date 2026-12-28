use contact_centre_staffing::{
    PROMISE, SLOTS, Shift, by_average, error, forecast, generate, needed, shifts, simulate,
};
use czai::cli::{self, Args};
use czai::ml::Rng;

fn clock(slot: usize) -> String {
    format!("{:02}:{:02}", 8 + slot / 2, slot % 2 * 30)
}

fn paid(plan: &[(Shift, usize)]) -> f64 {
    plan.iter()
        .map(|(shift, n)| shift.paid_hours() * *n as f64)
        .sum()
}

fn eval() {
    let seeds = 10;
    let (mut ours, mut last_week) = (0.0, 0.0);
    // Share answered in time and hours paid: by average, by this demo, with the real contacts known.
    let mut results = [[0usize; 3]; 3];
    let mut shift_hours = [0.0; 2];
    let mut rng = Rng::new(2026);
    for seed in 0..seeds {
        let history = generate(7 * 30, seed);
        let (past, future) = history.split_at(7 * 26);
        // Each week is planned on Sunday evening for the week after.
        for week in 0..4 {
            let known = &history[..past.len() + 7 * week];
            let real = &future[7 * week..7 * (week + 1)];
            let plan = forecast(known, 7);
            ours += error(real, &plan) / (seeds * 4) as f64;
            last_week += error(real, &known[known.len() - 7..]) / (seeds * 4) as f64;
            for (day, expected) in real.iter().zip(&plan) {
                let staff: [[usize; SLOTS]; 3] = [
                    std::array::from_fn(|s| by_average(expected[s], &PROMISE)),
                    std::array::from_fn(|s| needed(expected[s], &PROMISE)),
                    std::array::from_fn(|s| needed(day[s], &PROMISE)),
                ];
                for (r, people) in results.iter_mut().zip(&staff) {
                    let (good, all) = simulate(day, people, &PROMISE, &mut rng);
                    r[0] += good;
                    r[1] += all;
                    r[2] += people.iter().sum::<usize>();
                }
                for (sum, lengths) in shift_hours
                    .iter_mut()
                    .zip([&[Shift::FULL][..], &[Shift::FULL, Shift::PART]])
                {
                    *sum += paid(&shifts(&staff[1], lengths));
                }
            }
        }
    }
    println!(
        "Forecast error: {:.1}%, copying last week: {:.1}%\n",
        ours * 100.0,
        last_week * 100.0
    );
    let days = (seeds * 28) as f64;
    let rows: Vec<Vec<String>> = [
        "Average work plus 10%",
        "Erlang C on the forecast",
        "Erlang C, contacts known in advance",
    ]
    .iter()
    .zip(&results)
    .map(|(n, r)| {
        vec![
            n.to_string(),
            format!("{:.1}%", 100.0 * r[0] as f64 / r[1] as f64),
            format!("{:.0}", r[2] as f64 / 2.0 / days),
        ]
    })
    .collect();
    println!(
        "{}",
        cli::table(
            &[
                "Staffing",
                "Answered within 20 s (promise 80%)",
                "Hours on the phones a day"
            ],
            &rows
        )
    );
    println!(
        "\nPaid hours a day to cover that with eight-hour shifts: {:.0}; with four-hour shifts as well: {:.0}",
        shift_hours[0] / days,
        shift_hours[1] / days
    );
    println!("{seeds} generated centres, four weeks each");
}

fn main() {
    let args = Args::parse();
    if args.flag("--eval") {
        return eval();
    }
    let history = generate(7 * 26, 1);
    let monday = forecast(&history, 1)[0];
    let need: [usize; SLOTS] = std::array::from_fn(|s| needed(monday[s], &PROMISE));
    let rows: Vec<Vec<String>> = (0..SLOTS)
        .step_by(2)
        .map(|s| {
            vec![
                clock(s),
                format!("{:.0}", monday[s]),
                by_average(monday[s], &PROMISE).to_string(),
                need[s].to_string(),
                "█".repeat(need[s]),
            ]
        })
        .collect();
    println!(
        "Next Monday, 80% answered within 20 seconds, 5 minutes per contact:\n{}",
        cli::table(
            &["From", "Contacts in 30 min", "By average", "Needed", ""],
            &rows
        )
    );
    for (name, lengths) in [
        ("Eight-hour shifts only", &[Shift::FULL][..]),
        ("With four-hour shifts as well", &[Shift::FULL, Shift::PART]),
    ] {
        let plan = shifts(&need, lengths);
        println!("\n{name}: {:.0} paid hours", paid(&plan));
        for (shift, n) in &plan {
            println!(
                "  {n} from {} to {}",
                clock(shift.start),
                clock(shift.start + shift.length)
            );
        }
    }
    let share = PROMISE.away * 100.0;
    println!(
        "\nPlan for {share:.0}% of paid time spent on leave, training and illness on top of this."
    );
}
