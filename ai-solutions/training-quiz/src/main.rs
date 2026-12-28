use czai::cli::{self, Args};
use czai::llm::{self, Llm};
use czai::ml::Rng;
use std::collections::BTreeMap;
use std::fmt;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use training_quiz::{DOCUMENT, UNSEEN, examine, write};

/// Title and text.
type Section = (String, String);

#[derive(Default)]
struct Tally {
    kept: usize,
    unreadable: usize,
    dropped: BTreeMap<String, usize>,
}

impl fmt::Display for Tally {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let dropped: usize = self.dropped.values().sum();
        write!(
            f,
            "{} questions: {} kept, {dropped} dropped, {} not readable",
            self.kept + dropped + self.unreadable,
            self.kept,
            self.unreadable
        )?;
        for (fault, n) in &self.dropped {
            write!(f, "\n  {n} x {fault}")?;
        }
        Ok(())
    }
}

fn sections(document: &[(&str, &str)]) -> Vec<Section> {
    document
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect()
}

/// Writes and checks `each` questions about one section and returns what to print.
fn questions(
    llm: &dyn Llm,
    i: usize,
    (title, text): &Section,
    each: usize,
    tally: &mut Tally,
) -> String {
    let mut out = String::new();
    let mut asked = Vec::new();
    // Own dice for every section: it does not matter which one is finished first.
    let mut rng = Rng::new(i as u64 + 1);
    for _ in 0..each {
        let Some(q) = write(llm, i, text, &asked).unwrap_or_else(|e| cli::fail(e)) else {
            tally.unreadable += 1;
            continue;
        };
        asked.push(q.text.clone());
        let fault = examine(llm, &q, text, &mut rng).unwrap_or_else(|e| cli::fail(e));
        let wrong = q.wrong.join("\n  - ");
        out += &format!("{title}: {}\n  * {}\n  - {wrong}\n", q.text, q.right);
        out += &format!("  Proof: \"{}\"\n", q.proof);
        match fault {
            Some(fault) => {
                out += &format!("  DROPPED: {fault}\n\n");
                *tally.dropped.entry(fault.to_string()).or_default() += 1;
            }
            None => {
                out += "  kept\n\n";
                tally.kept += 1;
            }
        }
    }
    out
}

/// Two questions about every section of both documents, three sections at a time.
fn eval() {
    let names = ["used while building", "new"];
    let parts: Vec<(usize, Section)> = [&DOCUMENT, &UNSEEN]
        .iter()
        .enumerate()
        .flat_map(|(d, document)| sections(&document[..]).into_iter().map(move |s| (d, s)))
        .map(|(d, (title, text))| (d, (format!("[{}] {title}", names[d]), text)))
        .collect();
    let next = AtomicUsize::new(0);
    let tallies = Mutex::new([Tally::default(), Tally::default()]);
    std::thread::scope(|s| {
        for _ in 0..3 {
            s.spawn(|| {
                let llm = llm::from_env().expect("it worked a moment ago");
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some((d, section)) = parts.get(i) else {
                        break;
                    };
                    let mut tally = Tally::default();
                    print!("{}", questions(llm.as_ref(), i, section, 2, &mut tally));
                    let all = &mut tallies.lock().expect("no thread panicked")[*d];
                    all.kept += tally.kept;
                    all.unreadable += tally.unreadable;
                    for (fault, n) in tally.dropped {
                        *all.dropped.entry(fault).or_default() += n;
                    }
                }
            });
        }
    });
    for (name, tally) in names
        .iter()
        .zip(tallies.into_inner().expect("no thread panicked"))
    {
        println!("Document {name}: {tally}\n");
    }
}

fn main() {
    let args = Args::parse();
    let llm = cli::model_or_exit();
    let start = std::time::Instant::now();
    if args.flag("--eval") {
        eval();
    } else {
        let text = match args.positional().first() {
            // Your own text: paragraphs separated by an empty line.
            Some(f) => std::fs::read_to_string(f)
                .unwrap_or_else(|e| {
                    eprintln!("{f}: {e}");
                    std::process::exit(1);
                })
                .split("\n\n")
                .filter(|p| p.split_whitespace().count() > 15)
                .enumerate()
                .map(|(i, p)| (format!("Part {}", i + 1), p.trim().to_string()))
                .collect(),
            None => sections(&DOCUMENT[..4]),
        };
        let mut tally = Tally::default();
        for (i, section) in text.iter().enumerate() {
            print!("{}", questions(llm.as_ref(), i, section, 1, &mut tally));
        }
        println!("{tally}");
    }
    println!("{:.0} s", start.elapsed().as_secs_f64());
}
