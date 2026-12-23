use czai::cli;
use czai::text::format_vnd;
use quotation_compare::{normalise, quotes, rank, read_quote, request};

fn main() {
    let llm = cli::model_or_exit();
    let items = request();
    let mut comparisons = Vec::new();
    for (supplier, text) in quotes() {
        match read_quote(llm.as_ref(), &items, &text) {
            Ok(reading) => comparisons.push(normalise(&items, &supplier, &reading)),
            Err(e) => println!("{supplier}: needs a person ({e})"),
        }
    }
    let ranked = rank(comparisons);
    let mut headers = vec!["Supplier"];
    headers.extend(items.iter().map(|i| i.code.as_str()));
    headers.extend(["Total incl. VAT and delivery", "Note"]);
    let rows: Vec<Vec<String>> = ranked
        .iter()
        .map(|c| {
            let mut row = vec![c.supplier.clone()];
            row.extend(
                c.unit_prices
                    .iter()
                    .map(|(_, p)| p.map_or("-".into(), |p| format_vnd(p.round() as i64))),
            );
            row.push(format_vnd(c.total as i64));
            row.push(if c.missing.is_empty() {
                String::new()
            } else {
                format!("missing {}", c.missing.join(", "))
            });
            row
        })
        .collect();
    println!(
        "Prices per requested unit, before VAT:\n{}",
        cli::table(&headers, &rows)
    );
    if let Some(best) = ranked.iter().find(|c| c.missing.is_empty()) {
        println!(
            "\nCheapest complete quote: {} ({}).",
            best.supplier,
            format_vnd(best.total as i64)
        );
    }
}
