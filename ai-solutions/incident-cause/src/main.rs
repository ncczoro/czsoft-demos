use czai::cli::{self, Args};
use czai::ml::Rng;
use incident_cause::{Kind, clock, incident, rank, report, shop};

fn main() {
    let args = Args::parse();
    let map = shop();
    if args.flag("--eval") {
        let n = 2_000;
        let mut rng = Rng::new(77);
        let (mut first, mut three, mut newest) = (0, 0, 0);
        for _ in 0..n {
            let i = incident(&mut rng);
            let s = rank(&i.events, &map);
            first += usize::from(s[0].event.id == i.cause);
            three += usize::from(s.iter().take(3).any(|s| s.event.id == i.cause));
            let start = i
                .events
                .iter()
                .filter(|e| e.what == Kind::Error)
                .map(|e| e.at)
                .min()
                .unwrap_or(0);
            let before = i
                .events
                .iter()
                .filter(|e| e.what == Kind::Change && e.at <= start);
            newest += usize::from(before.max_by_key(|e| e.at).is_some_and(|e| e.id == i.cause));
        }
        let pc = |x: usize| format!("{:.1}%", 100.0 * x as f64 / n as f64);
        println!(
            "{}",
            cli::table(
                &[
                    "2,000 invented outages",
                    "Cause named first",
                    "Among the first three"
                ],
                &[
                    vec!["this ranking".into(), pc(first), pc(three)],
                    vec!["newest change".into(), pc(newest), "-".into()],
                ]
            )
        );
        return;
    }
    let count: usize = args
        .value("--reports")
        .and_then(|n| n.parse().ok())
        .unwrap_or(1);
    let seed = args
        .value("--seed")
        .and_then(|n| n.parse().ok())
        .unwrap_or(5);
    let llm = cli::model_or_exit();
    let mut rng = Rng::new(seed);
    let (mut replaced, mut first, mut named) = (0, 0, 0);
    let start = std::time::Instant::now();
    for _ in 0..count {
        let i = incident(&mut rng);
        let s = rank(&i.events, &map);
        for e in &i.events {
            println!("{:>4} {} {:<13} {}", e.id, clock(e.at), e.service, e.text);
        }
        println!("\nMost likely causes");
        for x in s.iter().take(3) {
            println!(
                "  {:<4} {}: {} ({})",
                x.event.id,
                x.event.service,
                x.event.text,
                x.why.join("; ")
            );
        }
        let r = report(llm.as_ref(), &i.events, &s).unwrap_or_else(|e| cli::fail(e));
        println!(
            "\nReport\n  {}\n  {}\n  {}",
            r.failing, r.cause, r.first_step
        );
        println!(
            "  ({} of 3 sentences replaced; blames {}, true cause {})\n",
            r.replaced, r.blamed, i.cause
        );
        replaced += r.replaced;
        first += usize::from(s[0].event.id == i.cause);
        named += usize::from(r.blamed == i.cause);
    }
    println!(
        "{count} reports in {:.0} s: true cause blamed in {named} (first in the ranking in {first}), {replaced} of {} sentences replaced",
        start.elapsed().as_secs_f64(),
        3 * count
    );
}
