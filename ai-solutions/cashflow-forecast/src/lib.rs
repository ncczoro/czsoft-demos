//! A 13-week cash forecast that knows how each customer really pays, and gives a range.
//!
//! Spreadsheets assume invoices are paid on the due date. Customers do not: some pay early, some
//! late, some only on their monthly payment run, and most pay slower around Tết. This forecast draws
//! each open and expected invoice's payment date from that customer's own recent history (from last
//! year's Tết window for invoices due around Tết), 2,000 times, and reports the 10th, 50th and 90th
//! percentile of cash at each week's end.

use czai::date::Date;
use czai::ml::Rng;
use czai::stats;
use std::collections::BTreeMap;

pub const TET: [&str; 3] = ["2025-01-29", "2026-02-17", "2027-02-06"];

pub fn tet_days() -> Vec<i64> {
    TET.iter().map(|d| Date::parse(d).unwrap().days()).collect()
}

/// Days of an invoice's due date relative to the nearest Tết, if within three weeks before to one
/// week after.
pub fn tet_window(due: i64) -> Option<i64> {
    tet_days()
        .into_iter()
        .map(|t| due - t)
        .find(|d| (-21..=7).contains(d))
}

#[derive(Clone, Debug)]
pub enum Habit {
    /// Pays `mean` days after the due date (negative: early), give or take `sd`, getting `drift`
    /// days later each year.
    Delay { mean: f64, sd: f64, drift: f64 },
    /// Pays everything due by the 25th on the 25th, sometimes a month later.
    MonthlyRun,
}

pub struct Customer {
    pub name: &'static str,
    pub weekly_sales: f64,
    pub habit: Habit,
}

pub fn customers() -> Vec<Customer> {
    let d = |mean, sd, drift| Habit::Delay { mean, sd, drift };
    vec![
        Customer {
            name: "Công ty Mẫu An",
            weekly_sales: 420e6,
            habit: d(-4.0, 2.0, 0.0),
        },
        Customer {
            name: "Công ty Mẫu Bình",
            weekly_sales: 380e6,
            habit: d(2.0, 3.0, 0.0),
        },
        Customer {
            name: "Công ty Mẫu Châu",
            weekly_sales: 300e6,
            habit: d(18.0, 9.0, 0.0),
        },
        Customer {
            name: "Công ty Mẫu Dũng",
            weekly_sales: 260e6,
            habit: d(5.0, 4.0, 15.0),
        },
        Customer {
            name: "Tập đoàn Mẫu Đông",
            weekly_sales: 650e6,
            habit: Habit::MonthlyRun,
        },
        Customer {
            name: "Công ty Mẫu Giang",
            weekly_sales: 150e6,
            habit: d(30.0, 15.0, 0.0),
        },
        Customer {
            name: "Công ty Mẫu Hà",
            weekly_sales: 210e6,
            habit: d(0.0, 1.0, 0.0),
        },
        Customer {
            name: "Công ty Mẫu Khánh",
            weekly_sales: 180e6,
            habit: d(10.0, 6.0, 0.0),
        },
    ]
}

#[derive(Clone, Debug)]
pub struct Invoice {
    pub customer: usize,
    pub issued: i64,
    pub due: i64,
    pub amount: f64,
    pub paid: i64,
}

pub const TERMS: i64 = 30;
pub const PAYROLL: f64 = 3_400e6;
pub const RENT: f64 = 450e6;
/// Purchases are this share of sales, paid 30 days after the sale.
pub const COST_SHARE: f64 = 0.62;
pub const VAT_SHARE: f64 = 0.03;

/// When a customer pays an invoice. Invoices due around Tết are paid 6–14 days later than usual.
fn pay_day(habit: &Habit, due: i64, start: i64, rng: &mut Rng) -> i64 {
    let tet_slowdown = if tet_window(due).is_some() {
        rng.range(6, 15)
    } else {
        0
    };
    let day = match habit {
        Habit::Delay { mean, sd, drift } => {
            let years = (due - start) as f64 / 365.0;
            due + rng.normal(mean + drift * years, *sd).round() as i64
        }
        Habit::MonthlyRun => {
            let d = Date::from_days(due);
            let mut run = Date::new(d.year, d.month, 25).unwrap().days();
            if run < due {
                run = Date::from_days(run + 10).days();
                let n = Date::from_days(run);
                run = Date::new(n.year, n.month, 25).unwrap().days();
            }
            if rng.chance(0.2) {
                let n = Date::from_days(run + 20);
                run = Date::new(n.year, n.month, 25).unwrap().days();
            }
            run
        }
    };
    day + tet_slowdown
}

/// Two years of history and the months after it, as they "really" happened.
pub fn simulate(seed: u64) -> (Vec<Invoice>, i64, i64) {
    let mut rng = Rng::new(seed);
    let start = Date::parse("2025-01-06").unwrap().days(); // a Monday
    let end = Date::parse("2027-06-30").unwrap().days();
    let mut invoices = Vec::new();
    for (i, c) in customers().iter().enumerate() {
        let mut day = start;
        while day < end {
            let amount = c.weekly_sales * rng.normal(0.0, 0.3).exp();
            let due = day + TERMS;
            invoices.push(Invoice {
                customer: i,
                issued: day,
                due,
                amount,
                paid: pay_day(&c.habit, due, start, &mut rng),
            });
            day += 7;
        }
    }
    (invoices, start, end)
}

/// Money going out, known in advance: payroll on the 5th, rent on the 1st, VAT on the 20th,
/// suppliers 30 days after each sale, a 13th-month bonus a week before Tết.
pub fn outflows(
    invoices: &[Invoice],
    from: i64,
    to: i64,
    expected_sales: &BTreeMap<i64, f64>,
) -> BTreeMap<i64, f64> {
    let mut out: BTreeMap<i64, f64> = BTreeMap::new();
    for day in from..to {
        let d = Date::from_days(day);
        let mut amount = 0.0;
        if d.day == 5 {
            amount += PAYROLL;
        }
        if d.day == 1 {
            amount += RENT;
        }
        if d.day == 20 {
            let last_month: f64 = invoices
                .iter()
                .filter(|i| {
                    i.issued < from
                        && Date::from_days(i.issued).month == Date::from_days(day - 25).month
                        && (day - i.issued) < 70
                })
                .map(|i| i.amount)
                .sum::<f64>()
                + expected_sales
                    .iter()
                    .filter(|(k, _)| {
                        Date::from_days(**k).month == Date::from_days(day - 25).month
                            && (day - **k) < 70
                    })
                    .map(|(_, v)| v)
                    .sum::<f64>();
            amount += VAT_SHARE * last_month;
        }
        if tet_days().contains(&(day + 7)) {
            amount += PAYROLL;
        }
        if amount > 0.0 {
            *out.entry(day).or_default() += amount;
        }
    }
    for i in invoices.iter().filter(|i| i.issued < from) {
        let pay = i.issued + TERMS;
        if pay >= from && pay < to {
            *out.entry(pay).or_default() += COST_SHARE * i.amount;
        }
    }
    for (&day, &amount) in expected_sales {
        let pay = day + TERMS;
        if pay < to {
            *out.entry(pay).or_default() += COST_SHARE * amount;
        }
    }
    out
}

pub struct Forecast {
    /// Week-end days, and cash at each: 10th, 50th, 90th percentile.
    pub weeks: Vec<(i64, [f64; 3])>,
    /// The spreadsheet answer: every invoice paid on its due date, overdue ones at once.
    pub on_due_date: Vec<f64>,
}

pub const RUNS: usize = 2_000;
pub const WEEKS: usize = 13;

/// Forecast from `cut` (exclusive of anything that happens on or after it), starting with `cash`.
pub fn forecast(invoices: &[Invoice], cut: i64, cash: f64, seed: u64) -> Forecast {
    let custs = customers();
    let mut rng = Rng::new(seed);
    let to = cut + 7 * WEEKS as i64;
    // What we know at the cut: paid invoices (with their delays), open invoices, and recent sales.
    let known: Vec<&Invoice> = invoices.iter().filter(|i| i.issued < cut).collect();
    let mut delays: Vec<Vec<i64>> = vec![Vec::new(); custs.len()];
    let mut tet_delays: Vec<Vec<i64>> = vec![Vec::new(); custs.len()];
    for i in known.iter().filter(|i| i.paid < cut) {
        if cut - i.due <= 180 {
            delays[i.customer].push(i.paid - i.due);
        }
        if tet_window(i.due).is_some() && cut - i.due <= 400 {
            tet_delays[i.customer].push(i.paid - i.due);
        }
    }
    let open: Vec<&Invoice> = known.iter().copied().filter(|i| i.paid >= cut).collect();
    // Expected new invoices: each customer's average over the last 26 weeks, every Monday, varying
    // as much as their invoices did.
    let mut expected: Vec<(usize, i64, f64)> = Vec::new();
    let mut spread = vec![0.0; custs.len()];
    let mut expected_sales: BTreeMap<i64, f64> = BTreeMap::new();
    #[allow(clippy::needless_range_loop)] // `c` is the customer id, matched against invoices
    for c in 0..custs.len() {
        let recent: Vec<f64> = known
            .iter()
            .filter(|i| i.customer == c && cut - i.issued <= 182)
            .map(|i| i.amount)
            .collect();
        let weekly = stats::mean(&recent);
        let logs: Vec<f64> = recent.iter().map(|a| a.ln()).collect();
        spread[c] = stats::std_dev(&logs);
        let mut day = cut + (7 - Date::from_days(cut).weekday() as i64) % 7;
        while day < to {
            expected.push((c, day, weekly));
            *expected_sales.entry(day).or_default() += weekly;
            day += 7;
        }
    }
    let out = outflows(invoices, cut, to, &expected_sales);
    let week_ends: Vec<i64> = (1..=WEEKS as i64).map(|w| cut + 7 * w - 1).collect();
    let cash_path = |inflows: &BTreeMap<i64, f64>| -> Vec<f64> {
        week_ends
            .iter()
            .map(|&end| {
                cash + inflows.range(cut..=end).map(|(_, v)| v).sum::<f64>()
                    - out.range(cut..=end).map(|(_, v)| v).sum::<f64>()
            })
            .collect()
    };
    let mut paths: Vec<Vec<f64>> = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        let mut inflows: BTreeMap<i64, f64> = BTreeMap::new();
        let draw = |c: usize, due: i64, rng: &mut Rng| {
            let pool = if tet_window(due).is_some() && tet_delays[c].len() >= 3 {
                &tet_delays[c]
            } else {
                &delays[c]
            };
            if pool.is_empty() {
                due
            } else {
                due + *rng.pick(pool)
            }
        };
        for i in &open {
            // An open invoice is paid on a day not yet passed.
            let mut day = draw(i.customer, i.due, &mut rng);
            for _ in 0..20 {
                if day >= cut {
                    break;
                }
                day = draw(i.customer, i.due, &mut rng);
            }
            *inflows.entry(day.max(cut)).or_default() += i.amount;
        }
        for &(c, issued, amount) in &expected {
            let sd = spread[c];
            let amount = amount * rng.normal(-sd * sd / 2.0, sd).exp();
            *inflows
                .entry(draw(c, issued + TERMS, &mut rng))
                .or_default() += amount;
        }
        paths.push(cash_path(&inflows));
    }
    let weeks = (0..WEEKS)
        .map(|w| {
            let at: Vec<f64> = paths.iter().map(|p| p[w]).collect();
            (
                week_ends[w],
                [
                    stats::quantile(&at, 0.1),
                    stats::quantile(&at, 0.5),
                    stats::quantile(&at, 0.9),
                ],
            )
        })
        .collect();
    let mut naive: BTreeMap<i64, f64> = BTreeMap::new();
    for i in &open {
        *naive.entry(i.due.max(cut)).or_default() += i.amount;
    }
    for &(_, issued, amount) in &expected {
        *naive.entry(issued + TERMS).or_default() += amount;
    }
    Forecast {
        weeks,
        on_due_date: cash_path(&naive),
    }
}

/// What actually happened: cash at each week's end after `cut`.
pub fn actual(invoices: &[Invoice], cut: i64, cash: f64) -> Vec<f64> {
    let to = cut + 7 * WEEKS as i64;
    let mut real_sales: BTreeMap<i64, f64> = BTreeMap::new();
    for i in invoices.iter().filter(|i| i.issued >= cut && i.issued < to) {
        *real_sales.entry(i.issued).or_default() += i.amount;
    }
    let out = outflows(invoices, cut, to, &real_sales);
    let mut inflows: BTreeMap<i64, f64> = BTreeMap::new();
    for i in invoices.iter().filter(|i| i.paid >= cut) {
        *inflows.entry(i.paid).or_default() += i.amount;
    }
    (1..=WEEKS as i64)
        .map(|w| {
            let end = cut + 7 * w - 1;
            cash + inflows.range(cut..=end).map(|(_, v)| v).sum::<f64>()
                - out.range(cut..=end).map(|(_, v)| v).sum::<f64>()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tet_window_covers_three_weeks_before_and_one_after() {
        let tet = Date::parse("2027-02-06").unwrap().days();
        assert_eq!(tet_window(tet - 21), Some(-21));
        assert_eq!(tet_window(tet + 8), None);
    }

    #[test]
    fn monthly_run_pays_on_the_25th() {
        let mut rng = Rng::new(1);
        let due = Date::parse("2026-03-10").unwrap().days();
        let day = Date::from_days(pay_day(&Habit::MonthlyRun, due, 0, &mut rng));
        assert_eq!(day.day, 25);
    }

    #[test]
    fn range_covers_actual_cash_more_often_than_the_due_date_sheet_is_close() {
        let (invoices, ..) = simulate(4);
        let cut = Date::parse("2026-12-28").unwrap().days();
        let f = forecast(&invoices, cut, 8_000e6, 1);
        let real = actual(&invoices, cut, 8_000e6);
        let inside = f
            .weeks
            .iter()
            .zip(&real)
            .filter(|((_, q), a)| q[0] <= **a && **a <= q[2])
            .count();
        assert!(inside >= 8, "{inside} of 13 weeks inside the 10–90% range");
        let err = |xs: &[f64]| {
            xs.iter()
                .zip(&real)
                .map(|(x, a)| (x - a).abs())
                .sum::<f64>()
        };
        let median: Vec<f64> = f.weeks.iter().map(|w| w.1[1]).collect();
        assert!(err(&median) < err(&f.on_due_date));
    }
}
