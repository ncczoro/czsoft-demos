use czai::cli::{self, Args};
use czai::ml::Rng;
use czai::text::{fold, similarity};
use sanctions_screening::{
    Decision, Entry, Party, Screener, Sort, VARIANTS, customers, namesakes, variant, watch_list,
};

/// What many systems do today: compare whole names, exactly or by edit distance.
fn simple(list: &[Entry], p: &Party, at_least: f64) -> bool {
    let name = fold(&p.name);
    list.iter()
        .any(|e| e.sort == p.sort && similarity(&fold(&e.name), &name) >= at_least)
}

fn eval() {
    let (mut rows, mut people_seen) = (Vec::new(), 0);
    let mut found = vec![[0usize; 4]; VARIANTS.len()];
    let mut false_alerts = [0usize; 5];
    let mut same_name = 0;
    for seed in [2026, 1, 2, 3, 4] {
        let mut rng = Rng::new(seed);
        let list = watch_list(&mut rng);
        let sample = customers(&mut rng, &list, 1000);
        let screener = Screener::new(list.clone(), &sample);
        for (kind, f) in found.iter_mut().enumerate() {
            for e in &list {
                let Some(name) = variant(kind, e, &mut rng) else {
                    continue;
                };
                let p = Party {
                    name,
                    sort: e.sort,
                    born: e.born,
                    country: e.country.clone(),
                };
                f[0] += 1;
                f[1] += usize::from(simple(&list, &p, 1.0));
                f[2] += usize::from(simple(&list, &p, 0.85));
                f[3] += usize::from(screener.screen(&p).is_some());
            }
        }
        let people = customers(&mut rng, &list, 4000);
        people_seen += people.len();
        for p in &people {
            false_alerts[1] += usize::from(simple(&list, p, 1.0));
            false_alerts[2] += usize::from(simple(&list, p, 0.85));
            let Some(alert) = screener.screen(p) else {
                continue;
            };
            same_name += usize::from(namesakes(&p.name, &list[alert.entry].name, p.sort));
            false_alerts[if alert.decision == Decision::Hold {
                3
            } else {
                4
            }] += 1;
        }
    }
    let total: Vec<usize> = (0..4).map(|c| found.iter().map(|f| f[c]).sum()).collect();
    for (name, f) in VARIANTS
        .iter()
        .zip(&found)
        .map(|(n, f)| (*n, f.to_vec()))
        .chain([("All", total)])
    {
        let share = |n: usize| format!("{:.1}%", 100.0 * n as f64 / f[0] as f64);
        rows.push(vec![
            name.into(),
            f[0].to_string(),
            share(f[1]),
            share(f[2]),
            share(f[3]),
        ]);
    }
    println!(
        "{}",
        cli::table(
            &[
                "How the listed name comes back",
                "Cases",
                "Exact",
                "Edit distance 85%",
                "This demo"
            ],
            &rows
        )
    );
    println!(
        "\nOrdinary customers stopped, of {people_seen}: exact {}, edit distance {}, this demo {} held and {} in the low queue (birth year differs); {same_name} of those have the same name as a listed one",
        false_alerts[1], false_alerts[2], false_alerts[3], false_alerts[4]
    );
}

fn main() {
    let args = Args::parse();
    if args.flag("--eval") {
        return eval();
    }
    let mut rng = Rng::new(2026);
    let list = watch_list(&mut rng);
    let screener = Screener::new(list.clone(), &customers(&mut rng, &list, 1000));
    let show = |p: &Party| {
        println!(
            "{} ({})",
            p.name,
            p.born.map_or("born ?".into(), |b| format!("born {b}"))
        );
        match screener.screen(p) {
            None => println!("  clear"),
            Some(a) => {
                println!(
                    "  {:?} {:.0}%: {}",
                    a.decision,
                    a.score * 100.0,
                    screener.entries[a.entry].name
                );
                println!("  {}", a.reasons.join("; "));
            }
        }
    };
    if let Some(name) = args.positional().first() {
        let sort = if args.flag("--company") {
            Sort::Company
        } else {
            Sort::Person
        };
        return show(&Party {
            name: name.clone(),
            sort,
            born: None,
            country: String::new(),
        });
    }
    for (i, kind) in [(1, 4), (2, 5), (4, 7), (5, 2), (6, 6)] {
        let e = &list[i];
        if let Some(name) = variant(kind, e, &mut rng) {
            show(&Party {
                name,
                sort: e.sort,
                born: e.born,
                country: e.country.clone(),
            });
        }
    }
    for p in customers(&mut rng, &list, 3) {
        show(&p);
    }
}
