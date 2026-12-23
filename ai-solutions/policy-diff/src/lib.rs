//! What changed between two versions of a contract, and what it means for us.
//!
//! Code finds every change: clauses are matched by name (so renumbering is not a change), sentences
//! by a longest-common-subsequence diff, and rewritten sentences are paired by similarity. The model
//! only explains each change and says whether it is better or worse for us. A change the model skips
//! is still listed, and a summary that mentions a number not in the change is flagged.

use czai::llm::{self, Error, Llm};
use czai::text;
use serde_json::{Value, json};
use std::collections::HashSet;

#[derive(Clone, Debug)]
pub struct Clause {
    pub title: String,
    pub sentences: Vec<String>,
}

/// `# Title` and the lines before the first `## ` heading form a clause called "(đầu văn bản)".
pub fn parse(doc: &str) -> Vec<Clause> {
    let mut clauses = vec![Clause {
        title: "(đầu văn bản)".into(),
        sentences: vec![],
    }];
    for line in doc.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(title) = line.strip_prefix("## ") {
            clauses.push(Clause {
                title: title.into(),
                sentences: vec![],
            });
        } else {
            let line = line.trim_start_matches("# ");
            clauses
                .last_mut()
                .expect("clause")
                .sentences
                .extend(text::sentences(line));
        }
    }
    clauses
}

/// "Điều 3. Thanh toán" -> "thanh toan": clauses keep their identity when renumbered.
fn clause_key(title: &str) -> String {
    let words = text::words(title);
    let skip = if words.first().map(String::as_str) == Some("dieu") {
        2
    } else {
        0
    };
    words[skip.min(words.len())..].join(" ")
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Changed,
    Added,
    Removed,
}

#[derive(Clone, Debug)]
pub struct Change {
    pub id: usize,
    pub clause: String,
    pub kind: Kind,
    pub old: String,
    pub new: String,
}

fn same(a: &str, b: &str) -> bool {
    text::words(a) == text::words(b) && text::numbers_in(a) == text::numbers_in(b)
}

/// Longest common subsequence of equal sentences: indices kept from `a` and `b`.
fn lcs(a: &[String], b: &[String]) -> Vec<(usize, usize)> {
    let mut t = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            t[i][j] = if same(&a[i], &b[j]) {
                t[i + 1][j + 1] + 1
            } else {
                t[i + 1][j].max(t[i][j + 1])
            };
        }
    }
    let (mut i, mut j, mut out) = (0, 0, vec![]);
    while i < a.len() && j < b.len() {
        if same(&a[i], &b[j]) {
            out.push((i, j));
            i += 1;
            j += 1;
        } else if t[i + 1][j] >= t[i][j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    out
}

fn trigram_similarity(a: &str, b: &str) -> f64 {
    let g = |s: &str| text::char_ngrams(s, 3).into_iter().collect::<HashSet<_>>();
    text::jaccard(&g(a), &g(b))
}

/// Sentences changed within one clause.
fn diff_clause(title: &str, old: &[String], new: &[String], out: &mut Vec<Change>) {
    let kept = lcs(old, new);
    let mut removed: Vec<usize> = (0..old.len())
        .filter(|i| !kept.iter().any(|k| k.0 == *i))
        .collect();
    let mut added: Vec<usize> = (0..new.len())
        .filter(|j| !kept.iter().any(|k| k.1 == *j))
        .collect();
    // Pair rewritten sentences, most similar first.
    let mut pairs = vec![];
    for &i in &removed {
        for &j in &added {
            pairs.push((trigram_similarity(&old[i], &new[j]), i, j));
        }
    }
    pairs.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut changed = vec![];
    for (sim, i, j) in pairs {
        if removed.contains(&i)
            && added.contains(&j)
            && (sim >= 0.3 || removed.len() == 1 && added.len() == 1)
        {
            changed.push((i, j));
            removed.retain(|&x| x != i);
            added.retain(|&x| x != j);
        }
    }
    changed.sort();
    let mut push = |kind, old: String, new: String| {
        out.push(Change {
            id: out.len() + 1,
            clause: title.into(),
            kind,
            old,
            new,
        })
    };
    for (i, j) in changed {
        push(Kind::Changed, old[i].clone(), new[j].clone());
    }
    for i in removed {
        push(Kind::Removed, old[i].clone(), String::new());
    }
    for j in added {
        push(Kind::Added, String::new(), new[j].clone());
    }
}

/// Every change between two versions, in the order of the new version.
pub fn diff(old_doc: &str, new_doc: &str) -> Vec<Change> {
    let (old, new) = (parse(old_doc), parse(new_doc));
    let mut out = Vec::new();
    for clause in &new {
        match old
            .iter()
            .find(|o| clause_key(&o.title) == clause_key(&clause.title))
        {
            Some(before) => diff_clause(
                &clause.title,
                &before.sentences,
                &clause.sentences,
                &mut out,
            ),
            None => diff_clause(&clause.title, &[], &clause.sentences, &mut out),
        }
    }
    for clause in old.iter().filter(|o| {
        !new.iter()
            .any(|n| clause_key(&n.title) == clause_key(&o.title))
    }) {
        diff_clause(&clause.title, &clause.sentences, &[], &mut out);
    }
    out
}

#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    BetterForUs,
    WorseForUs,
    Neutral,
}

#[derive(Clone, Debug)]
pub struct Explained {
    pub change: Change,
    pub summary: Option<String>,
    pub effect: Option<Effect>,
    /// Set when the summary mentions a number the change does not contain.
    pub warning: Option<String>,
}

/// One required property per change ("change_3"), so the model must explain every change: with an
/// array, small models under a JSON grammar often return an empty list.
fn schema(changes: &[Change]) -> Value {
    let note = json!({
        "type": "object",
        "properties": {
            "summary": {"type": "string"},
            "effect": {"type": "string", "enum": ["better_for_us", "worse_for_us", "neutral"]}
        },
        "required": ["summary", "effect"],
        "additionalProperties": false
    });
    let keys: Vec<String> = changes.iter().map(|c| format!("change_{}", c.id)).collect();
    let properties: serde_json::Map<String, Value> =
        keys.iter().map(|k| (k.clone(), note.clone())).collect();
    json!({"type": "object", "properties": properties, "required": keys, "additionalProperties": false})
}

pub fn system_prompt(us: &str) -> String {
    format!(
        "You review a new version of a contract for {us}. For each numbered change, write one short Vietnamese sentence saying \
what changed in practice, and whether it is better_for_us, worse_for_us or neutral for {us}. A change of wording that \
keeps the meaning is neutral. Use only the numbers that appear in the change."
    )
}

pub fn explain(llm: &dyn Llm, changes: &[Change], us: &str) -> Result<Vec<Explained>, Error> {
    let mut prompt = String::from("Changes:\n");
    for c in changes {
        match c.kind {
            Kind::Changed => prompt.push_str(&format!(
                "{}. [{}] BEFORE: {} AFTER: {}\n",
                c.id, c.clause, c.old, c.new
            )),
            Kind::Added => prompt.push_str(&format!("{}. [{}] ADDED: {}\n", c.id, c.clause, c.new)),
            Kind::Removed => {
                prompt.push_str(&format!("{}. [{}] REMOVED: {}\n", c.id, c.clause, c.old))
            }
        }
    }
    let v = match llm::ask_json(llm, &system_prompt(us), &prompt, &schema(changes)) {
        Ok(v) => v,
        // An answer that breaks the schema explains nothing; every change is still listed.
        Err(Error::Invalid(_)) => Value::Null,
        Err(e) => return Err(e),
    };
    Ok(changes
        .iter()
        .map(|c| {
            let note = v.get(format!("change_{}", c.id));
            let summary = note
                .and_then(|n| n["summary"].as_str())
                .map(str::to_string)
                .filter(|s| !s.trim().is_empty());
            let effect = note.and_then(|n| match n["effect"].as_str() {
                Some("better_for_us") => Some(Effect::BetterForUs),
                Some("worse_for_us") => Some(Effect::WorseForUs),
                Some("neutral") => Some(Effect::Neutral),
                _ => None,
            });
            let allowed: Vec<f64> = text::numbers_in(&format!("{} {} {}", c.clause, c.old, c.new));
            let warning = summary.as_deref().and_then(|s| {
                let stray: Vec<String> = text::numbers_in(s)
                    .into_iter()
                    .filter(|n| !allowed.iter().any(|a| (a - n).abs() < 1e-9))
                    .map(|n| n.to_string())
                    .collect();
                (!stray.is_empty())
                    .then(|| format!("mentions {} not in the change", stray.join(", ")))
            });
            Explained {
                change: c.clone(),
                summary,
                effect,
                warning,
            }
        })
        .collect())
}

pub fn versions() -> (&'static str, &'static str) {
    (include_str!("../data/v1.md"), include_str!("../data/v2.md"))
}

pub fn expected() -> Vec<(String, Effect)> {
    let raw: Value =
        serde_json::from_str(include_str!("../data/expected.json")).expect("expected.json");
    raw["changes"]
        .as_array()
        .expect("changes")
        .iter()
        .map(|c| {
            let effect = match c["effect"].as_str() {
                Some("better_for_us") => Effect::BetterForUs,
                Some("worse_for_us") => Effect::WorseForUs,
                _ => Effect::Neutral,
            };
            (
                c["contains"].as_str().unwrap_or_default().to_string(),
                effect,
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    #[test]
    fn finds_every_change_and_nothing_else() {
        let (v1, v2) = versions();
        let changes = diff(v1, v2);
        assert_eq!(changes.len(), 8, "{changes:#?}");
        for (needle, _) in expected() {
            assert!(
                changes
                    .iter()
                    .any(|c| c.old.contains(&needle) || c.new.contains(&needle)),
                "{needle}"
            );
        }
        assert!(
            !changes.iter().any(|c| c.clause.contains("Chấm dứt")),
            "unchanged clause listed"
        );
    }

    #[test]
    fn rewritten_sentences_are_paired_not_listed_twice() {
        let (v1, v2) = versions();
        let changes = diff(v1, v2);
        let payment: Vec<_> = changes
            .iter()
            .filter(|c| c.clause.contains("Thanh toán"))
            .collect();
        assert_eq!(payment.len(), 2);
        assert!(payment.iter().all(|c| c.kind == Kind::Changed));
        let removed: Vec<_> = changes.iter().filter(|c| c.kind == Kind::Removed).collect();
        assert_eq!(removed.len(), 1);
        assert!(removed[0].old.contains("Miễn phí giao hàng"));
    }

    #[test]
    fn renumbered_clauses_are_not_changes() {
        let old = "## Điều 1. Giá\nGiá cố định.\n## Điều 2. Thanh toán\nTrả trong 30 ngày.";
        let new = "## Điều 1. Thanh toán\nTrả trong 30 ngày.\n## Điều 2. Giá\nGiá cố định.";
        assert!(diff(old, new).is_empty());
    }

    #[test]
    fn stray_numbers_in_a_summary_are_flagged() {
        let (v1, v2) = versions();
        let changes = diff(v1, v2);
        let mut answer = serde_json::Map::new();
        for c in &changes {
            answer.insert(
                format!("change_{}", c.id),
                json!({"summary": "Đổi câu chữ.", "effect": "neutral"}),
            );
        }
        let pay = changes
            .iter()
            .find(|c| c.new.contains("45 ngày"))
            .unwrap()
            .id;
        answer.insert(format!("change_{pay}"), json!({"summary": "Hạn thanh toán dài hơn: 60 ngày thay vì 30.", "effect": "better_for_us"}));
        let llm = Scripted::new().json(Value::Object(answer));
        let out = explain(&llm, &changes, "bên mua").unwrap();
        let explained = out.iter().find(|e| e.change.id == pay).unwrap();
        assert!(explained.warning.as_deref().unwrap().contains("60"));
        assert_eq!(out.iter().filter(|e| e.warning.is_some()).count(), 1);
    }

    #[test]
    fn an_incomplete_answer_still_lists_every_change() {
        let (v1, v2) = versions();
        let changes = diff(v1, v2);
        let llm =
            Scripted::new().json(json!({"change_1": {"summary": "Năm mới.", "effect": "neutral"}}));
        let out = explain(&llm, &changes, "bên mua").unwrap();
        assert_eq!(out.len(), changes.len());
        assert!(out.iter().all(|e| e.summary.is_none()));
    }
}
