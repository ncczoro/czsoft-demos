use czai::cli::{self, Args};
use czai::llm::Llm;
use hs_code_finder::{Answer, KNOWN, Tariff, UNSEEN, ask, classify};

fn eval(llm: &dyn Llm, tariff: &Tariff) {
    let mut rows = Vec::new();
    for (name, products) in [("while building", &KNOWN[..]), ("unseen", &UNSEEN[..])] {
        let (mut listed, mut search, mut once, mut kept, mut right) = (0, 0, 0, 0, 0);
        for (product, code) in products {
            let options = tariff.candidates(product, 8);
            listed += usize::from(options.iter().any(|(c, _)| c == code));
            search += usize::from(options.first().is_some_and(|(c, _)| c == code));
            let first = ask(llm, product, &options).unwrap_or_else(|e| cli::fail(e));
            once += usize::from(matches!(&first, Answer::Suggested { code: c, .. } if c == code));
            match classify(llm, tariff, product).unwrap_or_else(|e| cli::fail(e)) {
                Answer::Suggested { code: c, because } => {
                    kept += 1;
                    if c == *code {
                        right += 1;
                    } else {
                        println!("wrong: {product}: {c} for \"{because}\", should be {code}");
                    }
                }
                Answer::Broker(why) => println!("broker: {product} ({code}): {why}"),
            }
        }
        let n = products.len();
        rows.push(vec![
            name.into(),
            n.to_string(),
            listed.to_string(),
            search.to_string(),
            once.to_string(),
            format!("{right} of {kept}"),
            (n - kept).to_string(),
        ]);
    }
    let head = [
        "Products",
        "Number",
        "In the top 8",
        "Search alone right",
        "Model once right",
        "Suggested, right",
        "To the broker",
    ];
    println!("\n{}\nwith {}", cli::table(&head, &rows), llm.label());
}

fn main() {
    let args = Args::parse();
    let tariff = Tariff::default();
    let llm = cli::model_or_exit();
    if args.flag("--eval") {
        return eval(llm.as_ref(), &tariff);
    }
    let mut products = args.positional();
    if products.is_empty() {
        products = [KNOWN[1].0, KNOWN[12].0, UNSEEN[16].0]
            .map(String::from)
            .to_vec();
    }
    for product in products {
        println!("{product}");
        match classify(llm.as_ref(), &tariff, &product).unwrap_or_else(|e| cli::fail(e)) {
            Answer::Suggested { code, because } => {
                println!(
                    "  {code} {}\n  because of \"{because}\"",
                    tariff.text(&code)
                );
            }
            Answer::Broker(why) => println!("  ask a customs broker: {why}"),
        }
    }
}
