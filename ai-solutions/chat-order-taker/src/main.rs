use chat_order_taker::{catalog, reply, take_order};
use czai::cli::{self, Args};
use serde_json::Value;
use std::collections::BTreeMap;

fn main() {
    let args = Args::parse();
    let llm = cli::model_or_exit();
    let catalog = catalog();
    let samples: Value =
        serde_json::from_str(include_str!("../data/messages.json")).expect("messages.json");
    let samples = samples.as_array().expect("array");

    if args.flag("--eval") {
        let mut passed = 0;
        for sample in samples {
            let text = sample["text"].as_str().unwrap_or_default();
            let expect: BTreeMap<String, i64> = sample["expect"]
                .as_object()
                .into_iter()
                .flatten()
                .map(|(k, v)| (k.clone(), v.as_i64().unwrap_or(0)))
                .collect();
            let ok = match chat_order_taker::read_message(llm.as_ref(), text) {
                Ok((is_order, mentions)) => {
                    let order = chat_order_taker::build_order(&catalog, is_order, &mentions);
                    let lines_ok = order.quantities() == expect;
                    let question_ok = !sample["question"].as_bool().unwrap_or(false)
                        || !order.questions.is_empty();
                    let not_order_ok =
                        !sample["not_order"].as_bool().unwrap_or(false) || !order.is_order;
                    let ok = lines_ok && question_ok && not_order_ok;
                    if !ok && args.flag("--verbose") {
                        eprintln!(
                            "  model read: {mentions:?}\n  {}",
                            reply(&order).replace('\n', "\n  ")
                        );
                    }
                    ok
                }
                Err(e) => {
                    eprintln!("  error: {e}");
                    false
                }
            };
            passed += usize::from(ok);
            println!("{} {text}", if ok { "PASS" } else { "FAIL" });
        }
        println!(
            "\n{passed}/{} messages handled as expected with {}",
            samples.len(),
            llm.label()
        );
        return;
    }

    let messages: Vec<String> = match args.positional() {
        words if !words.is_empty() => vec![words.join(" ")],
        _ => samples
            .iter()
            .take(3)
            .filter_map(|s| s["text"].as_str().map(String::from))
            .collect(),
    };
    for message in messages {
        println!("Customer: {message}");
        match take_order(llm.as_ref(), &catalog, &message) {
            Ok(order) => println!("{}\n", reply(&order)),
            Err(e) => cli::fail(e),
        }
    }
}
