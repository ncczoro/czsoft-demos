use czai::cli::{self, Args};
use form_extractor::{Field, documents, extract, same};

fn main() {
    let args = Args::parse();
    let llm = cli::model_or_exit();
    let (mut right, mut total) = (0, 0);
    for (i, (doc, truth)) in documents().iter().enumerate() {
        let form = extract(llm.as_ref(), doc).unwrap_or_else(|e| cli::fail(e));
        let rows: Vec<Vec<String>> = form
            .iter()
            .map(|(field, value)| {
                let expected = truth[field].as_str().unwrap_or_default();
                let ok = same(field, value, expected);
                right += usize::from(ok);
                total += 1;
                let shown = match value {
                    Field::Filled(v) => v.clone(),
                    Field::Missing => "(ask the supplier)".into(),
                    Field::Rejected(why) => format!("(for a person: {why})"),
                };
                vec![
                    field.clone(),
                    shown,
                    if ok {
                        "ok".into()
                    } else {
                        format!("expected {expected}")
                    },
                ]
            })
            .collect();
        println!(
            "Document {}\n{}\n",
            i + 1,
            cli::table(&["Field", "Value", "Check"], &rows)
        );
        if !args.flag("--eval") {
            break;
        }
    }
    println!("{right}/{total} fields as expected with {}", llm.label());
}
