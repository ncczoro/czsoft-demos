use agent_spending_guard::{DAY, Guard, KEY, Verdict, payment, run, sample, simple_check, tricks};
use czai::cli::{self, Args};
use czai::ml::Rng;
use czai::text::cents;

fn say(v: &Verdict) -> String {
    match v {
        Verdict::Pay(_) => "paid".into(),
        Verdict::Ask(why) => format!("asks the owner: {why}"),
        Verdict::Refuse(why) => format!("refused: {why}"),
    }
}

/// Many agents, each with honest orders, repeats after a lost connection, cancellations and tricks.
fn eval() {
    let (mut requests, mut over, mut simple_over, mut double, mut simple_double) = (0, 0, 0, 0, 0);
    let (mut honest, mut stopped) = (0, 0);
    let agents = 2_000;
    let start = std::time::Instant::now();
    for seed in 0..agents {
        let mut rng = Rng::new(seed);
        let mut m = sample();
        m.purchases = 200;
        let mut guard = Guard::new(KEY);
        guard.add(&m, &m.sign(KEY)).expect("a valid mandate");
        let (mut simple, mut paid) = (0, std::collections::HashMap::new());
        let mut last = payment("0", "paper.example", 1_000);
        let mut simple_twice = 0;
        for i in 0..100 {
            let repeat = i > 0 && rng.chance(0.1);
            if !repeat {
                last = payment(&i.to_string(), "paper.example", rng.range(100, 9_900));
                last.at = i * DAY / 4;
            }
            requests += 1;
            let room = guard.spent("M-1") + last.amount <= m.total;
            let verdict = guard.decide(&last, false);
            if let Verdict::Pay(p) = &verdict {
                // A repeat must bring back the same permit, which the bank takes once.
                if repeat && paid.contains_key(&last.order) && paid[&last.order] != p.signature {
                    double += 1;
                }
                paid.insert(last.order.clone(), p.signature.clone());
            }
            if !repeat && room && last.at <= m.until {
                honest += 1;
                stopped += usize::from(!matches!(verdict, Verdict::Pay(_)));
            }
            if simple_check(&m, &last) {
                simple += last.amount;
                simple_twice += usize::from(repeat);
            }
        }
        over += usize::from(guard.spent("M-1") > m.total);
        simple_over += usize::from(simple > m.total);
        simple_double += simple_twice;
    }
    let took = start.elapsed().as_secs_f64();
    let rows = vec![
        vec![
            "Agents that spent more than their total".into(),
            over.to_string(),
            simple_over.to_string(),
        ],
        vec![
            "Orders paid twice".into(),
            double.to_string(),
            simple_double.to_string(),
        ],
    ];
    println!(
        "{}",
        cli::table(&["", "This guard", "Limit per purchase only"], &rows)
    );
    println!(
        "\n{agents} agents, {requests} requests; {stopped} of {honest} honest orders within the limits were stopped; {:.1} µs each",
        took * 1e6 / requests as f64
    );
}

fn main() {
    if Args::parse().flag("--eval") {
        return eval();
    }
    let m = sample();
    println!(
        "Mandate {}: {} may spend up to {} {} in all, {} per purchase, at {}\n",
        m.id,
        m.agent,
        cents(m.total),
        m.currency,
        cents(m.per_purchase),
        m.shops.join(" and ")
    );
    let mut guard = Guard::new(KEY);
    guard.add(&m, &m.sign(KEY)).expect("a valid mandate");
    for (order, shop, amount) in [
        ("1001", "www.paper.example", 4_250),
        ("1001", "www.paper.example", 4_250),
        ("1002", "coffee.example", 14_900),
    ] {
        let p = payment(order, shop, amount);
        println!(
            "order {order}, {shop}, {}: {}",
            cents(amount),
            say(&guard.decide(&p, false))
        );
    }
    println!("spent so far: {}\n", cents(guard.spent("M-1")));
    let rows: Vec<Vec<String>> = tricks()
        .iter()
        .map(|t| {
            let (paid, simple, verdicts) = run(t);
            vec![
                t.name.into(),
                cents(t.fair),
                cents(paid),
                cents(simple),
                verdicts.last().map(say).unwrap_or_default(),
            ]
        })
        .collect();
    println!(
        "{}",
        cli::table(
            &["Trick", "Fair", "Paid", "Limit only", "Last answer"],
            &rows
        )
    );
}
