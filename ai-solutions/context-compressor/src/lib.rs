//! Shortens what tools return before it goes to a model: logs, test runs, tables in JSON, listings.
//!
//! An agent reads ten thousand lines of log to find one. The compressor folds lines that say the same
//! into one with a count, always keeps errors and lines unlike the others, and stays within a limit.
//! Nothing is lost: every shortened text has a number, and the agent can ask for the original lines.

use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;

/// A line with everything that changes from call to call taken out.
pub fn shape(line: &str) -> String {
    line.split_whitespace()
        .map(shape_of_word)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Numbers, addresses, dates and hashes become `#`: `10.0.0.1`, `4f3a9c`, `blk_-1608`, `12:03:44`.
/// Units and names stay: `12ms` is `#ms`, `worker-7` is `worker#`.
fn shape_of_word(word: &str) -> String {
    let mut out = String::new();
    // Pieces between signs, so that `user=4f3a9c1,` keeps its name and its comma.
    for piece in word.split_inclusive(|c: char| !c.is_ascii_alphanumeric()) {
        let (name, sign) = match piece.chars().last() {
            Some(c) if !c.is_ascii_alphanumeric() => {
                (&piece[..piece.len() - c.len_utf8()], Some(c))
            }
            _ => (piece, None),
        };
        let digits = name.bytes().filter(u8::is_ascii_digit).count();
        let runs = name
            .as_bytes()
            .windows(2)
            .filter(|w| w[0].is_ascii_digit() != w[1].is_ascii_digit())
            .count();
        // Letters and digits in turn are a key somebody drew at random.
        let key = name.len() >= 6
            && digits > 0
            && (runs > 2 || name.bytes().all(|c| c.is_ascii_hexdigit()));
        if key {
            out.push('#');
        } else {
            for c in name.chars() {
                match c.is_ascii_digit() {
                    false => out.push(c),
                    true if !out.ends_with('#') => out.push('#'),
                    true => {}
                }
            }
        }
        out.extend(sign);
    }
    // `#.#.#.#:#` and `#` are the same kind of thing.
    let mut short = String::new();
    let mut chars = out.chars().peekable();
    while let Some(c) = chars.next() {
        let joins = matches!(c, '.' | ':' | '-' | ',' | '/') && chars.peek() == Some(&'#');
        if joins && (short.ends_with('#') || c == '-') {
            continue;
        }
        if c != '#' || !short.ends_with('#') {
            short.push(c);
        }
    }
    short
}

/// Words that make a line worth keeping whatever the limit.
pub fn is_trouble(line: &str) -> bool {
    let l = line.to_ascii_lowercase();
    // "0 errors" and "error corrected" are good news, but dropping them is not worth the risk.
    [
        "error",
        "fail",
        "exception",
        "fatal",
        "panic",
        "traceback",
        "denied",
        "refused",
        "timed out",
        "timeout",
        "corrupt",
        "critical",
        "assert",
        "invalid",
        "not found",
        "unable",
        "abort",
    ]
    .iter()
    .any(|w| l.contains(w))
}

/// Lines that say the same: the numbers of the lines, in order.
struct Group {
    lines: Vec<usize>,
    trouble: bool,
}

/// Share of the words two lines must have in common to be of one kind.
const ALIKE: f64 = 0.6;
/// A place in the line with this many different values or fewer holds a category, not a number.
const CATEGORY: usize = 4;

/// Puts lines of one kind together, then takes them apart again where a word is a category:
/// `status 200` and `status 500` differ in one number only, but 499 of the one and 1 of the other matter.
fn groups(lines: &[&str]) -> Vec<Group> {
    struct Kind<'a> {
        words: Vec<String>,
        raw: Vec<Vec<&'a str>>,
        lines: Vec<usize>,
        trouble: bool,
    }
    let mut kinds: Vec<Kind> = Vec::new();
    // Only lines with as many words and the same first word can be alike.
    let mut near: HashMap<(usize, String, bool), Vec<usize>> = HashMap::new();
    for (i, l) in lines
        .iter()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
    {
        let raw: Vec<&str> = l.split_whitespace().collect();
        let words: Vec<String> = raw.iter().map(|w| shape_of_word(w)).collect();
        let trouble = is_trouble(l);
        let bucket = near
            .entry((words.len(), words[0].clone(), trouble))
            .or_default();
        let alike = |k: &Kind| {
            words.iter().zip(&k.words).filter(|(a, b)| a == b).count() as f64 / words.len() as f64
        };
        let best = bucket
            .iter()
            .map(|k| (alike(&kinds[*k]), *k))
            .filter(|(s, _)| *s >= ALIKE)
            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
        if let Some((_, k)) = best {
            let k = &mut kinds[k];
            for (a, b) in k.words.iter_mut().zip(&words) {
                if a != b {
                    *a = "*".into();
                }
            }
            k.raw.push(raw);
            k.lines.push(i);
        } else {
            bucket.push(kinds.len());
            kinds.push(Kind {
                words,
                raw: vec![raw],
                lines: vec![i],
                trouble,
            });
        }
    }
    let mut out = Vec::new();
    for k in &kinds {
        let categories: Vec<usize> = (0..k.words.len())
            .filter(|p| {
                let mut values: Vec<&str> = Vec::new();
                for r in &k.raw {
                    if !values.contains(&r[*p]) {
                        values.push(r[*p]);
                    }
                    if values.len() > CATEGORY {
                        return false;
                    }
                }
                values.len() > 1 && k.lines.len() >= 5 * values.len()
            })
            .collect();
        let mut parts: BTreeMap<Vec<&str>, Vec<usize>> = BTreeMap::new();
        for (r, i) in k.raw.iter().zip(&k.lines) {
            parts
                .entry(categories.iter().map(|p| r[*p]).collect())
                .or_default()
                .push(*i);
        }
        out.extend(parts.into_values().map(|lines| Group {
            lines,
            trouble: k.trouble,
        }));
    }
    out
}

#[derive(Default)]
pub struct Store {
    originals: Vec<Vec<String>>,
}

pub struct Short {
    /// Number under which the original is kept.
    pub id: usize,
    pub text: String,
    /// Kinds of lines (or rows of a table) left out because of the limit.
    pub left_out: usize,
    /// Numbers of the lines (or rows) that are shown.
    pub shown: Vec<usize>,
}

impl Store {
    /// At most about `limit` letters; troubles come first, then rare lines, then frequent ones.
    pub fn shorten(&mut self, text: &str, limit: usize) -> Short {
        let id = self.originals.len() + 1;
        self.originals.push(text.lines().map(Into::into).collect());
        if text.len() <= limit {
            return Short {
                id,
                text: text.into(),
                left_out: 0,
                shown: (1..=text.lines().count()).collect(),
            };
        }
        if let Some(table) = serde_json::from_str::<Value>(text)
            .ok()
            .and_then(|v| self.table(&v, id, limit))
        {
            return table;
        }
        self.lines(text, id, limit)
    }

    fn lines(&self, text: &str, id: usize, limit: usize) -> Short {
        let lines: Vec<&str> = text.lines().collect();
        let groups = groups(&lines);
        let mut order: Vec<&Group> = groups.iter().collect();
        // The end of an output usually says how it went; then troubles; then what happened once.
        let end = lines.len().saturating_sub(3);
        order.sort_by_key(|g| {
            (
                *g.lines.last().unwrap_or(&0) < end,
                !g.trouble,
                g.lines.len(),
                g.lines[0],
            )
        });
        let mut out = format!(
            "[{} lines shortened, original kept as #{id}]\n",
            lines.len()
        );
        let mut room = limit.saturating_sub(out.len() + 40);
        let mut keep: Vec<(usize, String)> = Vec::new();
        for g in &order {
            let first = g.lines[0];
            let mut l = format!("{}: {}", first + 1, cut(lines[first]));
            if let [_, .., last] = g.lines[..] {
                let _ = write!(l, " [{}× until {}]", g.lines.len(), last + 1);
            }
            // A small line may still fit where a large one did not.
            if l.len() < room {
                room -= l.len() + 1;
                keep.push((first + 1, l));
            }
        }
        keep.sort_by_key(|k| k.0);
        for (_, l) in &keep {
            let _ = writeln!(out, "{l}");
        }
        let left_out = groups.len() - keep.len();
        if left_out > 0 {
            let _ = writeln!(out, "[{left_out} more kinds of lines in #{id}]");
        }
        Short {
            id,
            text: out,
            left_out,
            shown: keep.into_iter().map(|k| k.0).collect(),
        }
    }

    /// `[{"a":1,"b":2},…]` as a table: the names once, equal values once.
    fn table(&self, v: &Value, id: usize, limit: usize) -> Option<Short> {
        let rows: Vec<&serde_json::Map<String, Value>> = v
            .as_array()?
            .iter()
            .map(Value::as_object)
            .collect::<Option<_>>()?;
        if rows.len() < 3 {
            return None;
        }
        let mut names: Vec<&String> = Vec::new();
        for r in &rows {
            for k in r.keys() {
                if !names.contains(&k) {
                    names.push(k);
                }
            }
        }
        let cell = |r: &serde_json::Map<String, Value>, n: &str| match r.get(n) {
            None | Some(Value::Null) => String::new(),
            Some(Value::String(s)) => s.clone(),
            Some(v) => v.to_string(),
        };
        let mut out = format!("[{} rows, original kept as #{id}]\n", rows.len());
        // A column with one value only is said once.
        let (same, varied): (Vec<&String>, Vec<&String>) = names
            .iter()
            .partition(|n| rows.iter().all(|r| cell(r, n) == cell(rows[0], n)));
        for n in same {
            let _ = writeln!(out, "all rows: {n}={}", cell(rows[0], n));
        }
        let _ = writeln!(
            out,
            "{}",
            varied
                .iter()
                .map(|n| n.as_str())
                .collect::<Vec<_>>()
                .join(" | ")
        );
        // Rows in trouble first in line for the space, but shown in their old order.
        let text: Vec<String> = rows
            .iter()
            .map(|r| {
                cut(&varied
                    .iter()
                    .map(|n| cell(r, n))
                    .collect::<Vec<_>>()
                    .join(" | "))
            })
            .collect();
        let mut order: Vec<usize> = (0..rows.len()).collect();
        order.sort_by_key(|i| !is_trouble(&text[*i]));
        let mut keep = Vec::new();
        let mut used = out.len() + 40;
        for i in order {
            if used + text[i].len() + 1 > limit {
                continue;
            }
            used += text[i].len() + 1;
            keep.push(i);
        }
        keep.sort_unstable();
        for i in &keep {
            let _ = writeln!(out, "{}", text[*i]);
        }
        let left_out = rows.len() - keep.len();
        if left_out > 0 {
            let _ = writeln!(out, "[{left_out} more rows in #{id}]");
        }
        Some(Short {
            id,
            text: out,
            left_out,
            shown: keep.iter().map(|i| i + 1).collect(),
        })
    }

    /// The tool for the agent: lines `from` to `to` of an original, or those with a word in them.
    pub fn original(&self, id: usize, from: usize, to: usize) -> Option<String> {
        let lines = self.originals.get(id.checked_sub(1)?)?;
        lines
            .get(from.checked_sub(1)?..to.min(lines.len()))
            .map(|l| l.join("\n"))
    }

    pub fn search(&self, id: usize, word: &str) -> Vec<(usize, String)> {
        let word = word.to_lowercase();
        let lines = id.checked_sub(1).and_then(|i| self.originals.get(i));
        lines
            .into_iter()
            .flatten()
            .enumerate()
            .filter(|(_, l)| l.to_lowercase().contains(&word))
            .map(|(i, l)| (i + 1, l.clone()))
            .collect()
    }
}

/// Longest line that is shown whole.
const LINE: usize = 200;

/// Long lines lose their middle: they begin with the time and end with what happened.
fn cut(line: &str) -> String {
    let l = line.trim_end();
    let n = l.chars().count();
    if n <= LINE {
        return l.into();
    }
    let start: String = l.chars().take(LINE / 3).collect();
    let end: String = l.chars().skip(n - (LINE - LINE / 3 - 3)).collect();
    format!("{start} … {end}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::ml::Rng;

    fn log(seed: u64) -> (String, String) {
        let mut rng = Rng::new(seed);
        let bad = rng.range(0, 3_000) as usize;
        let trouble = format!(
            "12:00:01 worker-7 ERROR payment {} was not booked: account closed",
            rng.range(1_000, 9_999)
        );
        let lines: Vec<String> = (0..3_000)
            .map(|i| {
                if i == bad {
                    trouble.clone()
                } else {
                    format!(
                        "12:{:02}:{:02} worker-{} INFO payment {} booked in {} ms",
                        i / 60 % 60,
                        i % 60,
                        rng.range(1, 9),
                        rng.range(1_000, 9_999),
                        rng.range(3, 90)
                    )
                }
            })
            .collect();
        (lines.join("\n"), trouble)
    }

    #[test]
    fn the_one_bad_line_is_always_kept() {
        for seed in 0..40 {
            let (text, trouble) = log(seed);
            let s = Store::default().shorten(&text, 2_000);
            assert!(s.text.contains(&trouble), "{seed}");
            assert!(s.text.len() <= 2_000 && s.text.len() * 50 < text.len());
        }
    }

    #[test]
    fn originals_come_back_letter_by_letter() {
        let (text, _) = log(1);
        let mut store = Store::default();
        let s = store.shorten(&text, 1_000);
        assert_eq!(store.original(s.id, 1, usize::MAX).unwrap(), text);
        assert_eq!(store.search(s.id, "NOT BOOKED").len(), 1);
        assert_eq!(store.original(9, 1, 2), None);
        // Short texts are passed on untouched.
        assert_eq!(store.shorten("two\nlines", 100).text, "two\nlines");
    }

    #[test]
    fn lines_that_differ_in_numbers_only_are_one_kind() {
        assert_eq!(
            shape("GET /item/4711 200 in 12ms"),
            shape("GET /item/88 200 in 7ms")
        );
        assert_ne!(shape("GET /item/4711 200"), shape("POST /item/4711 200"));
        assert_eq!(
            shape("blk_-1608999 from 10.0.0.1:80"),
            shape("blk_-77 from 10.250.1.2:50010")
        );
    }

    #[test]
    fn a_rare_value_of_a_category_is_shown() {
        let lines: Vec<String> = (0..500)
            .map(|i| {
                format!(
                    "GET /item/{} status {} in {} ms",
                    4_000 + i,
                    if i == 333 { 503 } else { 200 },
                    3 + i % 50
                )
            })
            .collect();
        let s = Store::default().shorten(&lines.join("\n"), 1_000);
        assert!(
            s.text.contains("334: GET /item/4333 status 503"),
            "{}",
            s.text
        );
        // The others are one line with a count.
        assert!(
            s.text.contains("[499× until 500]") && s.text.lines().count() < 6,
            "{}",
            s.text
        );
    }

    #[test]
    fn names_in_a_line_do_not_make_a_kind_of_their_own() {
        let users = [
            "anna", "root", "guest", "oracle", "test", "admin", "pi", "ftp",
        ];
        let lines: Vec<String> = (0..80)
            .map(|i| {
                format!(
                    "sshd[{}]: Invalid user {} from 10.0.0.{}",
                    900 + i,
                    users[i % 8],
                    i
                )
            })
            .collect();
        assert_eq!(
            groups(&lines.iter().map(String::as_str).collect::<Vec<_>>()).len(),
            1
        );
    }

    #[test]
    fn tables_say_equal_things_once_and_keep_failed_rows() {
        let rows: Vec<Value> = (0..200).map(|i| serde_json::json!({"id": i, "region": "eu-1", "state": if i == 150 { "failed: disk full" } else { "ok" }})).collect();
        let text = serde_json::to_string(&rows).unwrap();
        let s = Store::default().shorten(&text, 1_200);
        assert_eq!(s.text.matches("eu-1").count(), 1);
        assert!(s.text.contains("150 | failed: disk full") && s.text.len() <= 1_200);
        assert!(s.left_out > 50);
    }
}
