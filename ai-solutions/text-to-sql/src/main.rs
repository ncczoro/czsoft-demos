use czai::cli::{self, Args};
use text_to_sql::{Answer, answer, cases, run, same_result, sample_database};

fn main() {
    let args = Args::parse();
    let db = sample_database();
    let llm = cli::model_or_exit();
    let all = cases();
    let asked: Vec<(String, Option<String>)> = match args.positional() {
        words if !words.is_empty() => vec![(words.join(" "), None)],
        _ if args.flag("--eval") => all.into_iter().map(|c| (c.question, c.sql)).collect(),
        _ => all
            .into_iter()
            .take(3)
            .map(|c| (c.question, c.sql))
            .collect(),
    };
    let eval = args.flag("--eval");
    let (mut right, mut fixed) = (0, 0);
    for (question, reference) in &asked {
        println!("Q: {question}");
        let reply = answer(llm.as_ref(), &db, question).unwrap_or_else(|e| cli::fail(e));
        let ok = match (&reply, reference) {
            (Answer::Table { table, .. }, Some(sql)) => {
                same_result(&run(&db, sql).expect("reference query"), table)
            }
            (Answer::CannotAnswer(_) | Answer::Failed { .. }, None) => eval,
            _ => false,
        };
        right += usize::from(ok);
        match reply {
            Answer::Table {
                sql,
                explanation,
                table,
                attempts,
            } => {
                fixed += usize::from(attempts > 1);
                println!("SQL: {sql}\n{explanation}");
                let headers: Vec<&str> = table.columns.iter().map(String::as_str).collect();
                let rows: Vec<Vec<String>> = table
                    .rows
                    .iter()
                    .take(10)
                    .map(|r| r.iter().map(|c| c.show()).collect())
                    .collect();
                println!("{}", cli::table(&headers, &rows));
                if table.rows.len() > 10 {
                    println!("({} rows, first 10 shown)", table.rows.len());
                }
            }
            Answer::CannotAnswer(why) => println!("Declined: {why}"),
            Answer::Failed { sql, reason } => println!("Not run: {reason}\nSQL: {sql}"),
        }
        if eval {
            println!("{}", if ok { "RIGHT" } else { "WRONG" });
        }
        println!();
    }
    if eval {
        println!(
            "{right}/{} right ({fixed} after one fix) with {}",
            asked.len(),
            llm.label()
        );
    }
}
