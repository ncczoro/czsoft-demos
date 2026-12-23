use czai::cli::{self, Args};
use data_cleaner::{apply, dataset, plan, score};

fn main() {
    let args = Args::parse();
    let rows = args
        .value("--rows")
        .and_then(|s| s.parse().ok())
        .unwrap_or(300);
    let llm = cli::model_or_exit();
    let (mut decisions, mut right_decisions) = (0, 0);
    let (mut cells, mut right_cells, mut refused_total) = (0, 0, 0);
    for seed in [1, 2, 3] {
        let data = dataset(rows, seed);
        println!(
            "== Spreadsheet {seed}: {} rows, columns {:?} ==",
            data.table.rows.len(),
            data.table.headers
        );
        let chosen = match plan(llm.as_ref(), &data.table) {
            Ok(p) => p,
            Err(e) => {
                println!("model error: {e}\n");
                continue;
            }
        };
        let cleaned = apply(&data.table, &chosen);
        for (c, report) in cleaned.columns.iter().enumerate() {
            decisions += 1;
            let ok = chosen[c] == data.expected[c];
            right_decisions += usize::from(ok);
            refused_total += usize::from(report.refused);
            println!(
                "  {:<16} {:<16} {}{}",
                report.header,
                chosen[c].id(),
                if ok {
                    "✓".to_string()
                } else {
                    format!("✗ (expected {})", data.expected[c].id())
                },
                if report.refused {
                    " — refused by code: fails on most values, column left as is".to_string()
                } else {
                    format!(
                        " — {} changed, {} flagged",
                        report.changed,
                        report.flagged.len()
                    )
                }
            );
        }
        let s = score(&data, &cleaned);
        cells += s.cells;
        right_cells += s.right;
        println!(
            "  rows: {} empty removed, {} duplicates removed ({} of {} planted found, {} wrongly removed)",
            cleaned.empty_rows,
            cleaned.duplicates.len(),
            s.duplicates_found,
            s.duplicates,
            s.wrongly_removed
        );
        println!(
            "  cells equal to the known clean value: {} of {}; unreadable values flagged: {} of {}",
            s.right, s.cells, s.unreadable_flagged, s.unreadable
        );
        if let Some(i) = cleaned.source_rows.iter().position(|r| *r > 3) {
            println!(
                "  before: {:?}",
                data.table.rows[cleaned.source_rows[i] - 1]
            );
            println!("  after:  {:?}", cleaned.table.rows[i]);
        }
        println!();
    }
    println!(
        "Column actions chosen as expected: {right_decisions} of {decisions}; refused by code: {refused_total}; cells right after cleaning: {right_cells} of {cells} ({}).",
        cli::percent(right_cells as f64 / cells.max(1) as f64)
    );
}
