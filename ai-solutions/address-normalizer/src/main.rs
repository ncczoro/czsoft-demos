//! Rewrites sample addresses for today, then measures province finding on generated and
//! hand-written addresses.

use address_normalizer::{
    HARD, PROVINCES, Style, UNSEEN, day, examples, find_province, naive_province, normalize,
    province_on,
};
use czai::cli;
use std::collections::BTreeMap;
use std::time::Instant;

fn main() {
    let today = day(2026, 12, 24);
    for a in [
        "15 Lê Lợi, P.3, TP Thủ Dầu Một, Bình Dương",
        "so 45 duong tran phu, phuong 5, tp vung tau",
        "Thôn 2, xã Ea Tu, TP. Buôn Ma Thuột, Đắk Lắk",
        "88 Nguyễn Văn Linh, Quận Hải Châu, Đà Nẵng",
        "Lô C3 KCN Quế Võ, Bắc Ninh",
        "88 Nguyễn Văn Linh Q7 HCM",
    ] {
        let n = normalize(a, today);
        println!("{a}\n  → {}", n.address);
        for note in &n.notes {
            println!("    · {note}");
        }
    }
    println!();

    // Generated addresses, three seeds.
    let mut by: BTreeMap<Style, [usize; 4]> = BTreeMap::new(); // total, right, wrong, naive right
    let started = Instant::now();
    let mut n = 0;
    let mut moved = 0;
    for seed in 1..=3 {
        for e in examples(seed) {
            n += 1;
            let got = find_province(&e.address).map(|f| f.old);
            let t = by.entry(e.style).or_default();
            t[0] += 1;
            t[1] += usize::from(got == Some(e.old));
            t[2] += usize::from(got.is_some() && got != Some(e.old));
            t[3] += usize::from(naive_province(&e.address) == Some(e.old));
            moved += usize::from(province_on(e.old, today).0 != e.old);
        }
    }
    let elapsed = started.elapsed().as_secs_f64();
    let rows: Vec<Vec<String>> = by
        .iter()
        .map(|(style, [total, right, wrong, naive])| {
            vec![
                style.label().to_string(),
                total.to_string(),
                format!("{right} ({})", cli::percent(*right as f64 / *total as f64)),
                wrong.to_string(),
                format!("{naive} ({})", cli::percent(*naive as f64 / *total as f64)),
            ]
        })
        .collect();
    println!("Generated addresses for all 63 provinces, three seeds:");
    println!(
        "{}",
        cli::table(
            &[
                "Province written as",
                "Addresses",
                "Found right",
                "Found wrong",
                "Exact-name rule right"
            ],
            &rows
        )
    );
    println!(
        "{n} addresses in {:.1} ms; {moved} of them ({}) are in a province with a different name today.\n",
        elapsed * 1e3,
        cli::percent(moved as f64 / n as f64)
    );

    hand_written("Hand-written addresses", &HARD);
    hand_written("Written after the first run", &UNSEEN);
    let merged = PROVINCES.iter().filter(|(o, n)| o != n).count();
    println!("{merged} of the 63 old provinces now carry another province's name.");
}

/// Right, not found (the safe outcome: ask the customer) or a wrong province.
fn hand_written(title: &str, cases: &[(&str, Option<&str>)]) {
    let (mut right, mut missing, mut wrong) = (0, 0, 0);
    let mut rows = Vec::new();
    for (address, expected) in cases {
        let got = find_province(address).map(|f| f.old);
        let verdict = if got == *expected {
            right += 1;
            "right"
        } else if got.is_none() {
            missing += 1;
            "not found"
        } else {
            wrong += 1;
            "WRONG"
        };
        rows.push(vec![
            address.to_string(),
            expected.unwrap_or("cannot tell").to_string(),
            got.unwrap_or("none").to_string(),
            verdict.to_string(),
        ]);
    }
    println!("{}", cli::table(&[title, "Province", "Found", ""], &rows));
    println!(
        "Right {right} of {}, not found {missing}, wrong province {wrong}.\n",
        cases.len()
    );
}
