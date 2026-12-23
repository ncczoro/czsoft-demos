//! Checks a sample chatbot answer, then measures each check on generated and hand-written cases.

use czai::cli;
use grounding_check::{HARD, Kind, POLICY, Sources, cases, naive_supported};
use std::collections::BTreeMap;
use std::time::Instant;

const QUESTION: &str = "Tôi mua tivi được 10 ngày, giờ muốn trả thì sao?";
const ANSWER: &str = "Theo chính sách, khách hàng được đổi hoặc trả sản phẩm trong vòng 14 ngày kể từ ngày nhận hàng. \
Đổi trả vì không vừa ý mất phí 10% giá trị hóa đơn. Tiền được hoàn trong 5 ngày làm việc, qua đúng phương thức bạn đã thanh toán. \
Tivi được bảo hành 24 tháng và được kỹ thuật viên đến tận nhà ở Đà Nẵng. \
Cửa hàng cũng tặng phiếu mua hàng 200.000 đồng cho lần mua sau. Cảm ơn bạn!";

fn main() {
    let mut sources = Sources::policy();
    println!("Question: {QUESTION}\n");
    for (sentence, verdict) in sources.check(ANSWER, QUESTION) {
        let mark = if verdict.flagged() { "✗" } else { "✓" };
        println!("{mark} {sentence}\n    {}", verdict.explain());
    }
    println!();

    // Generated cases: three seeds.
    let mut by_kind: BTreeMap<Kind, (usize, usize, usize)> = BTreeMap::new(); // total, checker, naive
    let mut fired: BTreeMap<(Kind, &str), usize> = BTreeMap::new();
    let mut faithful_unknown = (0, 0);
    let mut sentences = 0;
    let started = Instant::now();
    for seed in 1..=3 {
        for case in cases(&sources, seed) {
            let v = sources.check_sentence(&case.text, "");
            sentences += 1;
            let e = by_kind.entry(case.kind).or_default();
            e.0 += 1;
            e.1 += usize::from(v.flagged());
            e.2 += usize::from(!naive_supported(&case.text, POLICY));
            *fired.entry((case.kind, v.check_name())).or_default() += 1;
            if case.kind == Kind::Faithful && case.unknown_wording {
                faithful_unknown.0 += 1;
                faithful_unknown.1 += usize::from(v.flagged());
            }
        }
    }
    let elapsed = started.elapsed().as_secs_f64();
    let rows: Vec<Vec<String>> = by_kind
        .iter()
        .map(|(kind, (total, checker, naive))| {
            vec![
                kind.label().to_string(),
                total.to_string(),
                format!(
                    "{checker} ({})",
                    cli::percent(*checker as f64 / *total as f64)
                ),
                format!("{naive} ({})", cli::percent(*naive as f64 / *total as f64)),
            ]
        })
        .collect();
    println!("Generated sentences, three seeds (flagged = marked as not supported):");
    println!(
        "{}",
        cli::table(
            &[
                "Sentence",
                "Count",
                "Checker flagged",
                "Half-the-words rule flagged"
            ],
            &rows
        )
    );
    println!(
        "Faithful sentences reworded with words the checker does not know: {} of {} flagged.",
        faithful_unknown.1, faithful_unknown.0
    );
    let mut fired_rows = Vec::new();
    for kind in Kind::ALL {
        let parts: Vec<String> = fired
            .iter()
            .filter(|((k, _), _)| *k == kind)
            .map(|((_, check), n)| format!("{check} {n}"))
            .collect();
        fired_rows.push(vec![kind.label().to_string(), parts.join(", ")]);
    }
    println!(
        "{}",
        cli::table(&["Sentence", "Which check decided"], &fired_rows)
    );
    println!(
        "{sentences} sentences checked in {:.0} ms.\n",
        elapsed * 1e3
    );

    // How the word threshold trades false alarms against missed additions.
    let mut sweep = Vec::new();
    for t in [0.3, 0.4, 0.5, 0.6, 0.7] {
        sources.threshold = t;
        let (mut faithful, mut faithful_flagged, mut added, mut added_flagged) = (0, 0, 0, 0);
        for seed in 1..=3 {
            for case in cases(&sources, seed) {
                let flagged = sources.check_sentence(&case.text, "").flagged();
                match case.kind {
                    Kind::Faithful => {
                        faithful += 1;
                        faithful_flagged += usize::from(flagged);
                    }
                    Kind::Added => {
                        added += 1;
                        added_flagged += usize::from(flagged);
                    }
                    _ => {}
                }
            }
        }
        sweep.push(vec![
            format!("{t:.1}"),
            format!("{faithful_flagged} of {faithful}"),
            format!("{added_flagged} of {added}"),
        ]);
    }
    sources.threshold = grounding_check::THRESHOLD;
    println!(
        "{}",
        cli::table(
            &[
                "Word threshold",
                "Faithful flagged (false alarms)",
                "Added promises flagged"
            ],
            &sweep
        )
    );

    // Hand-written cases.
    let mut right = 0;
    let mut hard = Vec::new();
    for (question, sentence, supported) in HARD {
        let v = sources.check_sentence(sentence, question);
        let ok = v.flagged() != supported;
        right += usize::from(ok);
        hard.push(vec![
            sentence.to_string(),
            if supported {
                "supported"
            } else {
                "not supported"
            }
            .to_string(),
            v.explain(),
            if ok { "right" } else { "wrong" }.to_string(),
        ]);
    }
    println!(
        "{}",
        cli::table(
            &[
                "Hand-written sentence",
                "A careful reader says",
                "Checker",
                ""
            ],
            &hard
        )
    );
    println!("Hand-written cases right: {right} of {}.", HARD.len());
}
