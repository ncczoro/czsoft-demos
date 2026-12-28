//! Plans delivery rounds: which van visits whom, in what order, within capacity, opening hours and
//! the driver's day.
//!
//! The search takes a good plan, pulls short strings of neighbouring stops out of a few rounds, puts
//! them back in the best place, and keeps the result when it is better, or only a little worse early
//! on. This is "slack induction by string removals" (Christiaens and Vanden Berghe, 2020).

use czai::ml::Rng;

#[derive(Clone, Debug)]
pub struct Stop {
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub load: f64,
    /// Earliest and latest start of service, in the unit of the travel times.
    pub open: f64,
    pub close: f64,
    pub service: f64,
}

/// Stop 0 is the depot; its opening hours are the driver's day.
#[derive(Clone, Debug)]
pub struct Problem {
    pub stops: Vec<Stop>,
    pub capacity: f64,
    /// What one more van costs, in the unit of distance.
    pub van_cost: f64,
    /// travel[a][b]
    travel: Vec<Vec<f64>>,
    /// Stops ordered by distance from each stop.
    near: Vec<Vec<usize>>,
}

impl Problem {
    pub fn new(stops: Vec<Stop>, capacity: f64, van_cost: f64) -> Self {
        let travel: Vec<Vec<f64>> = stops
            .iter()
            .map(|a| stops.iter().map(|b| (a.x - b.x).hypot(a.y - b.y)).collect())
            .collect();
        let near = (0..stops.len())
            .map(|a| {
                let mut order: Vec<usize> = (1..stops.len()).collect();
                order.sort_by(|x, y| travel[a][*x].total_cmp(&travel[a][*y]));
                order
            })
            .collect();
        Problem {
            stops,
            capacity,
            van_cost,
            travel,
            near,
        }
    }

    pub fn distance(&self, a: usize, b: usize) -> f64 {
        self.travel[a][b]
    }
}

/// One van's round, without the depot at both ends.
#[derive(Clone, Debug, Default)]
struct Round {
    stops: Vec<usize>,
    load: f64,
    /// Earliest start of service at each stop.
    early: Vec<f64>,
    /// Latest start that still lets every later stop be on time.
    late: Vec<f64>,
}

impl Round {
    fn update(&mut self, p: &Problem) {
        self.load = self.stops.iter().map(|s| p.stops[*s].load).sum();
        self.early.clear();
        let (mut at, mut time) = (0, p.stops[0].open);
        for &s in &self.stops {
            time = (time + p.stops[at].service + p.travel[at][s]).max(p.stops[s].open);
            self.early.push(time);
            at = s;
        }
        self.late = vec![0.0; self.stops.len()];
        let (mut next, mut latest) = (0, p.stops[0].close);
        for (i, &s) in self.stops.iter().enumerate().rev() {
            latest = (latest - p.travel[s][next] - p.stops[s].service).min(p.stops[s].close);
            self.late[i] = latest;
            next = s;
        }
    }

    /// The extra distance of putting `s` before position `i`, if every time still holds.
    fn insertion(&self, p: &Problem, s: usize, i: usize) -> Option<f64> {
        let (before, left) = match i {
            0 => (0, p.stops[0].open),
            _ => (
                self.stops[i - 1],
                self.early[i - 1] + p.stops[self.stops[i - 1]].service,
            ),
        };
        let stop = &p.stops[s];
        let start = (left + p.travel[before][s]).max(stop.open);
        if start > stop.close {
            return None;
        }
        let (after, latest) = match self.stops.get(i) {
            Some(n) => (*n, self.late[i]),
            None => (0, p.stops[0].close),
        };
        if start + stop.service + p.travel[s][after] > latest + 1e-9 {
            return None;
        }
        Some(p.travel[before][s] + p.travel[s][after] - p.travel[before][after])
    }

    fn distance(&self, p: &Problem) -> f64 {
        let mut at = 0;
        let mut total = 0.0;
        for &s in &self.stops {
            total += p.travel[at][s];
            at = s;
        }
        total + p.travel[at][0]
    }
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub rounds: Vec<Vec<usize>>,
    pub distance: f64,
    /// Stops no van can reach in time, however empty.
    pub impossible: Vec<usize>,
}

/// Puts a stop where it adds least, now and then looking away from a place so that the search does
/// not always end up the same way.
fn insert(p: &Problem, rounds: &mut Vec<Round>, s: usize, blink: f64, rng: &mut Rng) -> bool {
    let mut best: Option<(f64, usize, usize)> = None;
    for (r, round) in rounds.iter().enumerate() {
        if round.load + p.stops[s].load > p.capacity {
            continue;
        }
        for i in 0..=round.stops.len() {
            if blink > 0.0 && rng.chance(blink) {
                continue;
            }
            if let Some(extra) = round.insertion(p, s, i)
                && best.is_none_or(|b| extra < b.0)
            {
                best = Some((extra, r, i));
            }
        }
    }
    let (r, i) = match best {
        Some((_, r, i)) => (r, i),
        None => {
            let empty = Round::default();
            if p.stops[s].load > p.capacity || empty.insertion(p, s, 0).is_none() {
                return false;
            }
            rounds.push(empty);
            (rounds.len() - 1, 0)
        }
    };
    rounds[r].stops.insert(i, s);
    rounds[r].update(p);
    true
}

/// Pulls strings of stops out of the rounds around a random stop.
fn ruin(p: &Problem, rounds: &mut [Round], rng: &mut Rng) -> Vec<usize> {
    let served: usize = rounds.iter().map(|r| r.stops.len()).sum();
    let average = served as f64 / rounds.len().max(1) as f64;
    let longest = average.min(10.0);
    let most = 40.0 / (1.0 + longest) - 1.0;
    let rounds_hit = (1.0 + rng.f64() * most).floor().max(1.0) as usize;
    let seed = rng.range(1, p.stops.len() as i64) as usize;
    let mut hit: Vec<usize> = Vec::new();
    let mut out = Vec::new();
    for &c in &p.near[seed] {
        if hit.len() >= rounds_hit {
            break;
        }
        if out.contains(&c) {
            continue;
        }
        let found = rounds
            .iter()
            .enumerate()
            .find_map(|(r, round)| Some((r, round.stops.iter().position(|s| *s == c)?)));
        let Some((r, at)) = found.filter(|(r, _)| !hit.contains(r)) else {
            continue;
        };
        let n = rounds[r].stops.len();
        let most = (n as f64).min(longest);
        let len = ((1.0 + rng.f64() * most).floor() as usize).clamp(1, n);
        let first = (at + 1).saturating_sub(len);
        let last = at.min(n - len);
        let from = rng.range(first as i64, last as i64 + 1) as usize;
        out.extend(rounds[r].stops.drain(from..from + len));
        rounds[r].update(p);
        hit.push(r);
    }
    out
}

fn cost(p: &Problem, rounds: &[Round]) -> f64 {
    rounds.iter().map(|r| r.distance(p) + p.van_cost).sum()
}

/// Rounds built by always driving to the nearest stop that still fits: what a map and a pencil give.
pub fn nearest(p: &Problem) -> Plan {
    let mut left: Vec<usize> = (1..p.stops.len()).collect();
    let mut rounds: Vec<Vec<usize>> = Vec::new();
    let mut distance = 0.0;
    let mut impossible = Vec::new();
    while !left.is_empty() {
        let (mut at, mut time, mut load, mut round) = (0, p.stops[0].open, 0.0, Vec::new());
        loop {
            let arrive =
                |s: usize| (time + p.stops[at].service + p.travel[at][s]).max(p.stops[s].open);
            let next = left
                .iter()
                .copied()
                .filter(|&s| {
                    let start = arrive(s);
                    load + p.stops[s].load <= p.capacity
                        && start <= p.stops[s].close
                        && start + p.stops[s].service + p.travel[s][0] <= p.stops[0].close
                })
                .min_by(|a, b| arrive(*a).total_cmp(&arrive(*b)));
            let Some(s) = next else { break };
            time = arrive(s);
            load += p.stops[s].load;
            distance += p.travel[at][s];
            at = s;
            round.push(s);
            left.retain(|x| *x != s);
        }
        if round.is_empty() {
            impossible = std::mem::take(&mut left);
        } else {
            distance += p.travel[at][0];
            rounds.push(round);
        }
    }
    Plan {
        rounds,
        distance,
        impossible,
    }
}

pub fn plan(p: &Problem, steps: usize, seed: u64) -> Plan {
    let mut rng = Rng::new(seed);
    let mut now: Vec<Round> = Vec::new();
    let mut order: Vec<usize> = (1..p.stops.len()).collect();
    order.sort_by(|a, b| p.stops[*a].close.total_cmp(&p.stops[*b].close));
    let mut impossible = Vec::new();
    for s in order {
        if !insert(p, &mut now, s, 0.0, &mut rng) {
            impossible.push(s);
        }
    }
    let mut now_cost = cost(p, &now);
    let (mut best, mut best_cost) = (now.clone(), now_cost);
    let (hot, cold) = (100.0f64, 0.5f64);
    for step in 0..if now.is_empty() { 0 } else { steps } {
        let mut next = now.clone();
        let mut out = ruin(p, &mut next, &mut rng);
        match rng.range(0, 11) {
            0..4 => rng.shuffle(&mut out),
            4..7 => out.sort_by(|a, b| p.stops[*b].load.total_cmp(&p.stops[*a].load)),
            7..8 => out.sort_by(|a, b| p.travel[0][*b].total_cmp(&p.travel[0][*a])),
            8..9 => out.sort_by(|a, b| p.stops[*a].open.total_cmp(&p.stops[*b].open)),
            9..10 => out.sort_by(|a, b| p.stops[*b].close.total_cmp(&p.stops[*a].close)),
            _ => out.sort_by(|a, b| {
                let width = |s: &usize| p.stops[*s].close - p.stops[*s].open;
                width(a).total_cmp(&width(b))
            }),
        }
        for s in out {
            insert(p, &mut next, s, 0.01, &mut rng);
        }
        next.retain(|r| !r.stops.is_empty());
        let next_cost = cost(p, &next);
        let heat = hot * (cold / hot).powf(step as f64 / steps as f64);
        if next_cost < now_cost - heat * rng.f64().max(1e-12).ln() {
            (now, now_cost) = (next, next_cost);
            if now_cost < best_cost - 1e-9 {
                (best, best_cost) = (now.clone(), now_cost);
            }
        }
    }
    Plan {
        distance: best.iter().map(|r| r.distance(p)).sum(),
        rounds: best.into_iter().map(|r| r.stops).collect(),
        impossible,
    }
}

/// Checks a plan from scratch, without trusting anything the search stored.
pub fn verify(p: &Problem, plan: &Plan) -> Result<(), String> {
    let mut seen = vec![0; p.stops.len()];
    for (r, round) in plan.rounds.iter().enumerate() {
        let (mut at, mut time, mut load) = (0, p.stops[0].open, 0.0);
        for &s in round {
            let stop = &p.stops[s];
            time = (time + p.stops[at].service + p.travel[at][s]).max(stop.open);
            if time > stop.close + 1e-6 {
                return Err(format!(
                    "round {}: {} is reached at {time:.1}, closed at {:.1}",
                    r + 1,
                    stop.name,
                    stop.close
                ));
            }
            load += stop.load;
            seen[s] += 1;
            at = s;
        }
        if load > p.capacity + 1e-9 {
            return Err(format!(
                "round {} carries {load}, more than {}",
                r + 1,
                p.capacity
            ));
        }
        if time + p.stops[at].service + p.travel[at][0] > p.stops[0].close + 1e-6 {
            return Err(format!("round {} is back too late", r + 1));
        }
    }
    for &s in &plan.impossible {
        seen[s] += 1;
    }
    match (1..seen.len()).find(|s| seen[*s] != 1) {
        Some(s) => Err(format!("{} is planned {} times", p.stops[s].name, seen[s])),
        None => Ok(()),
    }
}

/// Reads a Solomon benchmark file, in the original layout or the one of the bpc-vrptw repository.
pub fn benchmark(text: &str, van_cost: f64) -> Result<Problem, String> {
    let numbers = |l: &str| -> Vec<f64> {
        l.split_whitespace()
            .filter_map(|w| w.trim_start_matches("R-").replace('D', "0").parse().ok())
            .collect()
    };
    let mut capacity = 0.0;
    let mut stops = Vec::new();
    for line in text.lines() {
        if let Some(q) = line.strip_prefix("Q:") {
            capacity = q.trim().parse().map_err(|_| "bad capacity")?;
        }
        match numbers(line)[..] {
            [_, c] if capacity == 0.0 => capacity = c,
            [id, x, y, load, open, close, service] => stops.push(Stop {
                name: format!("{id}"),
                x,
                y,
                load,
                open,
                close,
                service,
            }),
            _ => {}
        }
    }
    if stops.len() < 2 || capacity <= 0.0 {
        return Err("not a Solomon benchmark file".into());
    }
    Ok(Problem::new(stops, capacity, van_cost))
}

/// A day of deliveries around a depot: minutes of travel, opening hours, pallets.
pub fn sample(stops: usize, seed: u64) -> Problem {
    let mut rng = Rng::new(seed);
    let mut list = vec![Stop {
        name: "Depot".into(),
        x: 0.0,
        y: 0.0,
        load: 0.0,
        open: 420.0,
        close: 1020.0,
        service: 0.0,
    }];
    let towns: Vec<(f64, f64)> = (0..6)
        .map(|_| (rng.normal(0.0, 45.0), rng.normal(0.0, 45.0)))
        .collect();
    for i in 1..=stops {
        let (x, y) = *rng.pick(&towns);
        let (open, close) = *rng.pick(&[
            (420.0, 1000.0),
            (480.0, 720.0),
            (540.0, 660.0),
            (780.0, 960.0),
        ]);
        list.push(Stop {
            name: format!("Shop {i}"),
            x: x + rng.normal(0.0, 9.0),
            y: y + rng.normal(0.0, 9.0),
            load: rng.range(1, 7) as f64,
            open,
            close,
            service: 10.0 + 2.0 * rng.range(0, 6) as f64,
        });
    }
    Problem::new(list, 24.0, 120.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_plan_passes_an_independent_check() {
        for seed in 0..8 {
            let p = sample(40, seed);
            let good = plan(&p, 1500, seed);
            verify(&p, &good).unwrap();
            let simple = nearest(&p);
            verify(&p, &simple).unwrap();
            let total = |x: &Plan| x.distance + p.van_cost * x.rounds.len() as f64;
            assert!(total(&good) < total(&simple));
        }
    }

    #[test]
    fn the_check_notices_broken_plans() {
        let p = sample(12, 1);
        let mut late = plan(&p, 300, 1);
        late.rounds[0].reverse();
        let last = late.rounds.pop().unwrap_or_default();
        late.rounds[0].extend(last);
        assert!(verify(&p, &late).is_err());
        let mut twice = plan(&p, 300, 1);
        let s = twice.rounds[0][0];
        twice.rounds.push(vec![s]);
        assert!(verify(&p, &twice).is_err());
    }

    #[test]
    fn a_stop_nobody_can_reach_in_time_is_reported() {
        let mut p = sample(10, 2);
        p.stops[3].close = 421.0;
        p.stops[3].open = 420.0;
        p.stops[7].load = 99.0;
        let p = Problem::new(p.stops, p.capacity, p.van_cost);
        let result = plan(&p, 200, 1);
        assert_eq!(result.impossible.len(), 2);
        verify(&p, &result).unwrap();
    }

    #[test]
    fn finds_the_best_plan_of_a_small_problem() {
        // Four stops on a square around the depot, one van: the best tour is known.
        let at = |x: f64, y: f64| Stop {
            name: format!("{x},{y}"),
            x,
            y,
            load: 1.0,
            open: 0.0,
            close: 1e6,
            service: 0.0,
        };
        let p = Problem::new(
            vec![
                at(0.0, 0.0),
                at(0.0, 10.0),
                at(10.0, 0.0),
                at(10.0, 10.0),
                at(5.0, 10.0),
            ],
            10.0,
            1000.0,
        );
        let best = plan(&p, 300, 1);
        assert_eq!(best.rounds.len(), 1);
        assert!((best.distance - 40.0).abs() < 1e-9);
    }

    #[test]
    fn reads_both_benchmark_layouts() {
        let a = "C1\n\nVEHICLE\nNUMBER CAPACITY\n 25 200\n\nCUSTOMER\nCUST NO. XCOORD.\n 0 40 50 0 0 1236 0\n 1 45 68 10 912 967 90\n";
        let b = "InstanceName: C1\nQ: 200\n\n R X Y Q A B S\n R-D 40 50 0 0 1236 0\n R-1 45 68 10 912 967 90\n";
        for text in [a, b] {
            let p = benchmark(text, 0.0).unwrap();
            assert_eq!(
                (p.stops.len(), p.capacity, p.stops[1].close),
                (2, 200.0, 967.0)
            );
        }
        assert!(benchmark("hello", 0.0).is_err());
    }
}
