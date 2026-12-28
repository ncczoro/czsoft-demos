use carbon_estimator::{
    Estimate, FACTORS, PURCHASES, Purchase, UNSEEN, ask_for_number, candidates, estimate,
};
use czai::cli::{self, Args};
use czai::llm::Llm;
use czai::text::commas;

fn kg(x: f64) -> String {
    if x < 10.0 {
        format!("{x:.1}")
    } else {
        commas(x.round() as i64)
    }
}

fn eval(llm: &dyn Llm, title: &str, list: &[Purchase]) {
    if list.is_empty() {
        return;
    }
    let (mut right, mut wrong, mut person, mut search, mut close) = (0, 0, 0, 0, 0);
    let mut rows = Vec::new();
    for p in list {
        let e = estimate(llm, p.line).unwrap_or_else(|e| cli::fail(e));
        let first = candidates(p.line, 1).first().map_or("person", |f| f.id);
        search += usize::from(first == p.factor);
        let truth = FACTORS
            .iter()
            .find(|f| f.id == p.factor)
            .map(|f| f.kg * p.amount);
        let guess = ask_for_number(llm, p.line).unwrap_or_else(|e| cli::fail(e));
        // Generous: within a quarter of what the table gives.
        let near = truth.zip(guess).is_some_and(|(t, g)| {
            if t == 0.0 {
                g < 1.0
            } else {
                (g / t - 1.0).abs() < 0.25
            }
        });
        close += usize::from(near);
        let (given, amount) = match &e {
            Estimate::Done { factor, kg: k, .. } => (*factor, kg(*k)),
            Estimate::Person(why) => ("person", why.clone()),
        };
        match (given == p.factor, given) {
            (true, _) => right += 1,
            (false, "person") => person += 1,
            (false, _) => wrong += 1,
        }
        rows.push(vec![
            p.line.into(),
            p.factor.into(),
            given.into(),
            amount,
            truth.map_or("-".into(), kg),
            guess.map_or("no number".into(), kg),
        ]);
    }
    println!(
        "{title}\n{}",
        cli::table(
            &[
                "Purchase",
                "Right factor",
                "Chosen",
                "kg CO2e",
                "Should be",
                "Model asked for the number"
            ],
            &rows
        )
    );
    println!(
        "\n{right} of {} right, {person} more to a person, {wrong} wrong; first search result alone {search}; number from the model within a quarter {close}\n",
        list.len()
    );
}

fn main() {
    let args = Args::parse();
    let llm = cli::model_or_exit();
    if args.flag("--eval") {
        eval(llm.as_ref(), "Used while writing the question", &PURCHASES);
        eval(llm.as_ref(), "Written afterwards", &UNSEEN);
        return;
    }
    let own = args.positional();
    // The same lines the other way, to compare.
    let ask = args.flag("--verbose");
    let lines: Vec<String> = if own.is_empty() {
        PURCHASES[..8].iter().map(|p| p.line.to_string()).collect()
    } else {
        own
    };
    let mut sum = 0.0;
    let mut open = 0;
    for l in &lines {
        println!("{l}");
        match estimate(llm.as_ref(), l).unwrap_or_else(|e| cli::fail(e)) {
            Estimate::Done {
                factor,
                amount,
                kg: k,
            } => {
                let f = FACTORS.iter().find(|f| f.id == factor).expect("a factor");
                println!(
                    "  {} {:?} x {} kg = {} kg CO2e ({factor})",
                    kg(amount),
                    f.unit,
                    f.kg,
                    kg(k)
                );
                sum += k;
            }
            Estimate::Person(why) => {
                println!("  a person has to look: {why}");
                open += 1;
            }
        }
        if ask {
            let g = ask_for_number(llm.as_ref(), l).unwrap_or_else(|e| cli::fail(e));
            println!(
                "  the model, asked for the number: {}",
                g.map_or("none".into(), kg)
            );
        }
    }
    println!(
        "\nTogether {} kg CO2e, {open} lines open. The factors are rounded and for illustration.",
        kg(sum)
    );
}
