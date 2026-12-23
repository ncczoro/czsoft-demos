//! Checks the checker on hand-written translations with planted mistakes, then translates the
//! 20 texts three ways: a plain request, the glossary in the prompt, and the glossary with the
//! check and one retry.

use czai::cli::{self, Args};
use glossary_translate::{
    Mistake, Problem, Term, Text, check, facts, glossary, plant, terms_in, texts, translate,
    translate_plain,
};
use std::time::Instant;

fn main() {
    let args = Args::parse();
    let glossary = glossary();
    let texts = texts();
    checker(&texts, &glossary);
    if args.flag("--check-only") {
        return;
    }
    let llm = cli::model_or_exit();
    let terms: usize = texts.iter().map(|t| terms_in(&t.vi, &glossary).len()).sum();
    let numbers: usize = texts
        .iter()
        .map(|t| {
            let f = facts(&t.vi);
            f.dates.len() + f.times.len() + f.numbers.len()
        })
        .sum();
    let mut plain = Tally::default();
    let mut prompted = Tally::default();
    let mut checked = Tally::default();
    let (mut retried, mut fixed) = (0, 0);
    for t in &texts {
        println!("== {} ==\n{}\n", t.id, t.vi);
        let started = Instant::now();
        match translate_plain(llm.as_ref(), &t.vi) {
            Ok(out) => {
                plain.secs += started.elapsed().as_secs_f64();
                plain.add(&check(&t.vi, &out, &glossary));
                show("Plain request", &out, &check(&t.vi, &out, &glossary));
            }
            Err(e) => println!("model error: {e}"),
        }
        let started = Instant::now();
        match translate(llm.as_ref(), &t.vi, &glossary) {
            Ok(tr) => {
                let secs = started.elapsed().as_secs_f64();
                prompted.add(&tr.first_problems);
                checked.add(&tr.last_problems);
                checked.secs += secs;
                show("Glossary in the prompt", &tr.first, &tr.first_problems);
                if tr.retried {
                    retried += 1;
                    fixed += usize::from(tr.last_problems.is_empty());
                    show("After one retry", &tr.last, &tr.last_problems);
                }
            }
            Err(e) => println!("model error: {e}"),
        }
        println!();
    }
    let n = texts.len();
    let row = |name: &str, f: &dyn Fn(&Tally) -> String| {
        vec![name.to_string(), f(&plain), f(&prompted), f(&checked)]
    };
    let rows = vec![
        row("Texts passing every check", &|x| {
            format!("{} of {n}", x.passing)
        }),
        row("Glossary terms used", &|x| {
            format!("{} of {terms}", terms - x.terms)
        }),
        row("Numbers, dates and times kept", &|x| {
            format!("{} of {numbers}", numbers - x.missing)
        }),
        row("Numbers, dates or times added", &|x| x.added.to_string()),
        row("Numbers written the Vietnamese way", &|x| {
            x.format.to_string()
        }),
        row("Left in Vietnamese", &|x| x.untranslated.to_string()),
    ];
    println!(
        "{}",
        cli::table(
            &[
                "",
                "Plain request",
                "Glossary in the prompt",
                "Glossary, check, one retry"
            ],
            &rows
        )
    );
    println!(
        "Retried {retried} of {n}; {fixed} passed after the retry, {} go to a person.",
        n - checked.passing
    );
    println!(
        "Time per text: plain {:.1} s, glossary with check and retry {:.1} s.",
        plain.secs / n as f64,
        checked.secs / n as f64
    );
}

#[derive(Default)]
struct Tally {
    passing: usize,
    terms: usize,
    missing: usize,
    added: usize,
    format: usize,
    untranslated: usize,
    secs: f64,
}

impl Tally {
    fn add(&mut self, problems: &[Problem]) {
        self.passing += usize::from(problems.is_empty());
        for p in problems {
            match p {
                Problem::Term { .. } => self.terms += 1,
                Problem::Missing(_) => self.missing += 1,
                Problem::Added(_) => self.added += 1,
                Problem::Format(_) => self.format += 1,
                Problem::NotTranslated | Problem::Empty => self.untranslated += 1,
            }
        }
    }
}

fn show(title: &str, text: &str, problems: &[Problem]) {
    println!("{title}:\n  {text}");
    if problems.is_empty() {
        println!("  ✓ passes every check");
    }
    for p in problems {
        println!("  ✗ {}", p.describe());
    }
}

/// The checker on the hand-written translations, then with one mistake planted in each.
fn checker(texts: &[Text], glossary: &[Term]) {
    let alarms = texts
        .iter()
        .filter(|t| !check(&t.vi, &t.en, glossary).is_empty())
        .count();
    let started = Instant::now();
    let mut rows = Vec::new();
    for m in Mistake::ALL {
        let (mut planted, mut caught) = (0, 0);
        for t in texts {
            if let Some(wrong) = plant(t, m, glossary) {
                planted += 1;
                caught += usize::from(!check(&t.vi, &wrong, glossary).is_empty());
            }
        }
        rows.push(vec![
            m.label().to_string(),
            planted.to_string(),
            caught.to_string(),
        ]);
    }
    println!(
        "{}",
        cli::table(
            &["Planted in a correct translation", "Planted", "Caught"],
            &rows
        )
    );
    println!(
        "False alarms on the {} hand-written translations: {alarms}. Checking took {:.1} ms.\n",
        texts.len(),
        started.elapsed().as_secs_f64() * 1e3
    );
}
