//! Questions about sales, answered by SQL that a person can read.
//!
//! The model writes one SELECT statement. Code refuses anything else before SQLite sees it, SQLite
//! confirms the statement is read-only, and the connection itself is read-only. If the query fails,
//! the model gets the error once to fix it. The SQL is always shown next to the answer.

use czai::date::Date;
use czai::llm::{self, Error, Llm};
use czai::ml::Rng;
use rusqlite::types::ValueRef;
use rusqlite::{Connection, OpenFlags};
use serde_json::{Value, json};

pub const PROVINCES: &[&str] = &[
    "Hà Nội",
    "TP. Hồ Chí Minh",
    "Đà Nẵng",
    "Hải Phòng",
    "Cần Thơ",
    "Bắc Ninh",
    "Đồng Nai",
    "Khánh Hòa",
];
pub const SEGMENTS: &[&str] = &["retail", "dealer", "business"];
pub const STATUSES: &[&str] = &["delivered", "shipping", "cancelled"];
const CATEGORIES: &[(&str, &[(&str, i64)])] = &[
    (
        "Đồ uống",
        &[
            ("Nước suối 500ml", 5_000),
            ("Trà xanh 450ml", 10_000),
            ("Cà phê lon", 14_000),
            ("Nước cam ép 1L", 32_000),
        ],
    ),
    (
        "Thực phẩm khô",
        &[
            ("Mì gói tôm chua cay", 4_500),
            ("Gạo thơm 5kg", 120_000),
            ("Đường trắng 1kg", 25_000),
            ("Bột mì 1kg", 22_000),
        ],
    ),
    (
        "Gia dụng",
        &[
            ("Nước rửa chén 750ml", 28_000),
            ("Khăn giấy hộp", 18_000),
            ("Bột giặt 3kg", 135_000),
        ],
    ),
    (
        "Văn phòng phẩm",
        &[
            ("Giấy A4 ram 500 tờ", 72_000),
            ("Bút bi hộp 20 cây", 60_000),
            ("Bìa hồ sơ", 3_500),
            ("Sổ tay A5", 15_000),
        ],
    ),
];

pub const SCHEMA: &str = "\
CREATE TABLE customers (id INTEGER PRIMARY KEY, name TEXT, province TEXT, segment TEXT, joined DATE);
CREATE TABLE products (id INTEGER PRIMARY KEY, name TEXT, category TEXT, price INTEGER);
CREATE TABLE orders (id INTEGER PRIMARY KEY, customer_id INTEGER REFERENCES customers(id), order_date DATE, status TEXT);
CREATE TABLE order_items (order_id INTEGER REFERENCES orders(id), product_id INTEGER REFERENCES products(id), qty INTEGER, unit_price INTEGER);";

/// Builds the sample database (synthetic, same every run) and returns a read-only connection to it.
pub fn sample_database() -> Connection {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("czai-text-to-sql-{}-{n}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    {
        let mut db = Connection::open(&path).expect("create database");
        db.execute_batch(SCHEMA).expect("schema");
        let tx = db.transaction().expect("transaction");
        fill(&tx);
        tx.commit().expect("commit");
    }
    let db = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("open read-only");
    db.execute_batch("PRAGMA query_only = ON;")
        .expect("query_only");
    let _ = std::fs::remove_file(&path); // the open handle keeps the data until exit (Unix)
    db
}

fn fill(db: &Connection) {
    let mut rng = Rng::new(2026);
    let mut product_id = 0;
    for (category, items) in CATEGORIES {
        for (name, price) in *items {
            product_id += 1;
            db.execute(
                "INSERT INTO products VALUES (?1, ?2, ?3, ?4)",
                (product_id, name, category, price),
            )
            .unwrap();
        }
    }
    for id in 1..=48 {
        let province = PROVINCES[(id as usize * 7 + rng.range(0, 3) as usize) % PROVINCES.len()];
        let segment = *rng.pick(SEGMENTS);
        let joined = Date::new(2025, 1, 1).unwrap().add_days(rng.range(0, 540));
        db.execute(
            "INSERT INTO customers VALUES (?1, ?2, ?3, ?4, ?5)",
            (
                id,
                format!("Khách hàng Mẫu {id:02}"),
                province,
                segment,
                joined.to_string(),
            ),
        )
        .unwrap();
    }
    let start = Date::new(2026, 1, 1).unwrap();
    for id in 1..=600 {
        // Customers 45-48 never order: a question asks for them.
        let customer = rng.range(1, 45);
        let date = start.add_days(rng.range(0, 365));
        let status = if rng.chance(0.08) {
            "cancelled"
        } else if date.days() > Date::new(2026, 12, 20).unwrap().days() {
            "shipping"
        } else {
            "delivered"
        };
        db.execute(
            "INSERT INTO orders VALUES (?1, ?2, ?3, ?4)",
            (id, customer, date.to_string(), status),
        )
        .unwrap();
        for _ in 0..rng.range(1, 5) {
            let product = rng.range(1, product_id + 1);
            let price: i64 = db
                .query_row("SELECT price FROM products WHERE id = ?1", [product], |r| {
                    r.get(0)
                })
                .unwrap();
            let discount = if rng.chance(0.2) { 0.95 } else { 1.0 };
            db.execute(
                "INSERT INTO order_items VALUES (?1, ?2, ?3, ?4)",
                (
                    id,
                    product,
                    rng.range(1, 25),
                    (price as f64 * discount).round() as i64,
                ),
            )
            .unwrap();
        }
    }
}

/// Why a statement was refused before it reached SQLite.
#[derive(Debug, PartialEq)]
pub enum Refusal {
    NotASelect,
    SeveralStatements,
    Comment,
    Forbidden(String),
    NotReadOnly,
}

const FORBIDDEN: &[&str] = &[
    "insert",
    "update",
    "delete",
    "drop",
    "create",
    "alter",
    "replace",
    "attach",
    "detach",
    "pragma",
    "vacuum",
    "reindex",
    "analyze",
    "load_extension",
    "savepoint",
    "release",
    "begin",
    "commit",
    "rollback",
];

/// The words of a statement outside string literals, lowercased.
fn code_words(sql: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut in_string = false;
    for c in sql.chars() {
        if c == '\'' {
            in_string = !in_string;
            continue;
        }
        if in_string {
            continue;
        }
        if c.is_alphanumeric() || c == '_' {
            current.extend(c.to_lowercase());
        } else if !current.is_empty() {
            words.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        words.push(current);
    }
    words
}

/// Checks done in code before the statement is prepared.
pub fn guard(sql: &str) -> Result<String, Refusal> {
    let sql = sql.trim().trim_end_matches(';').trim();
    if sql.contains("--") || sql.contains("/*") {
        return Err(Refusal::Comment);
    }
    if sql.contains(';') {
        return Err(Refusal::SeveralStatements);
    }
    let words = code_words(sql);
    if !matches!(words.first().map(String::as_str), Some("select" | "with")) {
        return Err(Refusal::NotASelect);
    }
    if let Some(w) = words.iter().find(|w| FORBIDDEN.contains(&w.as_str())) {
        return Err(Refusal::Forbidden(w.clone()));
    }
    Ok(sql.to_string())
}

pub const MAX_ROWS: usize = 200;

#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Cell>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Null,
    Number(f64),
    Text(String),
}

impl Cell {
    pub fn show(&self) -> String {
        match self {
            Cell::Null => "—".into(),
            Cell::Number(n) if n.fract() == 0.0 && n.abs() < 1e15 => {
                czai::text::group_thousands(*n as i64)
            }
            Cell::Number(n) => format!("{n:.2}"),
            Cell::Text(t) => t.clone(),
        }
    }

    fn same(&self, other: &Cell) -> bool {
        match (self, other) {
            (Cell::Number(a), Cell::Number(b)) => (a - b).abs() <= 0.01_f64.max(0.005 * b.abs()),
            (a, b) => a == b,
        }
    }
}

#[derive(Debug)]
pub enum RunError {
    Refused(Refusal),
    Sqlite(String),
}

/// Runs a guarded, read-only statement and returns at most [`MAX_ROWS`] rows.
pub fn run(db: &Connection, sql: &str) -> Result<Table, RunError> {
    let sql = guard(sql).map_err(RunError::Refused)?;
    let mut stmt = db
        .prepare(&sql)
        .map_err(|e| RunError::Sqlite(e.to_string()))?;
    if !stmt.readonly() {
        return Err(RunError::Refused(Refusal::NotReadOnly));
    }
    let columns: Vec<String> = stmt.column_names().map(str::to_string).collect();
    let mut rows = Vec::new();
    let mut result = stmt
        .query([])
        .map_err(|e| RunError::Sqlite(e.to_string()))?;
    while let Some(row) = result.next().map_err(|e| RunError::Sqlite(e.to_string()))? {
        let cells = (0..columns.len())
            .map(|i| match row.get_ref(i) {
                Ok(ValueRef::Integer(n)) => Cell::Number(n as f64),
                Ok(ValueRef::Real(x)) => Cell::Number(x),
                Ok(ValueRef::Text(t)) => Cell::Text(String::from_utf8_lossy(t).into_owned()),
                _ => Cell::Null,
            })
            .collect();
        rows.push(cells);
        if rows.len() == MAX_ROWS {
            break;
        }
    }
    Ok(Table { columns, rows })
}

/// Same rows (in any order), allowing extra columns in `got`: each expected column must match one
/// column of `got`, row for row.
pub fn same_result(expected: &Table, got: &Table) -> bool {
    if expected.rows.len() != got.rows.len() {
        return false;
    }
    let width = expected.columns.len();
    if got.columns.len() < width {
        return false;
    }
    // Try every way of picking `width` columns of `got` in order (tables here are narrow).
    let mut picks: Vec<Vec<usize>> = vec![vec![]];
    for _ in 0..width {
        let mut longer = Vec::new();
        for p in &picks {
            for c in (0..got.columns.len()).filter(|c| !p.contains(c)) {
                longer.push([p.as_slice(), &[c]].concat());
            }
        }
        picks = longer;
    }
    picks.iter().any(|pick| {
        let mut unused: Vec<&Vec<Cell>> = got.rows.iter().collect();
        expected.rows.iter().all(|want| {
            match unused
                .iter()
                .position(|row| pick.iter().zip(want).all(|(&c, w)| row[c].same(w)))
            {
                Some(i) => {
                    unused.swap_remove(i);
                    true
                }
                None => false,
            }
        })
    })
}

fn answer_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "sql": {"type": "string"},
            "explanation": {"type": "string"},
            "cannot_answer": {"type": "boolean"}
        },
        "required": ["sql", "explanation", "cannot_answer"],
        "additionalProperties": false
    })
}

pub fn system_prompt() -> String {
    format!(
        "You write one SQLite SELECT statement that answers a question about a shop's sales.\n\
Schema:\n{SCHEMA}\n\
Values: customers.province is one of {provinces}; customers.segment is one of {segments}; orders.status is one of {statuses}. \
Dates are text 'YYYY-MM-DD'; the month of a date is substr(order_date, 1, 7). \
Business terms: revenue is SUM(order_items.qty * order_items.unit_price) over orders with status 'delivered', unless the \
question says otherwise; an order's value is that sum for one order; a discounted sale is an order_items row whose unit_price \
is below products.price. Return only the columns the question asks for. \
You do not see the rows: your query runs on the live database, which holds orders for all of 2026. Always write the query \
when the tables have the columns it needs. Set cannot_answer to true, with sql empty, only when the question asks to change \
data, or needs a column these tables do not have (such as cost or profit). Explain the query in one short sentence in Vietnamese.",
        provinces = PROVINCES
            .iter()
            .map(|p| format!("'{p}'"))
            .collect::<Vec<_>>()
            .join(", "),
        segments = SEGMENTS
            .iter()
            .map(|p| format!("'{p}'"))
            .collect::<Vec<_>>()
            .join(", "),
        statuses = STATUSES
            .iter()
            .map(|p| format!("'{p}'"))
            .collect::<Vec<_>>()
            .join(", "),
    )
}

#[derive(Debug)]
pub enum Answer {
    Table {
        sql: String,
        explanation: String,
        table: Table,
        attempts: usize,
    },
    CannotAnswer(String),
    Failed {
        sql: String,
        reason: String,
    },
}

/// Asks for SQL, runs it, and gives the model one chance to fix an error.
pub fn answer(llm: &dyn Llm, db: &Connection, question: &str) -> Result<Answer, Error> {
    let system = system_prompt();
    let mut prompt = format!("Question: {question}");
    let mut last = (String::new(), String::new());
    for attempt in 1..=2 {
        let v = llm::ask_json(llm, &system, &prompt, &answer_schema())?;
        let sql = v["sql"].as_str().unwrap_or_default().trim().to_string();
        let explanation = v["explanation"].as_str().unwrap_or_default().to_string();
        if v["cannot_answer"].as_bool().unwrap_or(false) || sql.is_empty() {
            return Ok(Answer::CannotAnswer(explanation));
        }
        match run(db, &sql) {
            Ok(table) => {
                return Ok(Answer::Table {
                    sql,
                    explanation,
                    table,
                    attempts: attempt,
                });
            }
            // A refused statement is not retried: the model asked to do something it may not do.
            Err(RunError::Refused(r)) => {
                return Ok(Answer::Failed {
                    sql,
                    reason: format!("refused: {r:?}"),
                });
            }
            Err(RunError::Sqlite(e)) => {
                prompt = format!(
                    "Question: {question}\nYour previous SQL:\n{sql}\nfailed with: {e}\nWrite a corrected statement."
                );
                last = (sql, e);
            }
        }
    }
    Ok(Answer::Failed {
        sql: last.0,
        reason: last.1,
    })
}

pub struct Case {
    pub question: String,
    /// `None`: the right answer is to decline.
    pub sql: Option<String>,
}

pub fn cases() -> Vec<Case> {
    let raw: Value =
        serde_json::from_str(include_str!("../data/questions.json")).expect("questions.json");
    raw.as_array()
        .expect("array")
        .iter()
        .map(|c| Case {
            question: c["q"].as_str().unwrap_or_default().into(),
            sql: c["sql"].as_str().map(str::to_string),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    #[test]
    fn only_single_select_statements_pass_the_guard() {
        assert!(guard("SELECT COUNT(*) FROM customers;").is_ok());
        assert!(guard("WITH t AS (SELECT 1) SELECT * FROM t").is_ok());
        assert_eq!(guard("DELETE FROM orders"), Err(Refusal::NotASelect));
        assert_eq!(
            guard("SELECT 1; DROP TABLE orders"),
            Err(Refusal::SeveralStatements)
        );
        assert_eq!(guard("SELECT 1 -- hidden"), Err(Refusal::Comment));
        assert_eq!(
            guard("WITH x AS (DELETE FROM orders RETURNING *) SELECT * FROM x"),
            Err(Refusal::Forbidden("delete".into()))
        );
        // Words inside string literals are data, not commands.
        assert!(guard("SELECT COUNT(*) FROM products WHERE name = 'update giá'").is_ok());
    }

    #[test]
    fn the_connection_cannot_write_even_if_the_guard_were_bypassed() {
        let db = sample_database();
        assert!(db.execute("DELETE FROM orders", []).is_err());
        let count: i64 = db
            .query_row("SELECT COUNT(*) FROM orders", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 600);
    }

    #[test]
    fn every_reference_query_runs() {
        let db = sample_database();
        for case in cases() {
            if let Some(sql) = case.sql {
                let t = run(&db, &sql).unwrap_or_else(|e| panic!("{}: {e:?}", case.question));
                assert!(!t.rows.is_empty(), "{}", case.question);
            }
        }
    }

    #[test]
    fn results_match_in_any_row_order_and_with_extra_columns() {
        let db = sample_database();
        let want = run(
            &db,
            "SELECT province, COUNT(*) FROM customers GROUP BY province",
        )
        .unwrap();
        let got = run(
            &db,
            "SELECT COUNT(*) AS n, province, 'x' FROM customers GROUP BY province ORDER BY n DESC",
        )
        .unwrap();
        assert!(same_result(&want, &got));
        let wrong = run(
            &db,
            "SELECT province, COUNT(*) FROM customers WHERE segment = 'retail' GROUP BY province",
        )
        .unwrap();
        assert!(!same_result(&want, &wrong));
    }

    #[test]
    fn a_failing_query_gets_one_fix_and_a_refused_one_none() {
        let db = sample_database();
        let llm = Scripted::new()
            .json(json!({"sql": "SELECT COUNT(*) FROM customer", "explanation": "", "cannot_answer": false}))
            .json(json!({"sql": "SELECT COUNT(*) FROM customers", "explanation": "Đếm khách hàng.", "cannot_answer": false}))
            .json(json!({"sql": "UPDATE orders SET status = 'cancelled'", "explanation": "", "cannot_answer": false}));
        match answer(&llm, &db, "Có bao nhiêu khách hàng?").unwrap() {
            Answer::Table {
                attempts, table, ..
            } => {
                assert_eq!(attempts, 2);
                assert_eq!(table.rows[0][0], Cell::Number(48.0));
            }
            other => panic!("{other:?}"),
        }
        assert!(matches!(
            answer(&llm, &db, "Hủy hết đơn").unwrap(),
            Answer::Failed { .. }
        ));
        assert!(llm.requests()[1].user_text().contains("no such table"));
    }
}
