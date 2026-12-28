use czai::cli::{self, Args};
use czai::ml::{LogReg, Rng, Scaler, auc};
use std::collections::BTreeMap;
use synthetic_data::{Cell, Generator, Ruler, Table, customers, from_csv, to_csv};

/// Numbers as they are, words as one column each.
struct Coder {
    target: usize,
    yes: Cell,
    words: BTreeMap<(usize, String), usize>,
    numbers: Vec<usize>,
}

impl Coder {
    fn new(t: &Table, target: usize) -> Coder {
        let mut words = BTreeMap::new();
        let mut numbers = Vec::new();
        for c in (0..t.names.len()).filter(|c| *c != target) {
            if matches!(t.rows[0][c], Cell::Number(_)) {
                numbers.push(c);
                continue;
            }
            for r in &t.rows {
                if let Cell::Word(w) = &r[c] {
                    let next = words.len();
                    words.entry((c, w.clone())).or_insert(next);
                }
            }
        }
        // The rarer answer is the one to predict.
        let mut count: BTreeMap<String, usize> = BTreeMap::new();
        for r in &t.rows {
            if let Cell::Word(w) = &r[target] {
                *count.entry(w.clone()).or_default() += 1;
            }
        }
        let yes = count
            .into_iter()
            .min_by_key(|(_, n)| *n)
            .map(|(w, _)| w)
            .unwrap_or_default();
        Coder {
            target,
            yes: Cell::Word(yes),
            words,
            numbers,
        }
    }

    fn code(&self, rows: &[Vec<Cell>]) -> (Vec<Vec<f64>>, Vec<bool>) {
        let x = rows
            .iter()
            .map(|r| {
                let mut v = vec![0.0; self.words.len()];
                for (c, cell) in r.iter().enumerate() {
                    if let Cell::Word(w) = cell
                        && let Some(i) = self.words.get(&(c, w.clone()))
                    {
                        v[*i] = 1.0;
                    }
                }
                v.extend(
                    self.numbers
                        .iter()
                        .map(|c| if let Cell::Number(x) = r[*c] { x } else { 0.0 }),
                );
                v
            })
            .collect();
        (x, rows.iter().map(|r| r[self.target] == self.yes).collect())
    }

    /// How well a model learned from `train` ranks real people it has never seen.
    fn use_of(&self, train: &[Vec<Cell>], test: &[Vec<Cell>]) -> f64 {
        let (x, y) = self.code(train);
        let scaler = Scaler::fit(&x);
        let model = LogReg::fit(
            &x.iter().map(|r| scaler.apply(r)).collect::<Vec<_>>(),
            &y,
            60,
            0.3,
            1e-3,
        );
        let (x, y) = self.code(test);
        auc(
            &x.iter()
                .map(|r| model.probability(&scaler.apply(r)))
                .collect::<Vec<_>>(),
            &y,
        )
    }
}

/// Every column drawn on its own: right averages, no connection between them.
fn shuffled(t: &Table, rng: &mut Rng) -> Table {
    let mut out = t.clone();
    for c in 0..t.names.len() {
        let mut order: Vec<usize> = (0..t.rows.len()).collect();
        rng.shuffle(&mut order);
        for (r, from) in out.rows.iter_mut().zip(order) {
            r[c] = t.rows[from][c].clone();
        }
    }
    out
}

/// The usual shortcut: the real rows without names, each number moved a little.
fn blurred(t: &Table, rng: &mut Rng) -> Table {
    let mut out = t.clone();
    for r in &mut out.rows {
        for c in r {
            if let Cell::Number(x) = c {
                *x *= 1.0 + rng.normal(0.0, 0.03);
            }
        }
    }
    out
}

fn eval(all: Table, target: usize) {
    let mut rng = Rng::new(1);
    let mut rows = all.rows;
    rng.shuffle(&mut rows);
    // Equal parts: people the program learns from, and people it never sees.
    let half = (rows.len() / 2).min(5_000);
    let unseen = rows.split_off(rows.len() - half);
    rows.truncate(half);
    let real = Table {
        names: all.names,
        rows,
    };
    let coder = Coder::new(&real, target);
    let ruler = Ruler::learn(&real);
    let start = std::time::Instant::now();
    let made = Generator::learn(&real, Some(target)).make(half, &mut rng, &|_| true);
    let seconds = start.elapsed().as_secs_f64();
    let lines: Vec<Vec<String>> = [
        ("real rows", real.clone()),
        ("made by this program", made),
        ("columns shuffled", shuffled(&real, &mut rng)),
        ("real rows, blurred by 3%", blurred(&real, &mut rng)),
    ]
    .into_iter()
    .map(|(name, t)| {
        let leak = ruler.leak(&t, &real.rows, &unseen);
        vec![
            name.into(),
            format!("{:.3}", coder.use_of(&t.rows, &unseen)),
            format!("{:.1}%", 100.0 * leak.closer),
            leak.same_as_seen.to_string(),
            leak.same_as_unseen.to_string(),
        ]
    })
    .collect();
    println!(
        "{} people to learn from, {} never seen, {} columns",
        real.rows.len(),
        unseen.len(),
        real.names.len()
    );
    println!(
        "{}",
        cli::table(
            &[
                "Table",
                "Use: ranks unseen people (AUC)",
                "Closer to people it knows (50% = no trace)",
                "Same as one it knows",
                "Same as one never seen"
            ],
            &lines
        )
    );
    println!("\nLearned and made in {seconds:.2} s");
}

fn main() {
    let args = Args::parse();
    let own = args.value("--data").map(|p| {
        from_csv(&std::fs::read_to_string(&p).unwrap_or_else(|e| {
            eprintln!("{p}: {e}");
            std::process::exit(1);
        }))
    });
    let table = own.unwrap_or_else(|| customers(8_000, &mut Rng::new(20)));
    let target = match args.value("--target") {
        Some(name) => table
            .names
            .iter()
            .position(|n| *n == name)
            .unwrap_or_else(|| {
                eprintln!("No column {name}");
                std::process::exit(1);
            }),
        None => table.names.len() - 1,
    };
    if args.flag("--eval") {
        return eval(table, target);
    }
    let n = args
        .value("--rows")
        .and_then(|n| n.parse().ok())
        .unwrap_or(10);
    println!(
        "{}",
        to_csv(&Generator::learn(&table, Some(target)).make(n, &mut Rng::new(3), &|_| true))
    );
}
