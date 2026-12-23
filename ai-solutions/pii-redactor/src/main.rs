use czai::cli::{self, Args};
use pii_redactor::{
    HARD, Recognisers, contains_words, messages, naive_redact, redact, restore, tally,
};

fn main() {
    let args = Args::parse();
    let n = args
        .value("--messages")
        .and_then(|s| s.parse().ok())
        .unwrap_or(600);
    let r = Recognisers::new();
    let msgs = messages(n, 2026);
    let started = std::time::Instant::now();
    let redacted: Vec<_> = msgs.iter().map(|m| redact(&r, &m.text)).collect();
    let elapsed = started.elapsed();
    for (m, red) in msgs.iter().zip(&redacted).take(3) {
        println!("IN:  {}", m.text.replace('\n', " | "));
        println!("OUT: {}\n", red.text.replace('\n', " | "));
    }
    let answer =
        "Đã gửi email xin lỗi tới [NAME_1] và hoàn tiền vào [BANK_1]; gọi [PHONE_2] nếu cần.";
    let (back, unknown) = restore(answer, &redacted[0].table);
    println!(
        "Model answer: {answer}\nRestored:     {back}\nNot in the table (left for a person): {unknown:?}\n"
    );

    let t = tally(
        &msgs,
        &redacted.iter().map(|r| r.text.clone()).collect::<Vec<_>>(),
    );
    let naive = tally(
        &msgs,
        &msgs
            .iter()
            .map(|m| naive_redact(&m.text))
            .collect::<Vec<_>>(),
    );
    let mut rows = Vec::new();
    for (kind, (hidden, planted)) in &t.by_kind {
        let (naive_hidden, _) = naive.by_kind[kind];
        rows.push(vec![
            format!("{kind:?}"),
            format!("{hidden} of {planted}"),
            format!("{naive_hidden} of {planted}"),
        ]);
    }
    rows.push(vec![
        "look-alikes kept".into(),
        format!("{} of {}", t.kept, t.keep_total),
        format!("{} of {}", naive.kept, naive.keep_total),
    ]);
    println!(
        "{}",
        cli::table(
            &["Personal data hidden", "Recognisers", "9+ digits rule"],
            &rows
        )
    );
    println!(
        "{} messages in {:.0} ms.\n",
        msgs.len(),
        elapsed.as_secs_f64() * 1000.0
    );
    println!("Hand-written hard cases:");
    let (mut hidden, mut planted, mut kept, mut keep) = (0, 0, 0, 0);
    for (text, personal, look_alikes) in HARD {
        let out = redact(&r, text).text;
        let missed: Vec<&str> = personal
            .iter()
            .copied()
            .filter(|v| contains_words(&out, v))
            .collect();
        let lost: Vec<&str> = look_alikes
            .iter()
            .copied()
            .filter(|v| !contains_words(&out, v))
            .collect();
        planted += personal.len();
        hidden += personal.len() - missed.len();
        keep += look_alikes.len();
        kept += look_alikes.len() - lost.len();
        println!("  {out}");
        if !missed.is_empty() {
            println!("    missed: {missed:?}");
        }
        if !lost.is_empty() {
            println!("    hidden by mistake: {lost:?}");
        }
    }
    println!("Hard cases: {hidden} of {planted} hidden; {kept} of {keep} look-alikes kept.");
}
