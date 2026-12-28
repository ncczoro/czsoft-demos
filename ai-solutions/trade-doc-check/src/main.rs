use czai::cli::{self, Args};
use trade_doc_check::{Paper, compare, read, shipments};

fn main() {
    let args = Args::parse();
    let llm = cli::model_or_exit();
    let eval = args.flag("--eval");
    let (mut found, mut expected, mut extra, mut fields, mut unread) = (0, 0, 0, 0, 0);
    let list = shipments();
    let one = args
        .value("--only")
        .and_then(|n| n.parse::<usize>().ok())
        .filter(|n| (1..=list.len()).contains(n));
    let picked = match one {
        Some(n) => &list[n - 1..n],
        None if eval => &list[..],
        None => &list[4..5],
    };
    for s in picked {
        println!("{}", s.name);
        if !eval {
            println!("\n{}\n{}\n{}", s.invoice, s.packing, s.lading);
        }
        let mut reads = Vec::new();
        for (paper, text) in [
            (Paper::Invoice, &s.invoice),
            (Paper::PackingList, &s.packing),
            (Paper::BillOfLading, &s.lading),
        ] {
            let r = read(llm.as_ref(), paper, text).unwrap_or_else(|e| cli::fail(e));
            fields += r.fields.len() + r.lines.len() + r.unread.len();
            unread += r.unread.len();
            reads.push(r);
        }
        let findings = compare(&reads[0], &reads[1], &reads[2]);
        for f in &findings {
            println!("  {}: {}", f.code, f.message);
        }
        if findings.is_empty() {
            println!("  the three documents agree");
        }
        let mut codes: Vec<_> = findings
            .iter()
            .map(|f| f.code)
            .filter(|c| *c != "unread")
            .collect();
        codes.dedup();
        expected += s.expected.len();
        for e in &s.expected {
            if let Some(at) = codes.iter().position(|c| c == e) {
                codes.remove(at);
                found += 1;
            } else {
                println!("  MISSED: {e}");
            }
        }
        for c in &codes {
            println!("  FALSE ALARM: {c}");
        }
        extra += codes.len();
    }
    if eval {
        println!(
            "\n{found} of {expected} planted differences found, {extra} false alarms, {} shipments; {unread} of {fields} fields left for a person; with {}",
            picked.len(),
            llm.label()
        );
    }
}
