use czai::cli::{self, Args};
use czai::llm;
use po_invoice_match::{Via, cases, describe, run};

fn main() {
    let args = Args::parse();
    let model = if args.flag("--no-model") {
        None
    } else {
        Some(llm::from_env().unwrap_or_else(|e| {
            eprintln!("{e}\n\nRun with --no-model to match by code and text only.");
            std::process::exit(2)
        }))
    };
    if let Some(m) = &model {
        eprintln!("Model: {}", m.label());
    }
    for case in cases() {
        println!(
            "== {} ({} / {})",
            case.name, case.po_number, case.invoice_number
        );
        let result = run(model.as_deref(), &case).unwrap_or_else(|e| cli::fail(e));
        let rows: Vec<Vec<String>> = case
            .invoice
            .iter()
            .enumerate()
            .map(|(i, line)| {
                let (code, via) =
                    result
                        .links
                        .get(&i)
                        .map_or(("-".to_string(), "unmatched"), |(c, v)| {
                            (
                                c.clone(),
                                match v {
                                    Via::Code => "code",
                                    Via::Text => "text",
                                    Via::Model => "model, checked",
                                },
                            )
                        });
                vec![
                    i.to_string(),
                    line.description.clone(),
                    code,
                    via.to_string(),
                ]
            })
            .collect();
        println!(
            "{}",
            cli::table(&["#", "Invoice line", "PO line", "Matched by"], &rows)
        );
        if result.ready_to_pay() {
            println!("Ready to pay.\n");
        } else {
            println!("Hold for a person:");
            for e in &result.exceptions {
                println!("  - {}", describe(e));
            }
            println!();
        }
    }
}
