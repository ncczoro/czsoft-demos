//! Bank reconciliation: which transfer pays which invoice.
//!
//! Each incoming transfer is scored against each open invoice: same amount, the invoice number in the
//! memo, the payer's name, and the date. A clear winner is matched; close calls go to a person. A
//! transfer that pays two invoices of the same customer at once is found by their sum. No AI model:
//! scored rules are cheaper, explainable and measurable here.

use czai::date::Date;
use czai::ml::Rng;
use czai::text;
use regex::Regex;
use std::collections::{BTreeSet, HashSet};
use std::sync::LazyLock;

static NUMBER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(?:HD|HOA DON(?: SO)?)\s*0*(\d{1,6})").expect("regex"));
static AND_NUMBER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bVA\s+(?:HD)?\s*0*(\d{1,6})").expect("regex"));

#[derive(Clone, Debug)]
pub struct Invoice {
    pub number: String,
    pub customer: String,
    pub amount: i64,
    pub date: Date,
}

#[derive(Clone, Debug)]
pub struct Transfer {
    pub id: usize,
    pub date: Date,
    pub amount: i64,
    pub payer: String,
    pub memo: String,
}

/// The decision for one transfer.
#[derive(Clone, Debug, PartialEq)]
pub enum Decision {
    Matched(Vec<String>, f64),
    Review(Vec<String>),
    NoInvoice,
}

const CUSTOMERS: [&str; 12] = [
    "Công ty TNHH Mẫu An Phát",
    "Công ty CP Mẫu Bình Minh",
    "Công ty TNHH Mẫu Cát Tường",
    "Công ty TNHH Mẫu Đại Lộc",
    "Công ty CP Mẫu Hưng Thịnh",
    "Công ty TNHH Mẫu Kim Ngân",
    "Công ty TNHH Mẫu Long Hải",
    "Công ty CP Mẫu Minh Khang",
    "Công ty TNHH Mẫu Phú Quý",
    "Công ty TNHH Mẫu Sao Việt",
    "Công ty CP Mẫu Tân Tiến",
    "Công ty TNHH Mẫu Thành Công",
];

/// What the generator knows: which invoices each transfer really paid.
pub struct Generated {
    pub invoices: Vec<Invoice>,
    pub transfers: Vec<Transfer>,
    pub truth: Vec<BTreeSet<String>>,
}

fn bank_name(customer: &str) -> String {
    // Banks print names in capitals without accents, often abbreviated.
    text::fold(customer)
        .to_uppercase()
        .replace("CONG TY TNHH", "CTY TNHH")
        .replace("CONG TY CP", "CTY CP")
}

/// A month of invoices and transfers with the messy memos banks really show.
pub fn generate(seed: u64) -> Generated {
    let mut rng = Rng::new(seed);
    let start = Date::new(2026, 11, 1).expect("date");
    let mut invoices: Vec<Invoice> = (0..60)
        .map(|i| Invoice {
            number: format!("HD{:04}", 101 + i),
            customer: rng.pick(&CUSTOMERS).to_string(),
            amount: rng.range(8, 400) * 50_000 + rng.range(0, 20) * 1_000,
            date: start.add_days(rng.range(0, 25)),
        })
        .collect();
    // Two invoices with the same amount for different customers: the memo or name must decide.
    invoices[7].amount = invoices[3].amount;
    let mut transfers = Vec::new();
    let mut truth = Vec::new();
    let mut paid: HashSet<usize> = HashSet::new();
    let mut push = |date: Date,
                    amount: i64,
                    payer: String,
                    memo: String,
                    inv: BTreeSet<String>,
                    transfers: &mut Vec<Transfer>| {
        transfers.push(Transfer {
            id: transfers.len(),
            date,
            amount,
            payer,
            memo,
        });
        truth.push(inv);
    };
    for i in 0..invoices.len() {
        if paid.contains(&i) || rng.chance(0.12) {
            continue; // still unpaid
        }
        let inv = invoices[i].clone();
        let date = inv.date.add_days(rng.range(1, 20));
        let payer = bank_name(&inv.customer);
        let digits = inv
            .number
            .trim_start_matches("HD")
            .trim_start_matches('0')
            .to_string();
        let roll = rng.f64();
        if roll < 0.10 {
            // Pays this and another open invoice of the same customer in one transfer.
            if let Some(j) = (i + 1..invoices.len())
                .find(|&j| !paid.contains(&j) && invoices[j].customer == inv.customer)
            {
                paid.insert(j);
                let other = invoices[j].clone();
                let memo = format!("{payer} TT HD {} VA {}", inv.number, other.number);
                push(
                    date,
                    inv.amount + other.amount,
                    payer,
                    memo,
                    [inv.number.clone(), other.number].into(),
                    &mut transfers,
                );
                paid.insert(i);
                continue;
            }
        }
        let mut payer = payer;
        let (amount, memo) = if roll < 0.45 {
            (inv.amount, format!("{payer} CK THANH TOAN {}", inv.number))
        } else if roll < 0.57 {
            (inv.amount, format!("TT HOA DON SO {digits}"))
        } else if roll < 0.69 {
            (inv.amount, format!("{payer} CHUYEN TIEN HANG THANG 11"))
        } else if roll < 0.79 {
            // The bank fee came out of the transfer.
            (
                inv.amount - 11_000,
                format!(
                    "MBVCB.{}.{payer} TT {}",
                    rng.range(100_000, 999_999),
                    inv.number
                ),
            )
        } else if roll < 0.87 {
            // The owner pays from a personal account and writes nothing useful.
            payer = rng
                .pick(&[
                    "NGUYEN VAN AN",
                    "TRAN THI BICH",
                    "LE MINH TUAN",
                    "PHAM THU HA",
                ])
                .to_string();
            (inv.amount, "CK TIEN HANG".to_string())
        } else if roll < 0.94 {
            // The customer mistypes the invoice number (two digits swapped).
            let n = inv.number.clone();
            let swapped = format!("{}{}{}", &n[..4], &n[5..6], &n[4..5]);
            (inv.amount, format!("{payer} TT {swapped}"))
        } else {
            // Half now, half later.
            (inv.amount / 2, format!("{payer} TT 50% {}", inv.number))
        };
        paid.insert(i);
        push(
            date,
            amount,
            payer,
            memo,
            [inv.number].into(),
            &mut transfers,
        );
    }
    // Credits that are not customer payments.
    for k in 0..4 {
        push(
            start.add_days(28),
            rng.range(10, 90) * 1_000 + k,
            "NGAN HANG".into(),
            "LAI TIEN GUI THANG 11".into(),
            BTreeSet::new(),
            &mut transfers,
        );
    }
    Generated {
        invoices,
        transfers,
        truth,
    }
}

fn name_words(s: &str) -> HashSet<String> {
    const SKIP: [&str; 9] = [
        "cong", "ty", "cty", "tnhh", "cp", "mau", "tt", "ck", "chuyen",
    ];
    text::words(s)
        .into_iter()
        .filter(|w| !SKIP.contains(&w.as_str()) && !w.chars().all(|c| c.is_ascii_digit()))
        .collect()
}

/// Score one transfer against one invoice, with the reasons.
pub fn score(t: &Transfer, inv: &Invoice, number_in_memo: bool) -> f64 {
    let mut s = 0.0;
    if t.amount == inv.amount {
        s += 3.0;
    } else if inv.amount > t.amount && inv.amount - t.amount <= 22_000 {
        s += 1.5; // bank fee deducted
    }
    if number_in_memo {
        s += 3.0;
    }
    // Share of the customer's distinctive name words found in the payer name or memo.
    let customer = name_words(&inv.customer);
    let seen = name_words(&format!("{} {}", t.payer, t.memo));
    let overlap = customer.intersection(&seen).count() as f64 / customer.len().max(1) as f64;
    if overlap >= 0.5 {
        s += 1.5 * overlap;
    }
    if t.date < inv.date {
        s -= 2.0;
    }
    s
}

pub const AUTO_MATCH: f64 = 4.0;

/// Paid in full, or in full less a bank fee. A partial payment always goes to a person.
pub fn amount_fits(t: &Transfer, inv: &Invoice) -> bool {
    t.amount == inv.amount || (inv.amount > t.amount && inv.amount - t.amount <= 22_000)
}

/// Invoice numbers written in a memo: "HD0123", "HD 123", "HOA DON SO 123".
pub fn numbers_in_memo(memo: &str) -> HashSet<u64> {
    let mut out: HashSet<u64> = NUMBER
        .captures_iter(memo)
        .filter_map(|c| c[1].parse().ok())
        .collect();
    // "HD 0123 VA 0124": numbers after a listed one.
    out.extend(
        AND_NUMBER
            .captures_iter(memo)
            .filter_map(|c| c[1].parse::<u64>().ok()),
    );
    out
}

fn invoice_no(inv: &Invoice) -> u64 {
    inv.number.trim_start_matches("HD").parse().unwrap_or(0)
}

/// Decide every transfer, one at a time, best evidence first.
pub fn reconcile(invoices: &[Invoice], transfers: &[Transfer]) -> Vec<Decision> {
    let mut open: Vec<bool> = vec![true; invoices.len()];
    let mut decisions = vec![Decision::NoInvoice; transfers.len()];
    // Transfers whose memo names invoices first: they carry the strongest evidence.
    let mut order: Vec<usize> = (0..transfers.len()).collect();
    order.sort_by_key(|&k| numbers_in_memo(&transfers[k].memo).is_empty());
    for k in order {
        let t = &transfers[k];
        let named = numbers_in_memo(&t.memo);
        // Several invoices named, and their sum is the amount: one transfer for several invoices.
        if named.len() > 1 {
            let idx: Vec<usize> = (0..invoices.len())
                .filter(|&i| open[i] && named.contains(&invoice_no(&invoices[i])))
                .collect();
            if idx.len() == named.len()
                && idx.iter().map(|&i| invoices[i].amount).sum::<i64>() == t.amount
            {
                for &i in &idx {
                    open[i] = false;
                }
                decisions[k] = Decision::Matched(
                    idx.iter().map(|&i| invoices[i].number.clone()).collect(),
                    9.0,
                );
                continue;
            }
        }
        let mut scored: Vec<(usize, f64)> = (0..invoices.len())
            .filter(|&i| open[i])
            .map(|i| {
                (
                    i,
                    score(t, &invoices[i], named.contains(&invoice_no(&invoices[i]))),
                )
            })
            .filter(|(_, s)| *s > 0.0)
            .collect();
        scored.sort_by(|a, b| b.1.total_cmp(&a.1));
        decisions[k] = match scored.as_slice() {
            [] => Decision::NoInvoice,
            [(i, s), rest @ ..]
                if *s >= AUTO_MATCH
                    && amount_fits(t, &invoices[*i])
                    && rest.first().is_none_or(|(_, next)| s - next >= 1.0) =>
            {
                open[*i] = false;
                Decision::Matched(vec![invoices[*i].number.clone()], *s)
            }
            [(_, s), ..] if *s < 2.0 => Decision::NoInvoice,
            candidates => Decision::Review(
                candidates
                    .iter()
                    .take(3)
                    .map(|(i, _)| invoices[*i].number.clone())
                    .collect(),
            ),
        };
    }
    decisions
}

/// Share of automatic matches that were right, and share of payments matched automatically.
pub struct Score {
    pub auto_matched: usize,
    pub correct: usize,
    pub payments: usize,
    pub review: usize,
    pub false_alarms: usize,
}

pub fn evaluate(g: &Generated, decisions: &[Decision]) -> Score {
    let mut s = Score {
        auto_matched: 0,
        correct: 0,
        payments: g.truth.iter().filter(|t| !t.is_empty()).count(),
        review: 0,
        false_alarms: 0,
    };
    for (d, truth) in decisions.iter().zip(&g.truth) {
        match d {
            Decision::Matched(numbers, _) => {
                s.auto_matched += 1;
                let set: BTreeSet<String> = numbers.iter().cloned().collect();
                if &set == truth {
                    s.correct += 1;
                } else if truth.is_empty() {
                    s.false_alarms += 1;
                }
            }
            Decision::Review(_) => s.review += 1,
            Decision::NoInvoice => {}
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inv(number: &str, customer: &str, amount: i64) -> Invoice {
        Invoice {
            number: number.into(),
            customer: customer.into(),
            amount,
            date: Date::new(2026, 11, 5).unwrap(),
        }
    }

    fn transfer(amount: i64, payer: &str, memo: &str) -> Transfer {
        Transfer {
            id: 0,
            date: Date::new(2026, 11, 20).unwrap(),
            amount,
            payer: payer.into(),
            memo: memo.into(),
        }
    }

    #[test]
    fn reads_invoice_numbers_from_memos() {
        assert_eq!(
            numbers_in_memo("CTY TNHH MAU AN PHAT CK THANH TOAN HD0123"),
            [123].into()
        );
        assert_eq!(numbers_in_memo("TT HOA DON SO 45"), [45].into());
        assert_eq!(numbers_in_memo("TT HD HD0101 VA HD0102"), [101, 102].into());
        assert!(numbers_in_memo("LAI TIEN GUI").is_empty());
    }

    #[test]
    fn the_memo_decides_between_equal_amounts() {
        let invoices = [
            inv("HD0001", "Công ty TNHH Mẫu An Phát", 1_000_000),
            inv("HD0002", "Công ty CP Mẫu Bình Minh", 1_000_000),
        ];
        let d = reconcile(&invoices, &[transfer(1_000_000, "X", "TT HOA DON SO 2")]);
        assert_eq!(d[0], Decision::Matched(vec!["HD0002".into()], 6.0));
    }

    #[test]
    fn equal_amounts_without_a_clue_go_to_a_person() {
        let invoices = [
            inv("HD0001", "Công ty TNHH Mẫu An Phát", 1_000_000),
            inv("HD0002", "Công ty CP Mẫu Bình Minh", 1_000_000),
        ];
        let d = reconcile(
            &invoices,
            &[transfer(1_000_000, "NGUYEN VAN A", "CHUYEN TIEN")],
        );
        assert!(matches!(d[0], Decision::Review(_)));
    }

    #[test]
    fn one_transfer_can_pay_two_invoices() {
        let invoices = [
            inv("HD0101", "Công ty TNHH Mẫu An Phát", 400_000),
            inv("HD0102", "Công ty TNHH Mẫu An Phát", 600_000),
        ];
        let d = reconcile(
            &invoices,
            &[transfer(
                1_000_000,
                "CTY TNHH MAU AN PHAT",
                "TT HD HD0101 VA HD0102",
            )],
        );
        assert_eq!(
            d[0],
            Decision::Matched(vec!["HD0101".into(), "HD0102".into()], 9.0)
        );
    }

    #[test]
    fn a_partial_payment_goes_to_a_person() {
        let invoices = [inv("HD0001", "Công ty TNHH Mẫu An Phát", 1_000_000)];
        let d = reconcile(
            &invoices,
            &[transfer(500_000, "CTY TNHH MAU AN PHAT", "TT 50% HD0001")],
        );
        assert!(matches!(d[0], Decision::Review(_)));
    }

    #[test]
    fn a_mistyped_number_loses_to_amount_and_name() {
        let invoices = [
            inv("HD0125", "Công ty TNHH Mẫu An Phát", 1_250_000),
            inv("HD0152", "Công ty CP Mẫu Bình Minh", 3_400_000),
        ];
        let d = reconcile(
            &invoices,
            &[transfer(1_250_000, "CTY TNHH MAU AN PHAT", "TT HD0152")],
        );
        assert_eq!(d[0], Decision::Matched(vec!["HD0125".into()], 4.5));
    }

    #[test]
    fn interest_is_not_a_payment() {
        let invoices = [inv("HD0001", "Công ty TNHH Mẫu An Phát", 1_000_000)];
        assert_eq!(
            reconcile(
                &invoices,
                &[transfer(35_001, "NGAN HANG", "LAI TIEN GUI THANG 11")]
            ),
            vec![Decision::NoInvoice]
        );
    }

    #[test]
    fn measured_on_generated_months() {
        let (mut auto, mut correct, mut payments) = (0, 0, 0);
        for seed in 1..=5 {
            let g = generate(seed);
            let s = evaluate(&g, &reconcile(&g.invoices, &g.transfers));
            assert_eq!(s.false_alarms, 0);
            (auto, correct, payments) = (
                auto + s.auto_matched,
                correct + s.correct,
                payments + s.payments,
            );
        }
        assert!(
            correct as f64 / auto as f64 >= 0.98,
            "precision {correct}/{auto}"
        );
        assert!(
            correct as f64 / payments as f64 >= 0.75,
            "recall {correct}/{payments}"
        );
    }
}
