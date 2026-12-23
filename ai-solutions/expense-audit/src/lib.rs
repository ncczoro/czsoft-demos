//! Expense claims checked against company policy before an accountant reads them.
//!
//! Every flag names the rule and the claims involved, so the accountant reads a reason, not a score.
//! The duplicate rule needs the same invoice or the same day: a "same vendor, same amount within 30
//! days" rule, common in expense tools, flags every daily taxi ride to the office.

use czai::date::Date;
use czai::ml::Rng;
use czai::text::format_vnd;
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Category {
    Meal,
    Taxi,
    Hotel,
    Supplies,
}

#[derive(Clone, Debug)]
pub struct Claim {
    pub id: usize,
    pub employee: usize,
    pub date: Date,
    pub category: Category,
    pub city: &'static str,
    pub amount: i64,
    pub vendor: String,
    /// E-invoice number as typed by the employee, if there is one.
    pub invoice: Option<String>,
    pub nights: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Rule {
    OverLimit,
    NoInvoice,
    Duplicate,
    InvoiceReused,
    Split,
    RoundAmounts,
}

impl Rule {
    pub const ALL: [Rule; 6] = [
        Rule::OverLimit,
        Rule::NoInvoice,
        Rule::Duplicate,
        Rule::InvoiceReused,
        Rule::Split,
        Rule::RoundAmounts,
    ];

    pub fn describe(self) -> &'static str {
        match self {
            Rule::OverLimit => "over the policy limit",
            Rule::NoInvoice => "no invoice above 200,000 đ",
            Rule::Duplicate => "claimed twice",
            Rule::InvoiceReused => "invoice used by another claim",
            Rule::Split => "split to stay under the approval limit",
            Rule::RoundAmounts => "unusually many round amounts",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Flag {
    pub rule: Rule,
    /// The claim flagged; `with` are the other claims that explain it.
    pub claim: usize,
    pub with: Vec<usize>,
    pub reason: String,
}

pub const TIER_ONE: [&str; 2] = ["Hà Nội", "TP.HCM"];
pub const CITIES: [&str; 5] = ["Hà Nội", "TP.HCM", "Đà Nẵng", "Cần Thơ", "Hải Phòng"];
pub const INVOICE_REQUIRED_ABOVE: i64 = 200_000;
pub const APPROVAL_LIMIT: i64 = 5_000_000;

pub fn limit(category: Category, city: &str) -> Option<i64> {
    let tier_one = TIER_ONE.contains(&city);
    match category {
        Category::Meal => Some(if tier_one { 300_000 } else { 200_000 }),
        Category::Hotel => Some(if tier_one { 1_200_000 } else { 800_000 }),
        _ => None,
    }
}

/// "1C26TAA-00001234", "1c26taa 1234" and "1C26TAA/0001234" are the same invoice.
pub fn invoice_key(vendor: &str, invoice: &str) -> String {
    let compact: String = invoice
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_uppercase();
    let digits_from = compact
        .rfind(|c: char| !c.is_ascii_digit())
        .map_or(0, |i| i + 1);
    let (series, number) = compact.split_at(digits_from);
    format!(
        "{}|{series}|{}",
        czai::text::fold(vendor),
        number.trim_start_matches('0')
    )
}

pub fn audit(claims: &[Claim]) -> Vec<Flag> {
    let mut flags = Vec::new();
    let flag = |rule, c: &Claim, with: Vec<usize>, reason: String| Flag {
        rule,
        claim: c.id,
        with,
        reason,
    };
    for c in claims {
        if let Some(l) = limit(c.category, c.city) {
            let allowed = l * c.nights.max(1);
            if c.amount > allowed {
                flags.push(flag(
                    Rule::OverLimit,
                    c,
                    vec![],
                    format!(
                        "{} against {} allowed in {}",
                        format_vnd(c.amount),
                        format_vnd(allowed),
                        c.city
                    ),
                ));
            }
        }
        if c.amount > INVOICE_REQUIRED_ABOVE && c.invoice.is_none() {
            flags.push(flag(
                Rule::NoInvoice,
                c,
                vec![],
                format!("{} with no invoice", format_vnd(c.amount)),
            ));
        }
    }
    // Same invoice: a duplicate when the same person claims it again, reuse when someone else does.
    let mut by_invoice: HashMap<String, Vec<&Claim>> = HashMap::new();
    for c in claims {
        if let Some(inv) = &c.invoice {
            by_invoice
                .entry(invoice_key(&c.vendor, inv))
                .or_default()
                .push(c);
        }
    }
    for group in by_invoice.values().filter(|g| g.len() > 1) {
        let first = group.iter().min_by_key(|c| (c.date, c.id)).unwrap();
        for c in group.iter().filter(|c| c.id != first.id) {
            let rule = if c.employee == first.employee {
                Rule::Duplicate
            } else {
                Rule::InvoiceReused
            };
            flags.push(flag(
                rule,
                c,
                vec![first.id],
                format!(
                    "invoice {} already on claim {}",
                    c.invoice.as_deref().unwrap_or(""),
                    first.id
                ),
            ));
        }
    }
    // Same person, vendor, amount and day without an invoice to tell them apart.
    let mut same_day: HashMap<(usize, String, i64, Date), Vec<&Claim>> = HashMap::new();
    for c in claims {
        same_day
            .entry((c.employee, czai::text::fold(&c.vendor), c.amount, c.date))
            .or_default()
            .push(c);
    }
    for group in same_day.values().filter(|g| g.len() > 1) {
        let first = group.iter().min_by_key(|c| c.id).unwrap();
        for c in group.iter().filter(|c| c.id != first.id) {
            let distinct_invoices = c.invoice.is_some()
                && first.invoice.is_some()
                && invoice_key(&c.vendor, c.invoice.as_ref().unwrap())
                    != invoice_key(&first.vendor, first.invoice.as_ref().unwrap());
            if !distinct_invoices
                && !flags
                    .iter()
                    .any(|f| f.claim == c.id && f.rule == Rule::Duplicate)
            {
                flags.push(flag(
                    Rule::Duplicate,
                    c,
                    vec![first.id],
                    format!("same vendor, amount and day as claim {}", first.id),
                ));
            }
        }
    }
    // Several claims at one vendor within two days, each under the approval limit, together over it.
    let mut by_vendor: HashMap<(usize, String), Vec<&Claim>> = HashMap::new();
    for c in claims.iter().filter(|c| c.amount < APPROVAL_LIMIT) {
        by_vendor
            .entry((c.employee, czai::text::fold(&c.vendor)))
            .or_default()
            .push(c);
    }
    for group in by_vendor.values_mut() {
        group.sort_by_key(|c| (c.date, c.id));
        let mut i = 0;
        while i < group.len() {
            let window: Vec<&Claim> = group[i..]
                .iter()
                .copied()
                .take_while(|c| group[i].date.until(c.date) <= 1)
                .collect();
            let total: i64 = window.iter().map(|c| c.amount).sum();
            if window.len() > 1 && total > APPROVAL_LIMIT {
                let ids: Vec<usize> = window.iter().map(|c| c.id).collect();
                for c in &window {
                    flags.push(flag(
                        Rule::Split,
                        c,
                        ids.clone(),
                        format!(
                            "{} claims at {} total {}, over the {} approval limit",
                            ids.len(),
                            c.vendor,
                            format_vnd(total),
                            format_vnd(APPROVAL_LIMIT)
                        ),
                    ));
                }
                i += window.len();
            } else {
                i += 1;
            }
        }
    }
    flags.extend(round_amounts(claims));
    flags
}

/// Share of an employee's meal and supply amounts that are multiples of 50,000 đ, compared with
/// colleagues. Invented amounts tend to be round.
pub fn round_share(claims: &[Claim]) -> BTreeMap<usize, (usize, f64)> {
    let mut out: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
    for c in claims
        .iter()
        .filter(|c| matches!(c.category, Category::Meal | Category::Supplies))
    {
        let e = out.entry(c.employee).or_default();
        e.0 += 1;
        e.1 += usize::from(c.amount % 50_000 == 0);
    }
    out.into_iter()
        .map(|(k, (n, round))| (k, (n, round as f64 / n as f64)))
        .collect()
}

/// Chance of at least `k` successes in `n` tries with probability `p` each.
pub fn binomial_tail(n: usize, k: usize, p: f64) -> f64 {
    let mut term = (1.0 - p).powi(n as i32); // P(X = 0)
    let mut tail = if k == 0 { term } else { 0.0 };
    for i in 1..=n {
        term *= (n - i + 1) as f64 / i as f64 * p / (1.0 - p);
        if i >= k {
            tail += term;
        }
    }
    tail.min(1.0)
}

/// Flags a person whose count of round amounts would happen by chance less than once in 10,000
/// people, given how often colleagues' amounts are round (at least 5%).
pub const ROUND_CHANCE: f64 = 1e-4;

fn round_amounts(claims: &[Claim]) -> Vec<Flag> {
    let shares = round_share(claims);
    let count = |share: f64, n: usize| (share * n as f64).round() as usize;
    let (all_n, all_round) = shares
        .values()
        .fold((0, 0), |(n, r), &(m, s)| (n + m, r + count(s, m)));
    let mut flags = Vec::new();
    for (&employee, &(n, share)) in &shares {
        let round = count(share, n);
        let others = (all_round - round) as f64 / (all_n - n).max(1) as f64;
        let expected = others.max(0.05);
        let chance = binomial_tail(n, round, expected);
        if chance < ROUND_CHANCE {
            for c in claims.iter().filter(|c| {
                c.employee == employee
                    && matches!(c.category, Category::Meal | Category::Supplies)
                    && c.amount % 50_000 == 0
            }) {
                flags.push(Flag {
                    rule: Rule::RoundAmounts,
                    claim: c.id,
                    with: vec![],
                    reason: format!(
                        "{round} of {n} amounts are round; colleagues {:.0}%; chance {chance:.0e}",
                        others * 100.0
                    ),
                });
            }
        }
    }
    flags
}

/// The rule a common expense tool uses: same person, vendor and amount within 30 days.
pub fn naive_duplicates(claims: &[Claim]) -> Vec<usize> {
    let mut out = Vec::new();
    for c in claims {
        if claims.iter().any(|o| {
            o.id < c.id
                && o.employee == c.employee
                && o.vendor == c.vendor
                && o.amount == c.amount
                && o.date.until(c.date).abs() <= 30
        }) {
            out.push(c.id);
        }
    }
    out
}

/// A quarter of claims for 20 people, with planted problems. Returns the claims and, per claim id,
/// the rule each planted problem should trigger.
pub fn generate(seed: u64) -> (Vec<Claim>, Vec<(usize, Rule)>) {
    let mut rng = Rng::new(seed);
    let start = Date::new(2026, 10, 1).unwrap();
    let mut claims: Vec<Claim> = Vec::new();
    let mut planted: Vec<(usize, Rule)> = Vec::new();
    let mut serial = 1000;
    let mut invoice = |rng: &mut Rng, series: &str| {
        serial += rng.range(1, 40);
        format!("{series}-{serial:08}")
    };
    let restaurants = ["Quán Cơm Mẫu", "Nhà hàng Mẫu Xanh", "Phở Mẫu", "Bếp Mẫu"];
    let fabricator = 13;
    for employee in 0..20 {
        let home = CITIES[employee % 2];
        let commutes = employee % 3 == 0;
        let fare = 60_000 + 1_000 * rng.range(0, 40);
        for day in 0..92 {
            let date = start.add_days(day);
            if date.is_weekend() {
                continue;
            }
            let push = |claims: &mut Vec<Claim>,
                        category,
                        city,
                        amount: i64,
                        vendor: &str,
                        invoice: Option<String>,
                        nights| {
                let id = claims.len();
                claims.push(Claim {
                    id,
                    employee,
                    date,
                    category,
                    city,
                    amount,
                    vendor: vendor.to_string(),
                    invoice,
                    nights,
                });
                id
            };
            if commutes && rng.chance(0.7) {
                let inv = invoice(&mut rng, "1C26TGR");
                push(
                    &mut claims,
                    Category::Taxi,
                    home,
                    fare,
                    "Xe Mẫu",
                    Some(inv),
                    0,
                );
            }
            if rng.chance(0.25) {
                let city = if rng.chance(0.8) {
                    home
                } else {
                    CITIES[rng.range(2, 5) as usize]
                };
                let cap = limit(Category::Meal, city).unwrap();
                let mut amount = 1_000 * rng.range(60, cap / 1_000 + 1);
                if employee == fabricator && rng.chance(0.75) {
                    amount = 50_000 * rng.range(2, cap / 50_000 + 1);
                }
                let vendor = *rng.pick(&restaurants);
                let inv = (amount > INVOICE_REQUIRED_ABOVE || rng.chance(0.5))
                    .then(|| invoice(&mut rng, "1C26TNH"));
                push(&mut claims, Category::Meal, city, amount, vendor, inv, 0);
            }
            if rng.chance(0.03) {
                let city = CITIES[rng.range(0, 5) as usize];
                let nights = rng.range(1, 4);
                let nightly = limit(Category::Hotel, city).unwrap() - 1_000 * rng.range(0, 400);
                let inv = invoice(&mut rng, "1C26TKS");
                push(
                    &mut claims,
                    Category::Hotel,
                    city,
                    nightly * nights,
                    "Khách sạn Mẫu",
                    Some(inv),
                    nights,
                );
            }
            if rng.chance(0.05) {
                let mut amount = 1_000 * rng.range(50, 3_000);
                if employee == fabricator && rng.chance(0.75) {
                    amount = 50_000 * rng.range(1, 60);
                }
                let inv = invoice(&mut rng, "1C26TVP");
                push(
                    &mut claims,
                    Category::Supplies,
                    home,
                    amount,
                    "Văn phòng phẩm Mẫu",
                    Some(inv),
                    0,
                );
            }
        }
    }
    // Planted problems.
    let honest: Vec<usize> = (0..claims.len())
        .filter(|&i| claims[i].employee != fabricator)
        .collect();
    let meals: Vec<usize> = honest
        .iter()
        .copied()
        .filter(|&i| claims[i].category == Category::Meal)
        .collect();
    while planted.len() < 15 {
        let i = *rng.pick(&meals);
        if planted.iter().any(|p| p.0 == i) {
            continue;
        }
        let cap = limit(Category::Meal, claims[i].city).unwrap();
        claims[i].amount = cap + 1_000 * rng.range(cap / 4_000, cap / 1_000);
        claims[i]
            .invoice
            .get_or_insert_with(|| format!("1C26TNH-{:08}", 900_000 + i));
        planted.push((i, Rule::OverLimit));
    }
    let mut no_invoice = 0;
    while no_invoice < 20 {
        let i = *rng.pick(&honest);
        if claims[i].amount > INVOICE_REQUIRED_ABOVE
            && claims[i].invoice.is_some()
            && !planted.iter().any(|p| p.0 == i)
            && claims[i].category != Category::Taxi
        {
            claims[i].invoice = None;
            planted.push((i, Rule::NoInvoice));
            no_invoice += 1;
        }
    }
    let with_invoice: Vec<usize> = honest
        .iter()
        .copied()
        .filter(|&i| claims[i].invoice.is_some() && !planted.iter().any(|p| p.0 == i))
        .collect();
    for k in 0..15 {
        let original = claims[*rng.pick(&with_invoice)].clone();
        let mut copy = original.clone();
        copy.id = claims.len();
        let typed = original.invoice.clone().unwrap();
        // Typed again, a little differently: lower case, spaces, leading zeros dropped.
        copy.invoice = Some(match rng.range(0, 3) {
            0 => typed.to_lowercase(),
            1 => typed.replace('-', " ").replacen("0000", "", 1),
            _ => typed,
        });
        if k < 10 {
            copy.date = original.date.add_days(rng.range(0, 20));
            planted.push((copy.id, Rule::Duplicate));
        } else {
            copy.employee = (original.employee + 1 + rng.range(0, 18) as usize) % 20;
            copy.date = original.date.add_days(rng.range(0, 10));
            planted.push((copy.id, Rule::InvoiceReused));
        }
        claims.push(copy);
    }
    for k in 0..6 {
        let employee = *rng.pick(&[1usize, 4, 7, 10, 16, 19]);
        let date = start.add_days(rng.range(0, 80));
        let parts = 2 + k % 2;
        let mut ids = Vec::new();
        for _ in 0..parts {
            let id = claims.len();
            let amount = 1_000 * rng.range(3_000, 4_900);
            let inv = format!("1C26TDT-{:08}", 700_000 + id);
            claims.push(Claim {
                id,
                employee,
                date,
                category: Category::Supplies,
                city: CITIES[employee % 2],
                amount,
                vendor: "Điện máy Mẫu".into(),
                invoice: Some(inv),
                nights: 0,
            });
            ids.push(id);
        }
        planted.extend(ids.into_iter().map(|id| (id, Rule::Split)));
    }
    for c in claims.iter().filter(|c| {
        c.employee == fabricator
            && matches!(c.category, Category::Meal | Category::Supplies)
            && c.amount % 50_000 == 0
    }) {
        planted.push((c.id, Rule::RoundAmounts));
    }
    (claims, planted)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claim(
        id: usize,
        employee: usize,
        day: i64,
        amount: i64,
        vendor: &str,
        invoice: Option<&str>,
    ) -> Claim {
        Claim {
            id,
            employee,
            date: Date::new(2026, 10, 1).unwrap().add_days(day),
            category: Category::Taxi,
            city: "Hà Nội",
            amount,
            vendor: vendor.into(),
            invoice: invoice.map(String::from),
            nights: 0,
        }
    }

    #[test]
    fn invoice_numbers_typed_differently_are_the_same() {
        assert_eq!(
            invoice_key("Xe Mẫu", "1C26TAA-00001234"),
            invoice_key("XE MAU", "1c26taa 1234")
        );
        assert_ne!(
            invoice_key("Xe Mẫu", "1C26TAA-00001234"),
            invoice_key("Xe Mẫu", "1C26TAA-00001235")
        );
    }

    #[test]
    fn daily_rides_are_not_duplicates_but_a_resubmitted_invoice_is() {
        let claims = vec![
            claim(0, 1, 0, 85_000, "Xe Mẫu", Some("1C26TGR-00000001")),
            claim(1, 1, 1, 85_000, "Xe Mẫu", Some("1C26TGR-00000002")),
            claim(2, 1, 9, 85_000, "Xe Mẫu", Some("1c26tgr 1")),
        ];
        let flags = audit(&claims);
        let dups: Vec<usize> = flags
            .iter()
            .filter(|f| f.rule == Rule::Duplicate)
            .map(|f| f.claim)
            .collect();
        assert_eq!(dups, vec![2]);
        assert_eq!(naive_duplicates(&claims), vec![1, 2]);
    }

    #[test]
    fn binomial_tail_matches_hand_values() {
        assert!((binomial_tail(2, 1, 0.5) - 0.75).abs() < 1e-12);
        assert!((binomial_tail(10, 0, 0.3) - 1.0).abs() < 1e-12);
        assert!(binomial_tail(30, 20, 0.05) < 1e-15);
    }

    #[test]
    fn finds_planted_problems_without_flagging_honest_claims() {
        let (claims, planted) = generate(7);
        let flags = audit(&claims);
        for rule in Rule::ALL {
            let truth: Vec<usize> = planted
                .iter()
                .filter(|p| p.1 == rule)
                .map(|p| p.0)
                .collect();
            let found: Vec<usize> = flags
                .iter()
                .filter(|f| f.rule == rule)
                .map(|f| f.claim)
                .collect();
            let hits = truth.iter().filter(|t| found.contains(t)).count();
            assert_eq!(
                hits,
                truth.len(),
                "{rule:?}: found {hits} of {}",
                truth.len()
            );
            let false_flags = found.iter().filter(|f| !truth.contains(f)).count();
            assert!(
                false_flags <= 2,
                "{rule:?}: {false_flags} honest claims flagged"
            );
        }
    }
}
