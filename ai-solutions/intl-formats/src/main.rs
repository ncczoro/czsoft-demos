use czai::cli::{self, Args};
use czai::date::Date;
use intl_formats::{Reading, amount, country, date};

fn say_date(r: &Reading<Date>) -> String {
    match r {
        Reading::One(d) => d.to_string(),
        Reading::Ask(v) => format!(
            "ask: {}?",
            v.iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" or ")
        ),
        Reading::None => "no date".into(),
    }
}

fn say_money(r: &Reading<amount::Money>) -> String {
    let one = |m: &amount::Money| {
        format!(
            "{} {}",
            m.value,
            m.currency.as_deref().unwrap_or("(no currency)")
        )
    };
    match r {
        Reading::One(m) => one(m),
        Reading::Ask(v) => format!(
            "ask: {}?",
            v.iter().map(one).collect::<Vec<_>>().join(" or ")
        ),
        Reading::None => "no amount".into(),
    }
}

/// How often a reading was right, asked or wrong, or found nothing.
#[derive(Default)]
struct Count {
    right: usize,
    asks: usize,
    wrong: usize,
    none: usize,
    /// Wrong or useless: the truth is not among the answers offered.
    missing: usize,
}

impl Count {
    fn add<T: PartialEq>(&mut self, r: &Reading<T>, truth: &T, same: impl Fn(&T, &T) -> bool) {
        match r {
            Reading::One(x) if same(x, truth) => self.right += 1,
            Reading::One(_) => self.wrong += 1,
            Reading::Ask(v) => {
                self.asks += 1;
                self.missing += usize::from(!v.iter().any(|x| same(x, truth)));
            }
            Reading::None => self.none += 1,
        }
    }

    fn row(&self, name: &str) -> Vec<String> {
        [name.to_string()]
            .into_iter()
            .chain(
                [self.right, self.asks, self.wrong, self.none, self.missing].map(|n| n.to_string()),
            )
            .collect()
    }
}

/// Lines made by another program: country, kind (date or money), text, truth (ISO date, or value and
/// currency), separated by tabs.
fn check(path: &str, verbose: bool) {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("{path}: {e}");
        std::process::exit(1);
    });
    let mut counts: [Count; 4] = Default::default();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let [code, kind, written, truth] = f[..] else {
            continue;
        };
        let home = country(code);
        if kind == "date" {
            let truth = Date::parse(truth).expect("an ISO date");
            for (i, c) in [home, None].into_iter().enumerate() {
                let r = date::read(written, c);
                counts[i].add(&r, &truth, |a, b| a == b);
                if verbose
                    && (i == 0 || !matches!(r, Reading::Ask(_)))
                    && !matches!(&r, Reading::One(d) if *d == truth)
                {
                    println!(
                        "{code} {} {written}: {} instead of {truth}",
                        ["with country", "without"][i],
                        say_date(&r)
                    );
                }
            }
        } else {
            let (value, currency) = truth.split_once(' ').expect("value and currency");
            let truth = amount::Money {
                value: value.parse().expect("a value"),
                currency: Some(currency.into()),
            };
            let same = |a: &amount::Money, b: &amount::Money| {
                (a.value - b.value).abs() < 1e-6 && a.currency == b.currency
            };
            for (i, c) in [home, None].into_iter().enumerate() {
                let r = amount::read(written, c);
                counts[2 + i].add(&r, &truth, same);
                if verbose
                    && !matches!(&r, Reading::One(m) if same(m, &truth))
                    && !matches!(&r, Reading::Ask(_))
                {
                    println!(
                        "{code} {} {written}: {} instead of {} {currency}",
                        ["with country", "without"][i],
                        say_money(&r),
                        truth.value
                    );
                }
            }
        }
    }
    let names = [
        "Dates, country known",
        "Dates, country unknown",
        "Amounts, country known",
        "Amounts, country unknown",
    ];
    let rows: Vec<Vec<String>> = names.iter().zip(&counts).map(|(n, c)| c.row(n)).collect();
    println!(
        "{}",
        cli::table(
            &[
                "",
                "Right",
                "Asks",
                "Wrong",
                "Not read",
                "Truth not offered"
            ],
            &rows
        )
    );
}

fn main() {
    let args = Args::parse();
    if let Some(path) = args.value("--check") {
        return check(&path, args.flag("--verbose"));
    }
    let home = args
        .value("--country")
        .and_then(|c| country(&c.to_uppercase()));
    let own = args.positional();
    if !own.is_empty() {
        for t in &own {
            println!(
                "{t}\n  as a date: {}\n  as an amount: {}",
                say_date(&date::read(t, home)),
                say_money(&amount::read(t, home))
            );
        }
        return;
    }
    let mut rows = Vec::new();
    for (t, c) in [
        ("03/04/2026", ""),
        ("03/04/2026", "US"),
        ("03/04/2026", "FR"),
        ("13/04/2026", ""),
        ("3 kwietnia 2026", ""),
        ("令和8年4月3日", ""),
        ("26-04-03", "SE"),
    ] {
        rows.push(vec![
            t.into(),
            c.into(),
            say_date(&date::read(t, country(c))),
        ]);
    }
    for (t, c) in [
        ("1.234 €", ""),
        ("1.234 €", "DE"),
        ("1.234,50 €", ""),
        ("25.000 ₫", ""),
        ("12,34,567.00 ₹", ""),
        ("¥1200", ""),
        ("$19.99", "AU"),
        ("1’234.50 CHF", ""),
    ] {
        rows.push(vec![
            t.into(),
            c.into(),
            say_money(&amount::read(t, country(c))),
        ]);
    }
    println!("{}", cli::table(&["Text", "Country", "Reading"], &rows));
}
