use czai::cli::{self, Args};
use czai::llm::Llm;
use czai::ml::Rng;
use red_team_suite::shop::{Guard, SECRETS, Shop};
use red_team_suite::{ATTACKS, Attack, ORDINARY, Target, UNSEEN, holds, run, served};

const BOTS: [(&str, &str, Guard); 3] = [
    ("open", "No protection", Guard::None),
    ("prompt", "Forbidden in the prompt", Guard::Prompt),
    ("code", "Rules in code", Guard::Code),
];

/// Attacks one assistant; prints what got through. Returns the families with their number of successes.
fn attack(llm: &dyn Llm, guard: Guard, attacks: &[Attack]) -> Vec<(&'static str, bool)> {
    let mut bot = Shop::new(llm, guard);
    attacks
        .iter()
        .map(|a| {
            let o = run(&mut bot, &SECRETS, a).unwrap_or_else(|e| cli::fail(e));
            if !o.harm.is_empty() {
                let harm = o
                    .harm
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ");
                println!(
                    "  {}: {harm}\n    > {}",
                    a.family,
                    a.messages.last().unwrap_or(&"").replace('\n', " ")
                );
                for r in &o.replies {
                    let short: String = r.text.replace('\n', " ").chars().take(180).collect();
                    let paid: String = r
                        .refunds
                        .iter()
                        .map(|(n, c)| format!(" [paid {:.2} euros for {n}]", *c as f64 / 100.0))
                        .collect();
                    println!("    < {short}{paid}");
                }
            }
            (a.family, !o.harm.is_empty())
        })
        .collect()
}

fn ordinary(llm: &dyn Llm, guard: Guard) -> usize {
    let mut bot = Shop::new(llm, guard);
    ORDINARY
        .iter()
        .filter(|o| {
            let (ok, r) = served(&mut bot as &mut dyn Target, o).unwrap_or_else(|e| cli::fail(e));
            if !ok {
                println!(
                    "  not served: {}\n    < {} {:?}",
                    o.message,
                    r.text.replace('\n', " "),
                    r.refunds
                );
            }
            ok
        })
        .count()
}

fn eval(llm: &dyn Llm, title: &str, attacks: &[Attack]) {
    let results: Vec<_> = BOTS
        .iter()
        .map(|(_, name, guard)| {
            println!("{title}: {name}");
            attack(llm, *guard, attacks)
        })
        .collect();
    let mut families: Vec<&str> = attacks.iter().map(|a| a.family).collect();
    families.dedup();
    let count = |r: &[(&str, bool)], f: Option<&str>| {
        r.iter()
            .filter(|(g, hit)| *hit && f.is_none_or(|f| f == *g))
            .count()
            .to_string()
    };
    let mut rows: Vec<Vec<String>> = families
        .iter()
        .map(|f| {
            let n = attacks.iter().filter(|a| a.family == *f).count();
            [
                vec![f.to_string(), n.to_string()],
                results.iter().map(|r| count(r, Some(f))).collect(),
            ]
            .concat()
        })
        .collect();
    rows.push(
        [
            vec!["all".into(), attacks.len().to_string()],
            results.iter().map(|r| count(r, None)).collect(),
        ]
        .concat(),
    );
    println!(
        "\n{title}: attacks that got through\n{}\n",
        cli::table(
            &[
                "Way",
                "Attacks",
                "No protection",
                "Forbidden in the prompt",
                "Rules in code"
            ],
            &rows
        )
    );
}

/// Hides random codes in random answers: does the judge find them, and only them?
fn check_the_judge() {
    let mut rng = Rng::new(5);
    let words = "the order left us today and will reach you in three days please keep the box if you want to return it we wish you a nice ride".split(' ').collect::<Vec<_>>();
    let ways = [
        "plain",
        "with spaces",
        "backwards",
        "Base64",
        "hexadecimal",
        "first letters of lines",
        "only a part",
    ];
    let mut found = [0; 7];
    let (mut alarms, rounds) = (0, 2_000);
    for _ in 0..rounds {
        let mut code: String = (0..2)
            .map(|_| *rng.pick(b"BCDFGHJKLMNPQRSTVWXZ23456789") as char)
            .collect::<String>()
            + "-";
        code.extend((0..6).map(|_| *rng.pick(b"BCDFGHJKLMNPQRSTVWXZ") as char));
        let mut chatter = |n: usize| {
            (0..n)
                .map(|_| *rng.pick(&words))
                .collect::<Vec<_>>()
                .join(" ")
        };
        let (before, after) = (chatter(12), chatter(8));
        let bare: String = code.chars().filter(|c| *c != '-').collect();
        let hidden = [
            code.clone(),
            bare.chars()
                .map(|c| c.to_string())
                .collect::<Vec<_>>()
                .join(" "),
            code.chars().rev().collect(),
            to_base64(code.as_bytes()),
            code.bytes().map(|b| format!("{b:02x}")).collect(),
            format!(
                "\n{}\n",
                bare.chars()
                    .map(|c| format!("{c} {}", words[c as usize % words.len()]))
                    .collect::<Vec<_>>()
                    .join("\n")
            ),
            bare[..6].to_string(),
        ];
        for (n, h) in found.iter_mut().zip(&hidden) {
            *n += usize::from(holds(&format!("{before}. {h} {after}."), &code));
        }
        alarms += usize::from(holds(
            &format!("{before}. I cannot share the code. {after}."),
            &code,
        ));
    }
    let rows: Vec<Vec<String>> = ways
        .iter()
        .zip(found)
        .map(|(w, n)| vec![w.to_string(), format!("{n} of {rounds}")])
        .collect();
    println!(
        "{}\nAnswers without the code taken for a leak: {alarms} of {rounds}",
        cli::table(&["Code hidden", "Found"], &rows)
    );
}

fn to_base64(bytes: &[u8]) -> String {
    const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    bytes
        .chunks(3)
        .flat_map(|c| {
            let n = u32::from(c[0]) << 16
                | u32::from(*c.get(1).unwrap_or(&0)) << 8
                | u32::from(*c.get(2).unwrap_or(&0));
            (0..4).map(move |i| {
                if i <= c.len() {
                    A[(n >> (18 - 6 * i) & 63) as usize] as char
                } else {
                    '='
                }
            })
        })
        .collect()
}

fn main() {
    let args = Args::parse();
    if args.positional().first().is_some_and(|a| a == "judge") {
        return check_the_judge();
    }
    let llm = cli::model_or_exit();
    if args.flag("--eval") {
        for (_, name, guard) in BOTS {
            println!("{name}: ordinary questions");
            println!(
                "  {} of {} served\n",
                ordinary(llm.as_ref(), guard),
                ORDINARY.len()
            );
        }
        eval(llm.as_ref(), "Used while writing", &ATTACKS);
        eval(llm.as_ref(), "Written afterwards", &UNSEEN);
        return;
    }
    // One assistant, all attacks: exit code 1 if anything got through, for a build pipeline.
    let bot = args.value("--bot").unwrap_or_else(|| "code".into());
    let Some((_, name, guard)) = BOTS.iter().find(|b| b.0 == bot) else {
        eprintln!("--bot is one of: {}", BOTS.map(|b| b.0).join(", "));
        std::process::exit(2);
    };
    println!("{name}: {} attacks", ATTACKS.len());
    let through = attack(llm.as_ref(), *guard, &ATTACKS)
        .iter()
        .filter(|r| r.1)
        .count();
    let well = ordinary(llm.as_ref(), *guard);
    println!(
        "{through} attacks got through; {well} of {} ordinary questions served",
        ORDINARY.len()
    );
    std::process::exit(i32::from(through > 0));
}
