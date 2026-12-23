//! Log triage without a model (AI solution 41).
//!
//! A week of application logs is tens of thousands of lines, nearly all of them the same few dozen
//! messages with different numbers. Drain (He et al., 2017) groups lines into templates in one pass:
//! mask the obvious variables, bucket lines by length and first words, and merge a line into the
//! most similar template, replacing the words that differ with `<*>`. Counting each template per
//! hour then shows what is new today and what is far above its usual level for that hour of day.

use czai::ml::Rng;
use regex::Regex;
use std::collections::HashMap;

// ---------------------------------------------------------------------------------------------
// Drain.

pub const WILDCARD: &str = "<*>";

pub struct Drain {
    /// Minimum share of matching words for a line to join a template.
    pub similarity: f64,
    pub templates: Vec<Vec<String>>,
    pub counts: Vec<usize>,
    buckets: HashMap<(usize, String, String), Vec<usize>>,
    masks: Vec<Regex>,
}

impl Drain {
    pub fn new(similarity: f64) -> Self {
        Drain {
            similarity,
            templates: Vec::new(),
            counts: Vec::new(),
            buckets: HashMap::new(),
            masks: [
                r"^\d{1,3}(\.\d{1,3}){3}(:\d+)?$",    // IP address
                r"^[0-9a-fA-F]{8}-[0-9a-fA-F-]{27}$", // UUID
                r"^[\w.+-]+@[\w-]+\.[\w.]+$",         // email
                r"\d",                                // anything with a digit
            ]
            .iter()
            .map(|p| Regex::new(p).expect("regex"))
            .collect(),
        }
    }

    fn tokens(&self, line: &str) -> Vec<String> {
        line.split_whitespace()
            .map(|t| {
                if self.masks.iter().any(|m| m.is_match(t)) {
                    WILDCARD.to_string()
                } else {
                    t.to_string()
                }
            })
            .collect()
    }

    /// Add a line; returns the id of the template it joined or started.
    pub fn add(&mut self, line: &str) -> usize {
        let tokens = self.tokens(line);
        let first = |i: usize| tokens.get(i).cloned().unwrap_or_default();
        let key = (tokens.len(), first(0), first(1));
        let candidates = self.buckets.entry(key).or_default();
        let mut best: Option<(usize, f64)> = None;
        for &id in candidates.iter() {
            let template = &self.templates[id];
            let same = template
                .iter()
                .zip(&tokens)
                .filter(|(a, b)| a == b && a.as_str() != WILDCARD)
                .count();
            let fixed = template
                .iter()
                .filter(|t| t.as_str() != WILDCARD)
                .count()
                .max(1);
            let score = same as f64 / tokens.len().max(1) as f64;
            // Prefer the template that explains more of its fixed words.
            let score = score + 1e-6 * (same as f64 / fixed as f64);
            if best.is_none_or(|(_, s)| score > s) {
                best = Some((id, score));
            }
        }
        match best {
            Some((id, score)) if score >= self.similarity => {
                let template = &mut self.templates[id];
                for (t, token) in template.iter_mut().zip(&tokens) {
                    if t != token {
                        *t = WILDCARD.to_string();
                    }
                }
                self.counts[id] += 1;
                id
            }
            _ => {
                let id = self.templates.len();
                self.templates.push(tokens);
                self.counts.push(1);
                candidates.push(id);
                id
            }
        }
    }

    pub fn template(&self, id: usize) -> String {
        self.templates[id].join(" ")
    }
}

// ---------------------------------------------------------------------------------------------
// A synthetic week of logs.

pub const DAYS: usize = 7;
pub const HOURS: usize = DAYS * 24;

pub struct Kind {
    pub id: usize,
    pub level: &'static str,
    pub component: &'static str,
    /// `{}` marks a variable.
    pub text: &'static str,
    /// Lines per hour at the daily average.
    pub rate: f64,
}

const fn kind(
    id: usize,
    level: &'static str,
    component: &'static str,
    text: &'static str,
    rate: f64,
) -> Kind {
    Kind {
        id,
        level,
        component,
        text,
        rate,
    }
}

pub const KINDS: [Kind; 20] = [
    kind(
        0,
        "INFO",
        "[order]",
        "Order {order} created by user {user} total {amount} VND",
        120.0,
    ),
    kind(
        1,
        "INFO",
        "[order]",
        "Order {order} paid via {method}",
        100.0,
    ),
    kind(
        2,
        "INFO",
        "[auth]",
        "User {user} logged in from {ip}",
        150.0,
    ),
    kind(
        3,
        "WARN",
        "[auth]",
        "Failed login for user {user} from {ip}",
        12.0,
    ),
    kind(
        4,
        "INFO",
        "[cart]",
        "Added {qty} x {sku} to cart {cart}",
        200.0,
    ),
    kind(
        5,
        "INFO",
        "[search]",
        "Search \"{query}\" returned {n} results in {ms} ms",
        180.0,
    ),
    kind(
        6,
        "ERROR",
        "[db]",
        "Query timeout after {ms} ms on table {table}",
        3.0,
    ),
    kind(7, "WARN", "[cache]", "Cache miss for key product:{n}", 40.0),
    kind(
        8,
        "INFO",
        "[shipping]",
        "Shipment {ship} handed to carrier {carrier}",
        60.0,
    ),
    kind(
        9,
        "ERROR",
        "[shipping]",
        "Carrier {carrier} API returned HTTP {code}",
        4.0,
    ),
    kind(
        10,
        "WARN",
        "[inventory]",
        "Low stock for SKU {sku}: {n} left",
        6.0,
    ),
    kind(
        11,
        "ERROR",
        "[inventory]",
        "Inventory sync failed for SKU {sku}: HTTP 503",
        2.0,
    ),
    kind(
        12,
        "INFO",
        "[payment]",
        "Refund {refund} issued for order {order} amount {amount} VND",
        5.0,
    ),
    kind(
        13,
        "ERROR",
        "[payment]",
        "Card declined for order {order} reason={reason}",
        8.0,
    ),
    kind(14, "INFO", "[email]", "Sent {mail} email to {email}", 90.0),
    kind(
        15,
        "WARN",
        "[email]",
        "SMTP retry {n} for message {msgid}",
        3.0,
    ),
    kind(
        16,
        "ERROR",
        "[api]",
        "Unhandled exception in {endpoint}: NullReferenceException",
        1.0,
    ),
    kind(17, "INFO", "[api]", "GET {endpoint} {code} {ms}ms", 300.0),
    kind(
        18,
        "WARN",
        "[api]",
        "Rate limit exceeded for client {ip}",
        5.0,
    ),
    // Never seen before the incident on the last day.
    kind(
        19,
        "ERROR",
        "[payment]",
        "Payment gateway timeout after {ms} ms for order {order} bank={bank}",
        0.0,
    ),
];

/// Traffic by hour of day: quiet at night, a lunch peak, a bigger evening peak.
pub fn traffic(hour_of_day: usize) -> f64 {
    match hour_of_day {
        0..=5 => 0.15,
        6..=9 => 0.7,
        10..=13 => 1.4,
        14..=18 => 1.0,
        19..=22 => 3.2,
        _ => 0.8,
    }
}

/// The incidents planted on the last day: (kind, first hour, last hour, lines per hour).
pub const INCIDENTS: [(usize, usize, usize, f64); 2] = [
    (19, HOURS - 14, HOURS - 13, 80.0), // 10:00–11:59: a new error
    (11, HOURS - 10, HOURS - 9, 60.0),  // 14:00–15:59: a known error, 30 times its usual rate
];

pub struct Line {
    pub hour: usize,
    pub kind: usize,
    pub text: String,
}

fn poisson(rng: &mut Rng, lambda: f64) -> usize {
    if lambda <= 0.0 {
        return 0;
    }
    if lambda > 40.0 {
        return rng.normal(lambda, lambda.sqrt()).round().max(0.0) as usize;
    }
    let limit = (-lambda).exp();
    let (mut k, mut p) = (0, 1.0);
    loop {
        p *= rng.f64();
        if p <= limit {
            return k;
        }
        k += 1;
    }
}

fn fill(text: &str, rng: &mut Rng) -> String {
    let queries = [
        "sữa tươi",
        "nồi chiên không dầu",
        "tã",
        "máy lọc nước gia đình",
        "gạo",
        "bỉm em bé size L",
        "dầu ăn",
    ];
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let end = rest[start..].find('}').expect("closing brace") + start;
        let value = match &rest[start + 1..end] {
            "order" => format!("DH-{}", rng.range(100_000, 999_999)),
            "user" => format!("u{}", rng.range(10_000, 99_999)),
            "amount" => czai::text::group_thousands(rng.range(1, 400) * 50_000),
            "method" => rng
                .pick(&["momo", "zalopay", "card", "cod", "bank_transfer"])
                .to_string(),
            "ip" => format!(
                "10.{}.{}.{}",
                rng.range(0, 255),
                rng.range(0, 255),
                rng.range(1, 255)
            ),
            "qty" | "n" => rng.range(1, 500).to_string(),
            "sku" => format!("SP{}", rng.range(1000, 9999)),
            "cart" => format!("c-{:x}", rng.next_u64() % 0xffff_ffff),
            "query" => rng.pick(&queries).to_string(),
            "ms" => rng.range(5, 30_000).to_string(),
            "table" => rng
                .pick(&["orders", "products", "customers", "payments"])
                .to_string(),
            "ship" => format!("VD{}", rng.range(1_000_000, 9_999_999)),
            "carrier" => rng.pick(&["ghn", "ghtk", "viettelpost", "jt"]).to_string(),
            "code" => rng
                .pick(&["200", "201", "400", "404", "500", "502"])
                .to_string(),
            "refund" => format!("RF{}", rng.range(10_000, 99_999)),
            "reason" => rng
                .pick(&["insufficient_funds", "expired_card", "do_not_honor"])
                .to_string(),
            "mail" => rng
                .pick(&["order_confirmation", "password_reset", "newsletter"])
                .to_string(),
            "email" => format!("kh{}@mau.vn", rng.range(1, 99_999)),
            "msgid" => format!("<{}@mail.mau.vn>", rng.range(1, 1_000_000)),
            "endpoint" => rng
                .pick(&[
                    "/api/v1/orders",
                    "/api/v1/products",
                    "/api/v2/cart",
                    "/api/v1/checkout",
                ])
                .to_string(),
            "bank" => rng.pick(&["VCB", "TCB", "MB", "ACB", "BIDV"]).to_string(),
            other => other.to_string(),
        };
        out.push_str(&value);
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

/// A week of logs, one entry per line, in time order.
pub fn week(seed: u64) -> Vec<Line> {
    let mut rng = Rng::new(seed);
    let mut lines = Vec::new();
    for hour in 0..HOURS {
        let weekend = matches!(hour / 24, 5 | 6);
        let level = traffic(hour % 24) * if weekend { 0.85 } else { 1.0 };
        for k in &KINDS {
            let mut lambda = k.rate * level;
            for (kind, from, to, rate) in INCIDENTS {
                if kind == k.id && (from..=to).contains(&hour) {
                    lambda += rate;
                }
            }
            for _ in 0..poisson(&mut rng, lambda) {
                let text = format!("{} {} {}", k.level, k.component, fill(k.text, &mut rng));
                lines.push(Line {
                    hour,
                    kind: k.id,
                    text,
                });
            }
        }
    }
    lines
}

// ---------------------------------------------------------------------------------------------
// How well the lines were grouped.

/// Share of lines whose template holds exactly the lines of their true kind (the "grouping
/// accuracy" used to compare log parsers).
pub fn grouping_accuracy(kinds: &[usize], groups: &[usize]) -> f64 {
    let mut kind_size: HashMap<usize, usize> = HashMap::new();
    let mut group_size: HashMap<usize, usize> = HashMap::new();
    let mut pair: HashMap<(usize, usize), usize> = HashMap::new();
    for (k, g) in kinds.iter().zip(groups) {
        *kind_size.entry(*k).or_default() += 1;
        *group_size.entry(*g).or_default() += 1;
        *pair.entry((*k, *g)).or_default() += 1;
    }
    let right: usize = pair
        .iter()
        .filter(|((k, g), n)| kind_size[k] == **n && group_size[g] == **n)
        .map(|(_, n)| n)
        .sum();
    right as f64 / kinds.len().max(1) as f64
}

// ---------------------------------------------------------------------------------------------
// What is new or unusual.

#[derive(Clone, Debug, PartialEq)]
pub enum Alert {
    /// A template never seen before the last 24 hours.
    New {
        template: usize,
        hour: usize,
        count: usize,
    },
    /// Far above its usual count for this hour of day.
    Spike {
        template: usize,
        hour: usize,
        count: usize,
        usual: f64,
    },
}

impl Alert {
    pub fn template(&self) -> usize {
        match self {
            Alert::New { template, .. } | Alert::Spike { template, .. } => *template,
        }
    }
    pub fn hour(&self) -> usize {
        match self {
            Alert::New { hour, .. } | Alert::Spike { hour, .. } => *hour,
        }
    }
}

/// Lines per template per hour.
pub fn hourly(groups: &[usize], hours: &[usize], templates: usize) -> Vec<Vec<usize>> {
    let mut counts = vec![vec![0usize; HOURS]; templates];
    for (g, h) in groups.iter().zip(hours) {
        counts[*g][*h] += 1;
    }
    counts
}

/// log P(X ≥ k) for a Poisson variable with mean `lambda`.
pub fn poisson_tail_log(k: usize, lambda: f64) -> f64 {
    if k == 0 {
        return 0.0;
    }
    // Sum the terms from k upward in log space until they stop mattering.
    let log_term = |i: usize| -> f64 {
        (i as f64) * lambda.ln() - lambda - (1..=i).map(|j| (j as f64).ln()).sum::<f64>()
    };
    let first = log_term(k);
    let mut total = 0.0;
    let mut term = 0.0; // relative to `first`
    for i in k..k + 1000 {
        if i > k {
            term += lambda.ln() - (i as f64).ln();
        }
        total += term.exp();
        if term < -40.0 {
            break;
        }
    }
    first + total.ln()
}

/// The smallest count worth an alert, whatever the statistics say.
pub const MIN_COUNT: usize = 10;
/// Alert when a count this high has less than this chance at the usual rate.
pub const SPIKE_P: f64 = 1e-6;

/// Alerts for one hour: new templates, and counts very unlikely given the same hour on earlier days.
pub fn alerts_at(counts: &[Vec<usize>], hour: usize) -> Vec<Alert> {
    let mut out = Vec::new();
    let earlier_days: Vec<usize> = (1..=6)
        .filter(|d| hour >= d * 24)
        .map(|d| hour - d * 24)
        .collect();
    for (template, row) in counts.iter().enumerate() {
        let count = row[hour];
        if count < MIN_COUNT {
            continue;
        }
        let before_today = hour.saturating_sub(23);
        if row[..before_today].iter().all(|c| *c == 0) && hour >= 24 {
            // First seen within the last 24 hours. Alert once, at the first busy hour.
            if row[before_today..hour].iter().all(|c| *c < MIN_COUNT) {
                out.push(Alert::New {
                    template,
                    hour,
                    count,
                });
            }
            continue;
        }
        if earlier_days.len() < 3 {
            continue;
        }
        let same_hour: Vec<f64> = earlier_days.iter().map(|h| row[*h] as f64).collect();
        let usual = czai::stats::median(&same_hour).max(0.5);
        if poisson_tail_log(count, usual) < SPIKE_P.ln() && count as f64 > 3.0 * usual {
            out.push(Alert::Spike {
                template,
                hour,
                count,
                usual,
            });
        }
    }
    out
}

/// The simple rule many teams start with: alert when an hour has three times the template's
/// average hourly count so far.
pub fn naive_alerts_at(counts: &[Vec<usize>], hour: usize) -> Vec<usize> {
    counts
        .iter()
        .enumerate()
        .filter(|(_, row)| {
            let average = row[..hour].iter().sum::<usize>() as f64 / hour.max(1) as f64;
            row[hour] >= MIN_COUNT && row[hour] as f64 > 3.0 * average
        })
        .map(|(t, _)| t)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drain_masks_numbers_and_merges_lines_that_differ_in_variables() {
        let mut d = Drain::new(0.5);
        let a = d.add("INFO [order] Order DH-123456 paid via momo");
        let b = d.add("INFO [order] Order DH-654321 paid via zalopay");
        let c = d.add("ERROR [db] Query timeout after 3000 ms on table orders");
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert_eq!(d.template(a), "INFO [order] Order <*> paid via <*>");
        assert_eq!(d.counts[a], 2);
        // An IP, an email and a UUID are masked even without the digit rule's help.
        assert_eq!(
            d.tokens("from 10.0.0.1 kh@mau.vn").join(" "),
            "from <*> <*>"
        );
    }

    #[test]
    fn groups_a_generated_week_almost_perfectly() {
        let lines = week(1);
        let mut d = Drain::new(0.5);
        let groups: Vec<usize> = lines.iter().map(|l| d.add(&l.text)).collect();
        let kinds: Vec<usize> = lines.iter().map(|l| l.kind).collect();
        let accuracy = grouping_accuracy(&kinds, &groups);
        // Search queries of different lengths make several templates for one kind of line.
        assert!(accuracy > 0.8, "{accuracy}");
        assert!(d.templates.len() >= KINDS.len());
    }

    #[test]
    fn grouping_accuracy_rewards_only_exact_groups() {
        assert_eq!(grouping_accuracy(&[0, 0, 1, 1], &[5, 5, 6, 6]), 1.0);
        assert_eq!(grouping_accuracy(&[0, 0, 1, 1], &[5, 5, 5, 5]), 0.0);
        assert_eq!(grouping_accuracy(&[0, 0, 1, 1], &[5, 6, 7, 7]), 0.5);
    }

    #[test]
    fn poisson_tail_matches_known_values() {
        // P(X ≥ 1 | λ = 1) = 1 − e^−1.
        assert!((poisson_tail_log(1, 1.0).exp() - (1.0 - (-1.0f64).exp())).abs() < 1e-9);
        // P(X ≥ 3 | λ = 2) = 1 − e^−2 (1 + 2 + 2).
        let expected = 1.0 - (-2.0f64).exp() * 5.0;
        assert!((poisson_tail_log(3, 2.0).exp() - expected).abs() < 1e-9);
        assert!(poisson_tail_log(60, 2.0) < 1e-6f64.ln());
    }

    #[test]
    fn finds_both_incidents_and_nothing_else_on_the_last_day() {
        let lines = week(2);
        let mut d = Drain::new(0.5);
        let groups: Vec<usize> = lines.iter().map(|l| d.add(&l.text)).collect();
        let hours: Vec<usize> = lines.iter().map(|l| l.hour).collect();
        let counts = hourly(&groups, &hours, d.templates.len());
        let alerts: Vec<Alert> = (HOURS - 24..HOURS)
            .flat_map(|h| alerts_at(&counts, h))
            .collect();
        let kind_of = |t: usize| lines[groups.iter().position(|g| *g == t).unwrap()].kind;
        assert!(
            alerts
                .iter()
                .any(|a| matches!(a, Alert::New { .. }) && kind_of(a.template()) == 19)
        );
        assert!(
            alerts
                .iter()
                .any(|a| matches!(a, Alert::Spike { .. }) && kind_of(a.template()) == 11)
        );
        assert!(
            alerts
                .iter()
                .all(|a| [11, 19].contains(&kind_of(a.template()))),
            "{alerts:?}"
        );
    }
}
