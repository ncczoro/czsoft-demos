//! Trains the model, restores the test sentences, and compares model orders, training text and
//! (with `--model`) a local language model.

use czai::cli::{self, Args};
use czai::llm::{Effort, ask_text, from_env};
use diacritics_restore::{DEMOS, LAWS, Model, compare, strip, test_sentences};
use std::time::Instant;

fn generated() -> String {
    let mut lines: Vec<String> = message_triage::generate(4_000, 7)
        .into_iter()
        .map(|(t, _)| t)
        .collect();
    lines.extend(pii_redactor::messages(1_000, 7).into_iter().map(|m| m.text));
    lines.join("\n")
}

/// Customer messages written for message-triage and prompt-eval.
fn customer_messages() -> Vec<String> {
    let mut out: Vec<String> = message_triage::handwritten()
        .into_iter()
        .map(|h| h.text)
        .collect();
    let extra: serde_json::Value =
        serde_json::from_str(include_str!("../../prompt-eval/data/extra.json"))
            .expect("extra.json");
    out.extend(
        extra
            .as_array()
            .expect("array")
            .iter()
            .filter_map(|m| m["text"].as_str().map(str::to_string)),
    );
    out
}

struct Tally {
    right: usize,
    total: usize,
    exact: usize,
    sentences: usize,
    unknown: usize,
}

fn evaluate(sentences: &[String], restore: impl Fn(&str) -> String, model: &Model) -> Tally {
    let mut t = Tally {
        right: 0,
        total: 0,
        exact: 0,
        sentences: 0,
        unknown: 0,
    };
    for gold in sentences {
        let typed = strip(gold);
        let out = restore(&typed);
        let (r, n) = compare(&out, gold);
        t.right += r;
        t.total += n;
        t.exact += usize::from(r == n);
        t.sentences += 1;
        t.unknown += typed
            .split(|c: char| !c.is_alphabetic())
            .filter(|w| !w.is_empty() && !model.knows(w))
            .count();
    }
    t
}

fn pct(a: usize, b: usize) -> String {
    cli::percent(a as f64 / b.max(1) as f64)
}

fn main() {
    let args = Args::parse();
    let generated = generated();
    let started = Instant::now();
    let model = Model::train([LAWS, DEMOS, generated.as_str()]);
    println!(
        "Trained on {} syllables (laws, other demos' text, generated messages) in {:.1} s.\n",
        model.syllables(),
        started.elapsed().as_secs_f64()
    );
    let tests = test_sentences();
    let customers = customer_messages();
    for gold in tests.iter().take(6).chain(customers.iter().take(4)) {
        let typed = strip(gold);
        let out = model.restore(&typed, 3);
        let (r, n) = compare(&out, gold);
        println!(
            "typed:    {typed}\nrestored: {out}{}\n",
            if r == n {
                String::new()
            } else {
                format!("   ({} of {n} right)", r)
            }
        );
    }

    let mut rows = Vec::new();
    for (name, order) in [
        ("most common form", 1),
        ("bigram + Viterbi", 2),
        ("trigram + Viterbi", 3),
    ] {
        let a = evaluate(&tests, |s| model.restore(s, order), &model);
        let b = evaluate(&customers, |s| model.restore(s, order), &model);
        rows.push(vec![
            name.to_string(),
            pct(a.right, a.total),
            format!("{} of {}", a.exact, a.sentences),
            pct(b.right, b.total),
            format!("{} of {}", b.exact, b.sentences),
        ]);
    }
    let a = evaluate(&tests, |s| s.to_string(), &model);
    let b = evaluate(&customers, |s| s.to_string(), &model);
    rows.insert(
        0,
        vec![
            "left as typed".into(),
            pct(a.right, a.total),
            format!("{} of {}", a.exact, a.sentences),
            pct(b.right, b.total),
            format!("{} of {}", b.exact, b.sentences),
        ],
    );
    println!(
        "{}",
        cli::table(
            &[
                "Method",
                "Business sentences: syllables",
                "whole sentences",
                "Customer messages: syllables",
                "whole sentences"
            ],
            &rows
        )
    );
    let a = evaluate(&tests, |s| model.restore(s, 3), &model);
    let b = evaluate(&customers, |s| model.restore(s, 3), &model);
    println!(
        "Syllables never seen in training: {} of {} in the business sentences, {} of {} in the customer messages.\n",
        a.unknown, a.total, b.unknown, b.total
    );

    // Which training text matters.
    let mut curve = Vec::new();
    for (name, texts) in [
        ("other demos + generated", vec![DEMOS, generated.as_str()]),
        ("laws only", vec![LAWS]),
        ("all", vec![LAWS, DEMOS, generated.as_str()]),
    ] {
        let m = Model::train(texts);
        let a = evaluate(&tests, |s| m.restore(s, 3), &m);
        let b = evaluate(&customers, |s| m.restore(s, 3), &m);
        curve.push(vec![
            name.to_string(),
            m.syllables().to_string(),
            pct(a.right, a.total),
            pct(b.right, b.total),
        ]);
    }
    println!(
        "{}",
        cli::table(
            &[
                "Trained on",
                "Syllables",
                "Business sentences",
                "Customer messages"
            ],
            &curve
        )
    );

    // Speed.
    let all: Vec<String> = tests.iter().chain(&customers).map(|s| strip(s)).collect();
    let started = Instant::now();
    let rounds = 50;
    for _ in 0..rounds {
        for s in &all {
            std::hint::black_box(model.restore(s, 3));
        }
    }
    let per = started.elapsed().as_secs_f64() / (rounds * all.len()) as f64;
    println!("Trigram restore: {:.2} ms per sentence.\n", per * 1e3);

    if args.flag("--model") {
        let llm = match from_env() {
            Ok(l) => l,
            Err(e) => cli::fail(e),
        };
        let system = "Thêm dấu tiếng Việt cho câu người dùng gửi. Giữ nguyên từng chữ, thứ tự và dấu câu; không sửa, không giải thích. Chỉ trả lời câu đã thêm dấu.";
        let started = Instant::now();
        let mut answers = Vec::new();
        for s in &all {
            answers.push(ask_text(llm.as_ref(), system, s, Effort::Low).unwrap_or_default());
        }
        let per = started.elapsed().as_secs_f64() / all.len() as f64;
        let golds: Vec<&String> = tests.iter().chain(&customers).collect();
        let (mut right, mut total, mut exact) = (0, 0, 0);
        for (ans, gold) in answers.iter().zip(&golds) {
            let (r, n) = compare(ans, gold);
            right += r;
            total += n;
            exact += usize::from(r == n);
        }
        let ngram = evaluate(
            &tests.iter().chain(&customers).cloned().collect::<Vec<_>>(),
            |s| model.restore(s, 3),
            &model,
        );
        println!(
            "{}: {} of syllables, {exact} of {} sentences, {per:.1} s per sentence. Trigram on the same {} sentences: {}, {} whole.",
            llm.label(),
            pct(right, total),
            golds.len(),
            golds.len(),
            pct(ngram.right, ngram.total),
            ngram.exact
        );
    }
}
