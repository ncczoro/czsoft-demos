use czai::cli::{self, Args};
use reply_drafts::{draft, mentions, messages, orders};

fn main() {
    let args = Args::parse();
    let llm = cli::model_or_exit();
    let all_orders = orders();
    let all = messages();
    let chosen: Vec<_> = if args.flag("--eval") {
        all.iter().collect()
    } else {
        all.iter().take(2).collect()
    };
    let (mut ready, mut facts, mut fact_total) = (0, 0, 0);
    for m in &chosen {
        let order = all_orders
            .iter()
            .find(|o| o["id"] == m.order.as_str())
            .expect("order");
        println!("Customer ({}): {}", m.order, m.text);
        let checked = draft(llm.as_ref(), order, &m.text).unwrap_or_else(|e| cli::fail(e));
        println!("Draft: {}", checked.draft);
        if checked.ready() {
            ready += 1;
            println!("→ ready for a person to send");
        } else {
            for p in &checked.problems {
                println!("→ fix: {p}");
            }
        }
        for f in &m.must_mention {
            fact_total += 1;
            let ok = mentions(&checked.draft, f);
            facts += usize::from(ok);
            if !ok {
                println!("→ missing the fact the customer asked for: {f}");
            }
        }
        println!();
    }
    if args.flag("--eval") {
        println!(
            "{ready}/{} drafts passed every check; {facts}/{fact_total} needed facts stated; with {}",
            chosen.len(),
            llm.label()
        );
    }
}
