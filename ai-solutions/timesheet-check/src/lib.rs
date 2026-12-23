//! Timesheets checked against working-time rules, and pay multipliers worked out hour by hour.
//!
//! The rules follow Vietnam's Labour Code 2019 (Điều 98, 105–107, 109, 111) and Decree 145/2020 as
//! commonly applied: at most 4 hours of overtime on a working day (12 hours in all), 12 hours on a
//! weekly day off, 40 hours of overtime a month and 200 a year; a break of 30 minutes in a shift of
//! 6 hours (45 at night); 12 hours between shifts; 24 hours of rest each week. Night is 22:00–06:00.
//! They are examples to check with your payroll provider, not legal advice. No language model.

use czai::date::Date;
use czai::ml::Rng;
use std::collections::BTreeMap;

pub const NORMAL_DAY_MIN: i64 = 8 * 60;
pub const MAX_OT_WORKDAY_MIN: i64 = 4 * 60;
pub const MAX_DAY_MIN: i64 = 12 * 60;
pub const MAX_OT_MONTH_MIN: i64 = 40 * 60;
pub const MAX_OT_YEAR_MIN: i64 = 200 * 60;
pub const MIN_REST_BETWEEN_MIN: i64 = 12 * 60;
pub const MIN_WEEKLY_REST_MIN: i64 = 24 * 60;

#[derive(Clone, Debug)]
pub struct Shift {
    pub person: usize,
    /// Minutes since 2026-10-01 00:00 (the month's start); `end` may pass midnight.
    pub start: i64,
    pub end: i64,
    pub break_min: i64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DayKind {
    Working,
    WeeklyOff,
    Holiday,
}

pub struct Calendar {
    pub first: Date,
    pub holidays: Vec<Date>,
}

impl Calendar {
    pub fn kind(&self, day: i64) -> DayKind {
        let d = self.first.add_days(day);
        if self.holidays.contains(&d) {
            DayKind::Holiday
        } else if d.weekday() >= 5 {
            DayKind::WeeklyOff
        } else {
            DayKind::Working
        }
    }
}

fn night_overlap(start: i64, end: i64) -> i64 {
    // Night windows 22:00–06:00 around each day touched by the shift.
    let mut total = 0;
    let first_day = start.div_euclid(1440) - 1;
    for d in first_day..=end.div_euclid(1440) {
        let (ns, ne) = (d * 1440 + 22 * 60, d * 1440 + 30 * 60);
        total += (end.min(ne) - start.max(ns)).max(0);
    }
    total
}

/// Minutes of one person's day, by kind of pay.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Minutes {
    pub normal_day: i64,
    pub normal_night: i64,
    pub ot_day: i64,
    pub ot_night: i64,
}

impl Minutes {
    pub fn ot(&self) -> i64 {
        self.ot_day + self.ot_night
    }
    pub fn total(&self) -> i64 {
        self.normal_day + self.normal_night + self.ot()
    }
}

/// Splits a shift into normal and overtime minutes. On a working day the first 8 hours worked are
/// normal; on a day off or holiday every hour is overtime. The break is taken from the middle.
pub fn split(shift: &Shift, already_today: i64, kind: DayKind) -> Minutes {
    let worked = shift.end - shift.start - shift.break_min;
    let mut m = Minutes::default();
    // Walk the shift minute by minute, skipping the break in the middle.
    let break_from = shift.start + (shift.end - shift.start - shift.break_min) / 2;
    let mut counted = 0;
    let mut t = shift.start;
    while t < shift.end && counted < worked {
        if t >= break_from && t < break_from + shift.break_min {
            t += 1;
            continue;
        }
        let night = night_overlap(t, t + 1) == 1;
        let normal = kind == DayKind::Working && already_today + counted < NORMAL_DAY_MIN;
        match (normal, night) {
            (true, false) => m.normal_day += 1,
            (true, true) => m.normal_night += 1,
            (false, false) => m.ot_day += 1,
            (false, true) => m.ot_night += 1,
        }
        counted += 1;
        t += 1;
    }
    m
}

/// Pay as a multiple of the hourly wage: overtime 150% / 200% / 300% (working day / day off /
/// holiday), night +30%, night overtime a further 20% of the day's rate (Decree 145/2020 Điều 57).
pub fn pay_hours(m: &Minutes, kind: DayKind) -> f64 {
    let ot = match kind {
        DayKind::Working => 1.5,
        DayKind::WeeklyOff => 2.0,
        DayKind::Holiday => 3.0,
    };
    let day_rate = if kind == DayKind::Working { 1.0 } else { ot };
    let night_ot = ot + 0.3 + 0.2 * if m.ot_day > 0 { ot } else { day_rate };
    (m.normal_day as f64
        + 1.3 * m.normal_night as f64
        + ot * m.ot_day as f64
        + night_ot * m.ot_night as f64)
        / 60.0
}

/// The common shortcut: every overtime hour at 150%, no night premium.
pub fn shortcut_pay_hours(m: &Minutes) -> f64 {
    ((m.normal_day + m.normal_night) as f64 + 1.5 * m.ot() as f64) / 60.0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rule {
    OvertimeDay,
    LongDay,
    OvertimeMonth,
    OvertimeYear,
    Break,
    RestBetween,
    WeeklyRest,
}

impl Rule {
    pub fn describe(self) -> &'static str {
        match self {
            Rule::OvertimeDay => "over 4 h overtime on a working day",
            Rule::LongDay => "over 12 h in a day",
            Rule::OvertimeMonth => "over 40 h overtime this month",
            Rule::OvertimeYear => "over 200 h overtime this year",
            Rule::Break => "6 h or more without the required break",
            Rule::RestBetween => "under 12 h between shifts",
            Rule::WeeklyRest => "no 24 h rest in a week",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Breach {
    pub person: usize,
    pub day: i64,
    pub rule: Rule,
    pub detail: String,
}

pub struct Report {
    pub breaches: Vec<Breach>,
    /// Per person: (minutes by kind summed, pay in wage-hours, shortcut pay in wage-hours).
    pub pay: BTreeMap<usize, (Minutes, f64, f64)>,
}

/// Checks a month of shifts. `ot_before` is each person's overtime minutes earlier in the year.
pub fn check(shifts: &[Shift], cal: &Calendar, ot_before: &BTreeMap<usize, i64>) -> Report {
    let mut by_person: BTreeMap<usize, Vec<&Shift>> = BTreeMap::new();
    for s in shifts {
        by_person.entry(s.person).or_default().push(s);
    }
    let mut breaches = Vec::new();
    let mut pay = BTreeMap::new();
    for (&person, list) in by_person.iter_mut() {
        list.sort_by_key(|s| s.start);
        let mut month_ot = 0;
        let year_before = ot_before.get(&person).copied().unwrap_or(0);
        let mut flagged_month = false;
        let mut flagged_year = false;
        let mut days: BTreeMap<i64, Minutes> = BTreeMap::new();
        let mut sum = Minutes::default();
        let (mut paid, mut shortcut) = (0.0, 0.0);
        let mut push = |day: i64, rule: Rule, detail: String| {
            breaches.push(Breach {
                person,
                day,
                rule,
                detail,
            })
        };
        for (i, s) in list.iter().enumerate() {
            let day = s.start.div_euclid(1440);
            let kind = cal.kind(day);
            let before = days.get(&day).map_or(0, |m| m.total());
            let m = split(s, before, kind);
            let entry = days.entry(day).or_default();
            entry.normal_day += m.normal_day;
            entry.normal_night += m.normal_night;
            entry.ot_day += m.ot_day;
            entry.ot_night += m.ot_night;
            sum.normal_day += m.normal_day;
            sum.normal_night += m.normal_night;
            sum.ot_day += m.ot_day;
            sum.ot_night += m.ot_night;
            paid += pay_hours(&m, kind);
            shortcut += shortcut_pay_hours(&m);
            month_ot += m.ot();
            if !flagged_month && month_ot > MAX_OT_MONTH_MIN {
                flagged_month = true;
                push(
                    day,
                    Rule::OvertimeMonth,
                    format!("{:.1} h", month_ot as f64 / 60.0),
                );
            }
            if !flagged_year && year_before + month_ot > MAX_OT_YEAR_MIN {
                flagged_year = true;
                push(
                    day,
                    Rule::OvertimeYear,
                    format!("{:.1} h", (year_before + month_ot) as f64 / 60.0),
                );
            }
            let span = s.end - s.start;
            let night = night_overlap(s.start, s.end) > span / 2;
            let needed = if night { 45 } else { 30 };
            if span - s.break_min >= 6 * 60 && s.break_min < needed {
                push(
                    day,
                    Rule::Break,
                    format!("{} min break in {:.1} h", s.break_min, span as f64 / 60.0),
                );
            }
            if i > 0 {
                let rest = s.start - list[i - 1].end;
                if rest < MIN_REST_BETWEEN_MIN
                    && s.start.div_euclid(1440) != list[i - 1].start.div_euclid(1440)
                {
                    push(
                        day,
                        Rule::RestBetween,
                        format!("{:.1} h rest", rest as f64 / 60.0),
                    );
                }
            }
        }
        for (&day, m) in &days {
            let kind = cal.kind(day);
            if kind == DayKind::Working && m.ot() > MAX_OT_WORKDAY_MIN {
                push(
                    day,
                    Rule::OvertimeDay,
                    format!("{:.1} h overtime", m.ot() as f64 / 60.0),
                );
            }
            if m.total() > MAX_DAY_MIN {
                push(
                    day,
                    Rule::LongDay,
                    format!("{:.1} h worked", m.total() as f64 / 60.0),
                );
            }
        }
        // Weekly rest: in each Monday–Sunday week, some gap of 24 h between shifts (or week edges).
        let weeks = (0..5).map(|w| {
            let offset = (7 - cal.first.weekday() as i64) % 7; // first Monday
            (offset + 7 * w) * 1440
        });
        for ws in weeks {
            let we = ws + 7 * 1440;
            if we > 31 * 1440 {
                break;
            }
            let mut edges = vec![ws];
            for s in list.iter().filter(|s| s.end > ws && s.start < we) {
                edges.push(s.start.max(ws));
                edges.push(s.end.min(we));
            }
            edges.push(we);
            let longest = edges
                .chunks(2)
                .map(|p| p.get(1).map_or(0, |e| e - p[0]))
                .max()
                .unwrap_or(0);
            if longest < MIN_WEEKLY_REST_MIN {
                push(
                    ws / 1440,
                    Rule::WeeklyRest,
                    format!("longest rest {:.1} h", longest as f64 / 60.0),
                );
            }
        }
        pay.insert(person, (sum, paid, shortcut));
    }
    breaches.sort_by_key(|b| (b.person, b.day, b.rule));
    Report { breaches, pay }
}

pub fn october() -> Calendar {
    Calendar {
        first: Date::new(2026, 10, 1).unwrap(),
        holidays: vec![],
    }
}

/// A factory month: day, evening and night shifts with some overtime, and planted breaches.
/// Shifts, overtime minutes earlier in the year per person, and the planted (person, rule) pairs.
pub type Month = (Vec<Shift>, BTreeMap<usize, i64>, Vec<(usize, Rule)>);

pub fn generate(seed: u64) -> Month {
    let mut rng = Rng::new(seed);
    let cal = october();
    let mut shifts = Vec::new();
    let mut ot_before = BTreeMap::new();
    let mut planted = Vec::new();
    for person in 0..30 {
        let pattern = person % 3; // 0 day 08–17, 1 evening 14–22, 2 night 22–06
        let (start_h, len_h) = [(8, 9), (14, 8), (22, 8)][pattern];
        ot_before.insert(person, 60 * rng.range(80, 150));
        for day in 0..31 {
            if cal.kind(day) != DayKind::Working {
                continue;
            }
            let start = day * 1440 + start_h * 60;
            let extra = if rng.chance(0.15) {
                60 * rng.range(1, 3)
            } else {
                0
            };
            let break_min = if pattern == 2 { 45 } else { 60 };
            shifts.push(Shift {
                person,
                start,
                end: start + len_h * 60 + extra,
                break_min,
            });
        }
        // Some Saturday overtime for the day shift.
        if pattern == 0 && rng.chance(0.4) {
            let sat = (0..31)
                .find(|&d| cal.first.add_days(d).weekday() == 5)
                .unwrap()
                + 7 * rng.range(0, 4);
            shifts.push(Shift {
                person,
                start: sat * 1440 + 8 * 60,
                end: sat * 1440 + 12 * 60,
                break_min: 0,
            });
        }
    }
    // Planted breaches.
    let day = |rng: &mut Rng| loop {
        let d = rng.range(5, 28);
        if cal.kind(d) == DayKind::Working {
            break d;
        }
    };
    // A 14-hour day shift (5 h overtime, over 12 h).
    let d = day(&mut rng);
    if let Some(s) = shifts
        .iter_mut()
        .find(|s| s.person == 0 && s.start.div_euclid(1440) == d)
    {
        s.end = s.start + 15 * 60;
    }
    // Ending at 23:00 also leaves 9 h before the next morning.
    planted.extend([
        (0, Rule::OvertimeDay),
        (0, Rule::LongDay),
        (0, Rule::RestBetween),
    ]);
    // Overtime every evening for a month: over 40 h.
    ot_before.insert(4, 100 * 60);
    for s in shifts.iter_mut().filter(|s| s.person == 4) {
        s.end = s.start + 8 * 60 + 3 * 60 + 30; // 14:00–01:30: 2.5 h overtime a day
    }
    planted.push((4, Rule::OvertimeMonth));
    // A person close to the yearly cap.
    ot_before.insert(7, 195 * 60);
    for s in shifts.iter_mut().filter(|s| s.person == 7).take(5) {
        s.end = s.start + 8 * 60 + 3 * 60; // 2 h overtime each
    }
    planted.push((7, Rule::OvertimeYear));
    // Evening shift then the day shift next morning: 10 h rest.
    let d = day(&mut rng);
    shifts.push(Shift {
        person: 10,
        start: (d + 1) * 1440 + 8 * 60,
        end: (d + 1) * 1440 + 12 * 60,
        break_min: 0,
    });
    planted.push((10, Rule::RestBetween));
    // A night shift with a 20-minute break.
    if let Some(s) = shifts.iter_mut().find(|s| s.person == 14) {
        s.break_min = 20;
    }
    planted.push((14, Rule::Break));
    // Saturday and Sunday overtime every week: no 24 h rest.
    for w in 0..4 {
        let sat = (0..31)
            .find(|&d| cal.first.add_days(d).weekday() == 5)
            .unwrap()
            + 7 * w;
        for d in [sat, sat + 1] {
            shifts.push(Shift {
                person: 18,
                start: d * 1440 + 8 * 60,
                end: d * 1440 + 16 * 60,
                break_min: 30,
            });
        }
    }
    // Eight weekend days of 7.5 h also take the month over 40 h of overtime.
    planted.extend([(18, Rule::WeeklyRest), (18, Rule::OvertimeMonth)]);
    (shifts, ot_before, planted)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shift(day: i64, from_h: i64, to_h: i64, break_min: i64) -> Shift {
        Shift {
            person: 0,
            start: day * 1440 + from_h * 60,
            end: day * 1440 + to_h * 60,
            break_min,
        }
    }

    #[test]
    fn night_hours_cross_midnight() {
        assert_eq!(night_overlap(22 * 60, 30 * 60), 8 * 60);
        assert_eq!(night_overlap(20 * 60, 23 * 60), 60);
        assert_eq!(night_overlap(5 * 60, 7 * 60), 60);
    }

    #[test]
    fn overtime_and_night_are_split_and_priced() {
        let cal = october(); // 2026-10-01 is a Thursday
        let m = split(&shift(0, 8, 20, 60), 0, DayKind::Working);
        assert_eq!(
            m,
            Minutes {
                normal_day: 480,
                normal_night: 0,
                ot_day: 180,
                ot_night: 0
            }
        );
        assert!((pay_hours(&m, DayKind::Working) - (8.0 + 4.5)).abs() < 1e-9);
        let night = split(&shift(0, 22, 30, 0), 0, DayKind::Working);
        assert_eq!(night.normal_night, 480);
        assert!((pay_hours(&night, DayKind::Working) - 8.0 * 1.3).abs() < 1e-9);
        assert_eq!(cal.kind(2), DayKind::WeeklyOff);
        let sunday_night = split(&shift(3, 20, 24, 0), 0, DayKind::WeeklyOff);
        assert!(
            (pay_hours(&sunday_night, DayKind::WeeklyOff)
                - (2.0 * 2.0 + 2.0 * (2.0 + 0.3 + 0.2 * 2.0)))
                .abs()
                < 1e-9
        );
        let holiday = split(&shift(0, 8, 12, 0), 0, DayKind::Holiday);
        assert!((pay_hours(&holiday, DayKind::Holiday) - 12.0).abs() < 1e-9);
    }

    #[test]
    fn finds_every_planted_breach_and_nothing_else() {
        let (shifts, before, planted) = generate(1);
        let r = check(&shifts, &october(), &before);
        for p in &planted {
            assert!(
                r.breaches.iter().any(|b| b.person == p.0 && b.rule == p.1),
                "missed {p:?}"
            );
        }
        let others: Vec<&Breach> = r
            .breaches
            .iter()
            .filter(|b| !planted.iter().any(|p| p.0 == b.person && p.1 == b.rule))
            .collect();
        assert!(others.is_empty(), "{others:?}");
    }

    #[test]
    fn the_shortcut_underpays_nights_and_weekends() {
        let (shifts, before, _) = generate(1);
        let r = check(&shifts, &october(), &before);
        let (paid, shortcut): (f64, f64) = r
            .pay
            .values()
            .fold((0.0, 0.0), |(a, b), v| (a + v.1, b + v.2));
        assert!(paid > shortcut);
    }
}
