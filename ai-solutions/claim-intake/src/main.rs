use claim_intake::{File, SAMPLES, file, read, reply};
use czai::cli::{self, Args};
use czai::date::Date;
use czai::text::cents;

fn show(f: &File) {
    println!("  goes to: {:?}", f.route);
    for n in &f.notes {
        println!("  to check: {n}");
    }
    if let Some(a) = f.at_most {
        println!("  estimate after the deductible: {}", cents(a));
    }
}

fn main() {
    let args = Args::parse();
    let llm = cli::model_or_exit();
    println!("Model: {}\n", llm.label());
    if let Some(message) = args.positional().first() {
        let sent = args
            .value("--sent")
            .and_then(|d| Date::parse(&d))
            .unwrap_or(Date::parse("2026-12-28").expect("a date"));
        let c = read(llm.as_ref(), message, sent).unwrap_or_else(|e| cli::fail(e));
        let f = file(&c, sent);
        println!("{c:?}\n");
        show(&f);
        println!("\n{}", reply(&c, &f));
        return;
    }
    let eval = args.flag("--eval");
    let (mut facts, mut right, mut wrong, mut routes) = (0, 0, 0, 0);
    for s in if eval { &SAMPLES[..] } else { &SAMPLES[..4] } {
        let sent = Date::parse(s.sent).expect("a date");
        let c = read(llm.as_ref(), s.text, sent).unwrap_or_else(|e| cli::fail(e));
        let f = file(&c, sent);
        let (policy, date, loss, amount) = s.claim;
        let checks = [
            (
                "policy",
                c.policy.as_deref().unwrap_or("") == policy,
                c.policy.is_none(),
            ),
            ("date", c.date == Date::parse(date), c.date.is_none()),
            ("cause", c.loss == Some(loss), c.loss.is_none()),
            (
                "estimate",
                c.amount.unwrap_or(0) == amount * 100,
                c.amount.is_none(),
            ),
        ];
        println!("{}", s.text);
        for (name, ok, empty) in checks {
            facts += 1;
            right += usize::from(ok);
            if !ok {
                wrong += usize::from(!empty);
                println!("  {}: {name}", if empty { "NOT READ" } else { "WRONG" });
            }
        }
        routes += usize::from(f.route == s.route);
        if f.route != s.route {
            println!("  SHOULD GO TO: {:?}", s.route);
        }
        if !c.refused.is_empty() {
            println!(
                "  refused, no proof in the message: {}",
                c.refused.join(", ")
            );
        }
        show(&f);
        println!("  reply: {}\n", reply(&c, &f));
    }
    if eval {
        println!(
            "Facts right: {right} of {facts}, wrong: {wrong}, left open: {}",
            facts - right - wrong
        );
        println!("Sent to the right place: {routes} of {}", SAMPLES.len());
    }
}
