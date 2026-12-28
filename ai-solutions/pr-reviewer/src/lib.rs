//! Reviews a code change: a few sure rules first, then a language model that has to prove what it says.
//!
//! Review bots lose their readers by commenting on everything. This one takes one block of the change at a
//! time and asks six small questions, each about one kind of mistake. It accepts at most one mistake per
//! block, only on a line the change has added. Then it asks whether the remark objects to anything at all,
//! and once more whether the program would really go wrong. What fails there is never shown.

use czai::llm::{self, Error, Llm};
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// Number in the new file; `None` for removed lines.
    pub number: Option<usize>,
    pub added: bool,
    pub text: String,
}

/// One changed block of one file.
#[derive(Clone, Debug)]
pub struct Block {
    pub file: String,
    pub lines: Vec<Line>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub file: String,
    pub line: usize,
    pub text: String,
    /// Found by a fixed rule, not by the model.
    pub sure: bool,
}

/// Reads a unified diff, as `git diff` prints it.
pub fn blocks(diff: &str) -> Vec<Block> {
    static HEAD: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^@@ -\d+(?:,\d+)? \+(\d+)").expect("a pattern"));
    let mut out: Vec<Block> = Vec::new();
    let (mut file, mut next) = (String::new(), 0);
    for l in diff.lines() {
        if let Some(name) = l.strip_prefix("+++ ") {
            file = name.trim_start_matches("b/").into();
        } else if let Some(m) = HEAD.captures(l) {
            next = m[1].parse().unwrap_or(1);
            out.push(Block {
                file: file.clone(),
                lines: vec![],
            });
        } else if let Some(b) = out.last_mut() {
            let (added, removed) = (l.starts_with('+'), l.starts_with('-'));
            if l.starts_with("---")
                || l.starts_with("diff ")
                || l.starts_with("index ")
                || l.starts_with('\\')
            {
                continue;
            }
            b.lines.push(Line {
                number: (!removed).then_some(next),
                added,
                text: l.get(1..).unwrap_or_default().into(),
            });
            next += usize::from(!removed);
        }
    }
    out
}

/// Things that are wrong whatever the program does. No model needed, no doubt allowed.
pub fn rules(b: &Block) -> Vec<Finding> {
    static RULES: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
        [
            (r#"(?i)(password|passwd|secret|api_?key|token)["']?\s*[:=]\s*["'][^"'\s$<{]{8,}["']"#, "A password or key is written into the code. Anyone with the repository can read it."),
            (r"AKIA[0-9A-Z]{16}|ghp_[A-Za-z0-9]{36}|-----BEGIN [A-Z ]*PRIVATE KEY", "A key is written into the code. Anyone with the repository can read it."),
            (r"^(<{7} |={7}$|>{7} )", "A merge was not finished: this line is left over from the conflict."),
            (r"(?i)verify\s*=\s*False|rejectUnauthorized\s*:\s*false|InsecureSkipVerify\s*:\s*true|danger_accept_invalid_certs\(true\)", "Certificates are not checked, so anyone on the way can read and change the traffic."),
            (r"\b(it|test|describe)\.only\(|\bfdescribe\(|\bfit\(", "Only this test will run; all others are skipped without a word."),
            (r"\bdebugger;|\bdbg!\(|\bbreakpoint\(\)", "A debugging aid was left in."),
        ]
        .map(|(p, t)| (Regex::new(p).expect("a pattern"), t))
        .to_vec()
    });
    b.lines
        .iter()
        .filter(|l| l.added)
        .filter_map(|l| {
            let (_, text) = RULES.iter().find(|(r, _)| r.is_match(&l.text))?;
            Some(Finding {
                file: b.file.clone(),
                line: l.number?,
                text: text.to_string(),
                sure: true,
            })
        })
        .collect()
}

fn show(b: &Block) -> String {
    let mut out = format!("File {}\n", b.file);
    for l in &b.lines {
        let sign = match (l.added, l.number) {
            (true, _) => '+',
            (_, None) => '-',
            _ => ' ',
        };
        out.push_str(&format!(
            "{:>4} {sign} {}\n",
            l.number.map_or(String::new(), |n| n.to_string()),
            l.text
        ));
    }
    out
}

const SYSTEM: &str = "You review a small change to a program. Lines with + are new, lines with - are gone. \
You look for mistakes that make the program give wrong results, crash, lose data or let strangers in. \
Style, names, missing comments and missing tests are not mistakes.";

/// One small question for each kind of mistake that slips through most often, the gravest first.
/// Asked together, a small model sees the first one and forgets the rest.
pub const QUESTIONS: [&str; 6] = [
    "Does text that somebody outside can choose go into a query, a command, a path or a page as part of its text, instead of as a parameter?",
    "Is something started here and not finished on every way out: a lock, a file, a connection, a transaction, or an asynchronous call whose result is used without waiting for it?",
    "Does a condition let through the wrong ones, compared with what the names and the text around it say?",
    "Can a list, a text or a number be empty, missing or zero here, so that the new lines crash or divide by zero?",
    "Does a loop, an index, a page or a part of a date begin or end one too early or too late, given where this language begins to count?",
    "Is one name used where another was clearly meant, or a value in the wrong unit?",
];

fn first_look(llm: &dyn Llm, b: &Block, question: &str) -> Result<Option<Finding>, Error> {
    let numbers: Vec<usize> = b
        .lines
        .iter()
        .filter(|l| l.added)
        .filter_map(|l| l.number)
        .collect();
    let schema = json!({
        "type": "object",
        "properties": {
            "because": {"type": "string", "maxLength": 220},
            "line": {"type": "integer"},
            "yes": {"type": "boolean"},
        },
        "required": ["because", "line", "yes"],
        "additionalProperties": false,
    });
    let user = format!(
        "{}\nQuestion: {question}\nbecause: what the new lines do about this, in one or two sentences.\nline: the number of the new line it is about, or 0.\nyes: true only if this really goes wrong in the new lines.",
        show(b)
    );
    let v: Value = match llm::ask_json(llm, SYSTEM, &user, &schema) {
        Ok(v) => v,
        Err(Error::Invalid(_)) => return Ok(None),
        Err(e) => return Err(e),
    };
    let line = v["line"].as_u64().unwrap_or(0) as usize;
    let text = v["because"].as_str().unwrap_or_default().trim().to_string();
    // A remark about a line that the change has not touched is not about the change.
    let valid = v["yes"] == true && numbers.contains(&line) && !text.is_empty();
    Ok(valid.then(|| Finding {
        file: b.file.clone(),
        line,
        text,
        sure: false,
    }))
}

/// A long answer is cut off at its limit. The part that matters may be the last one, so it stays and shows
/// that something is missing.
fn marked(text: &str) -> String {
    if text.ends_with(['.', '!', '?']) {
        return text.to_string();
    }
    format!("{} …", text.trim_end_matches([',', ';', ':', ' ']))
}

/// "This check avoids a crash" is true, and praise. Only a remark that says something goes wrong is a finding.
fn objects(llm: &dyn Llm, remark: &str) -> Result<bool, Error> {
    let schema = json!({
        "type": "object",
        "properties": {
            "because": {"type": "string", "maxLength": 160},
            "yes": {"type": "boolean"},
        },
        "required": ["because", "yes"],
        "additionalProperties": false,
    });
    let user = format!(
        "A remark about new lines in a program:\n\"{remark}\"\n\nDoes the remark say that the program does something wrong? \
         If it says that the program does the right thing, takes care of a case or prevents a problem, the answer is no."
    );
    match llm::ask_json(llm, "You read remarks about programs.", &user, &schema) {
        Ok(v) => Ok(v["yes"] == true),
        Err(Error::Invalid(_)) => Ok(false),
        Err(e) => Err(e),
    }
}

/// Asks again, without telling that the remark is the model's own.
fn second_look(llm: &dyn Llm, b: &Block, f: &Finding) -> Result<bool, Error> {
    let schema = json!({
        "type": "object",
        "properties": {
            "because": {"type": "string", "maxLength": 260},
            "yes": {"type": "boolean"},
        },
        "required": ["because", "yes"],
        "additionalProperties": false,
    });
    let user = format!(
        "{}\nA colleague says about line {}: \"{}\"\nIs the colleague right that this really goes wrong with the code as shown? \
         Name an input for which it goes wrong. If the code already takes care of it, or it is a matter of taste, the answer is no.",
        show(b),
        f.line,
        f.text
    );
    match llm::ask_json(llm, SYSTEM, &user, &schema) {
        Ok(v) => Ok(v["yes"] == true),
        Err(Error::Invalid(_)) => Ok(false),
        Err(e) => Err(e),
    }
}

pub struct Review {
    pub findings: Vec<Finding>,
    /// Remarks that the two questions about them threw out.
    pub withdrawn: usize,
}

pub fn review(llm: &dyn Llm, diff: &str) -> Result<Review, Error> {
    let mut out = Review {
        findings: vec![],
        withdrawn: 0,
    };
    for b in blocks(diff) {
        let sure = rules(&b);
        if !sure.is_empty() {
            out.findings.extend(sure);
            continue;
        }
        if !b.lines.iter().any(|l| l.added) {
            continue;
        }
        for question in QUESTIONS {
            let Some(f) = first_look(llm, &b, question)? else {
                continue;
            };
            if objects(llm, &f.text)? && second_look(llm, &b, &f)? {
                let text = marked(&f.text);
                out.findings.push(Finding { text, ..f });
                break;
            }
            out.withdrawn += 1;
        }
    }
    Ok(out)
}

/// The usual way: "review this change and list the problems".
pub fn in_one_go(llm: &dyn Llm, diff: &str) -> Result<Vec<Finding>, Error> {
    let schema = json!({
        "type": "object",
        "properties": {"problems": {"type": "array", "maxItems": 5, "items": {
            "type": "object",
            "properties": {"line": {"type": "integer"}, "problem": {"type": "string", "maxLength": 200}},
            "required": ["line", "problem"],
            "additionalProperties": false,
        }}},
        "required": ["problems"],
        "additionalProperties": false,
    });
    let numbered: String = blocks(diff).iter().map(show).collect();
    let v = match llm::ask_json(
        llm,
        "You are a careful code reviewer.",
        &format!("Review this change and list the problems with their line numbers.\n\n{numbered}"),
        &schema,
    ) {
        Ok(v) => v,
        Err(Error::Invalid(_)) => return Ok(vec![]),
        Err(e) => return Err(e),
    };
    Ok(v["problems"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|p| Finding {
            file: String::new(),
            line: p["line"].as_u64().unwrap_or(0) as usize,
            text: p["problem"].as_str().unwrap_or_default().into(),
            sure: false,
        })
        .collect())
}

pub struct Sample {
    pub name: &'static str,
    pub diff: &'static str,
    /// Lines on which a remark about the planted mistake may stand; empty when the change is fine.
    pub lines: &'static [usize],
}

#[path = "samples.rs"]
mod samples;
pub use samples::{SAMPLES, UNSEEN};

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    const DIFF: &str = "diff --git a/cart.py b/cart.py\n--- a/cart.py\n+++ b/cart.py\n@@ -10,4 +10,5 @@ def total(items):\n     sum = 0\n-    for i in items:\n+    for i in items[1:]:\n         sum += i.price\n+    print(sum)\n     return sum\n";

    fn found(line: usize) -> Value {
        json!({"because": "The first item is left out.", "line": line, "yes": true})
    }

    /// The remaining questions find nothing.
    fn nothing(mut llm: Scripted, times: usize) -> Scripted {
        for _ in 0..times {
            llm = llm.json(json!({"because": "", "line": 0, "yes": false}));
        }
        llm
    }

    #[test]
    fn lines_get_their_number_in_the_new_file() {
        let b = blocks(DIFF);
        let added: Vec<_> = b[0]
            .lines
            .iter()
            .filter(|l| l.added)
            .map(|l| (l.number.unwrap(), l.text.trim()))
            .collect();
        assert_eq!(
            (b[0].file.as_str(), added),
            (
                "cart.py",
                vec![(11, "for i in items[1:]:"), (13, "print(sum)")]
            )
        );
    }

    #[test]
    fn a_remark_that_was_cut_off_says_so() {
        assert_eq!(
            marked("It divides by the length. If the list is empty, this crashes or,"),
            "It divides by the length. If the list is empty, this crashes or …"
        );
        assert_eq!(
            marked("Two sentences. Both whole."),
            "Two sentences. Both whole."
        );
    }

    #[test]
    fn a_remark_must_stand_on_a_new_line_and_survive_the_question() {
        let yes = json!({"because": "", "yes": true});
        let no = json!({"because": "", "yes": false});
        let r = review(
            &Scripted::new()
                .json(found(11))
                .json(yes.clone())
                .json(yes.clone()),
            DIFF,
        )
        .unwrap();
        assert_eq!((r.findings.len(), r.findings[0].line), (1, 11));
        let r = review(
            &nothing(
                Scripted::new().json(found(11)).json(yes).json(no.clone()),
                5,
            ),
            DIFF,
        )
        .unwrap();
        assert_eq!((r.findings.len(), r.withdrawn), (0, 1));
        // Praise is not a finding; the last question is not even asked.
        let r = review(&nothing(Scripted::new().json(found(11)).json(no), 5), DIFF).unwrap();
        assert_eq!((r.findings.len(), r.withdrawn), (0, 1));
        // Line 12 was there before; the second question is not even asked.
        let r = review(&nothing(Scripted::new().json(found(12)), 5), DIFF).unwrap();
        assert_eq!((r.findings.len(), r.withdrawn), (0, 0));
    }

    #[test]
    fn keys_and_unfinished_merges_need_no_model() {
        let diff = |line: &str| format!("+++ b/a.js\n@@ -1,1 +1,2 @@\n const a = 1;\n+{line}\n");
        for bad in [
            "const apiKey = \"live-9f8a7b6c5d4e\";",
            "<<<<<<< main",
            "agent({ rejectUnauthorized: false })",
            "it.only('adds', () => {",
            "debugger;",
        ] {
            let r = review(&Scripted::new(), &diff(bad)).unwrap();
            assert!(
                r.findings.len() == 1 && r.findings[0].sure && r.findings[0].line == 2,
                "{bad}"
            );
        }
        // Read from the environment, or a word in a text: fine.
        for good in [
            "const apiKey = process.env.API_KEY;",
            "label: \"Password: at least 12 letters\"",
        ] {
            assert!(rules(&blocks(&diff(good))[0]).is_empty(), "{good}");
        }
    }

    #[test]
    fn samples_are_readable_diffs() {
        for s in SAMPLES.iter().chain(&UNSEEN) {
            let added: Vec<usize> = blocks(s.diff)
                .iter()
                .flat_map(|b| b.lines.iter().filter(|l| l.added).filter_map(|l| l.number))
                .collect();
            assert!(
                !added.is_empty() && s.lines.iter().all(|l| added.contains(l)),
                "{}: {added:?}",
                s.name
            );
        }
    }
}
