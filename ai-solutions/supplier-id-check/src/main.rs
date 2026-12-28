use czai::cli::{self, Args};
use czai::ml::Rng;
use supplier_id_check::{KINDS, Supplier, check, mistakes, random, review};

fn eval() {
    let mut rng = Rng::new(2026);
    let rows: Vec<Vec<String>> = KINDS
        .iter()
        .map(|k| {
            let (mut c, mut c_found, mut s, mut s_found) = (0, 0, 0, 0);
            for _ in 0..200 {
                let (changed, swapped) = mistakes(&random(k, &mut rng));
                c += changed.len();
                c_found += changed.iter().filter(|m| check(k.code, m).is_err()).count();
                s += swapped.len();
                s_found += swapped.iter().filter(|m| check(k.code, m).is_err()).count();
            }
            let share =
                |found: usize, all: usize| format!("{:.1}%", 100.0 * found as f64 / all as f64);
            vec![
                k.name.into(),
                c.to_string(),
                share(c_found, c),
                s.to_string(),
                share(s_found, s),
            ]
        })
        .collect();
    println!(
        "{}",
        cli::table(
            &[
                "Number",
                "One digit wrong",
                "caught",
                "Neighbours swapped",
                "caught"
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
    if let Some(n) = args.value("--samples") {
        // "kind,number,valid" lines, for comparing with another implementation.
        let mut rng = Rng::new(1);
        for k in &KINDS {
            for i in 0..n.parse::<usize>().unwrap_or(100) {
                let valid = random(k, &mut rng);
                let number = if i % 2 == 0 {
                    valid
                } else {
                    let (changed, swapped) = mistakes(&valid);
                    rng.pick(&[changed, swapped].concat()).clone()
                };
                println!("{},{number},{}", k.code, check(k.code, &number).is_ok());
            }
        }
        return;
    }
    if let [code, number] = args.positional().as_slice() {
        match check(code, number) {
            Ok(()) => println!("✓ {number}: the check digits match"),
            Err(e) => println!("✗ {number}: {e}"),
        }
        return;
    }
    let rows: Vec<Vec<String>> = KINDS
        .iter()
        .map(|k| {
            let ok = check(k.code, k.example).is_ok();
            vec![
                k.code.into(),
                k.name.into(),
                k.example.into(),
                if ok { "✓" } else { "✗" }.into(),
            ]
        })
        .collect();
    println!(
        "{}\n",
        cli::table(&["Kind", "Number", "Example", "Valid"], &rows)
    );
    let supplier = Supplier {
        name: "Muster Metall".into(),
        tax: ("de-vat".into(), "DE136695976".into()),
        iban: "DE89370400440532013000".into(),
    };
    for (what, iban) in [
        ("The account on file", "DE89 3704 0044 0532 0130 00"),
        ("Two digits swapped", "DE89 3704 0044 0532 0310 00"),
        (
            "\"We changed banks\", by email",
            "GB82 WEST 1234 5698 7654 32",
        ),
    ] {
        println!("{what}: {iban}");
        let reasons = review(&supplier, iban, &[], false);
        if reasons.is_empty() {
            println!("  pay");
        }
        for r in reasons {
            println!("  hold: {r}");
        }
    }
}
