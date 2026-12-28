use czai::cli::{self, Args};
use czai::llm::Llm;
use czai::ml::Rng;
use label_check::{Finding, Label, bars, check, draw, in_one_go, order, spoil};

fn show(f: &Finding) {
    match f {
        Finding::Wrong {
            field,
            printed,
            ordered,
        } => println!("  STOP {field}: printed \"{printed}\", ordered \"{ordered}\""),
        Finding::Look { field, why } => println!("  LOOK {field}: {why}"),
    }
}

/// Half of the labels carry one mistake. How many are caught, how many good ones are stopped?
fn eval(llm: &dyn Llm, n: usize, seed: u64) {
    let mut rng = Rng::new(seed);
    let (mut bad, mut good) = (0, 0);
    // stopped, looked at, passed: for wrong labels and for right ones; then the usual way
    let mut t = [[0; 3]; 2];
    let mut plain = [[0; 2]; 2];
    for i in 0..n {
        let o = order(&mut rng);
        let (label, planted) = if i % 2 == 0 {
            let (l, f) = spoil(&o, &mut rng);
            (l, Some(f))
        } else {
            (Label::right(&o), None)
        };
        let p = draw(&label, seed * 1_000 + i as u64);
        let found = check(llm, &o, &p).unwrap_or_else(|e| cli::fail(e));
        let name = planted.map_or("right".into(), |f| format!("wrong {f}"));
        println!("{:>2}. {}, {name}", i + 1, o.product);
        found.iter().for_each(show);
        // For a wrong label the finding must be about the planted field.
        let stop = found
            .iter()
            .any(|f| matches!(f, Finding::Wrong { .. }) && planted.is_none_or(|p| p == f.field()));
        let look = found.iter().any(|f| planted.is_none_or(|p| p == f.field()));
        let row = usize::from(planted.is_none());
        t[row][if stop {
            0
        } else if look {
            1
        } else {
            2
        }] += 1;
        let ok = in_one_go(llm, &o, &p).unwrap_or_else(|e| cli::fail(e));
        plain[row][usize::from(ok)] += 1;
        if planted.is_some() {
            bad += 1
        } else {
            good += 1
        }
    }
    let row = |name: &str, a: [usize; 3], of: usize| {
        vec![
            name.into(),
            of.to_string(),
            a[0].to_string(),
            a[1].to_string(),
            a[2].to_string(),
        ]
    };
    println!(
        "\n{}",
        cli::table(
            &[
                "",
                "Labels",
                "Line stopped",
                "Somebody looks",
                "Let through"
            ],
            &[
                row("one mistake, this program", t[0], bad),
                row("no mistake, this program", t[1], good),
                row(
                    "one mistake, model asked \"does it match?\"",
                    [plain[0][0], 0, plain[0][1]],
                    bad
                ),
                row(
                    "no mistake, model asked \"does it match?\"",
                    [plain[1][0], 0, plain[1][1]],
                    good
                ),
            ]
        )
    );
}

fn main() {
    let args = Args::parse();
    // For a check against another program: number, stripes. Each code is read back first.
    if let Some(n) = args
        .value("--stripes")
        .and_then(|n| n.parse::<usize>().ok())
    {
        let mut rng = Rng::new(8);
        for _ in 0..n {
            let twelve: String = (0..12).map(|_| rng.range(0, 10).to_string()).collect();
            let ean = format!("{twelve}{}", bars::check_digit(&twelve));
            let stripes = bars::stripes(&ean);
            let row: Vec<u8> = format!("0000{stripes}0000")
                .chars()
                .flat_map(|c| [if c == '1' { 20 } else { 240 }; 2])
                .collect();
            assert_eq!(bars::read_row(&row).as_ref(), Some(&ean), "read back");
            println!("{ean} {stripes}");
        }
        return;
    }
    let seed = args
        .value("--seed")
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let mut rng = Rng::new(seed);
    if let Some(dir) = args.value("--draw") {
        for i in 0..6 {
            let o = order(&mut rng);
            let l = if i % 2 == 0 {
                spoil(&o, &mut rng).0
            } else {
                Label::right(&o)
            };
            let path = format!("{dir}/label-{i}.png");
            std::fs::write(&path, draw(&l, i).png()).unwrap_or_else(|e| {
                eprintln!("{path}: {e}");
                std::process::exit(1);
            });
            println!("{path}");
        }
        return;
    }
    let llm = cli::model_or_exit();
    if args.flag("--eval") {
        let n = args
            .value("--labels")
            .and_then(|n| n.parse().ok())
            .unwrap_or(24);
        return eval(llm.as_ref(), n, seed);
    }
    for i in 0..4 {
        let o = order(&mut rng);
        let l = if i % 2 == 0 {
            spoil(&o, &mut rng).0
        } else {
            Label::right(&o)
        };
        println!("{} lot {}, best before {}", o.product, o.lot, o.best_before);
        let found = check(llm.as_ref(), &o, &draw(&l, i)).unwrap_or_else(|e| cli::fail(e));
        if found.is_empty() {
            println!("  label and order agree");
        }
        found.iter().for_each(show);
    }
}
