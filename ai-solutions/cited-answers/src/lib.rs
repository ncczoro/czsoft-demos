//! Answers from a policy, with citations that are checked word for word.
//!
//! BM25 finds the passages most likely to hold the answer (accent-insensitive, no model needed).
//! The model answers only from those passages and quotes them. Code shows an answer only when at
//! least one quote is really in the passage it names; otherwise the customer is told the policy does
//! not say, and staff are asked.

use czai::llm::{self, Error, Llm};
use czai::search::Bm25;
use czai::text;
use serde_json::{Value, json};

#[derive(Clone, Debug)]
pub struct Passage {
    pub id: String,
    pub title: String,
    pub text: String,
}

/// Passages are the `## 1.1 Title` sections of the policy.
pub fn passages(markdown: &str) -> Vec<Passage> {
    let mut out: Vec<Passage> = Vec::new();
    for line in markdown.lines() {
        if let Some(head) = line.strip_prefix("## ") {
            let (id, title) = head.split_once(' ').unwrap_or((head, ""));
            out.push(Passage {
                id: id.into(),
                title: title.into(),
                text: String::new(),
            });
        } else if let Some(p) = out.last_mut()
            && !line.trim().is_empty()
        {
            p.text.push_str(line.trim());
            p.text.push(' ');
        }
    }
    for p in &mut out {
        p.text = p.text.trim().to_string();
    }
    out
}

pub fn policy() -> Vec<Passage> {
    passages(include_str!("../data/policy.md"))
}

pub struct Retriever {
    passages: Vec<Passage>,
    index: Bm25,
}

/// Below this BM25 score a passage shares only a stray word with the question.
/// It stops questions with nothing in common with the policy; the rest reach the model,
/// which may still say the passages do not answer.
pub const MIN_SCORE: f64 = 1.5;

/// Words customers type that the policy spells differently.
const SYNONYMS: &[(&str, &str)] = &[
    ("ship", "giao hàng"),
    ("freeship", "miễn phí giao hàng"),
    ("bh", "bảo hành"),
    ("dt", "điện thoại"),
    ("ck", "chuyển khoản"),
    ("hotline", "tổng đài"),
    ("refund", "hoàn tiền"),
];

/// The question with policy words added for the shorthand it uses.
pub fn expand(question: &str) -> String {
    let mut out = question.to_string();
    for word in czai::text::words(question) {
        if let Some((_, add)) = SYNONYMS.iter().find(|(w, _)| *w == word) {
            out.push(' ');
            out.push_str(add);
        }
    }
    out
}

impl Retriever {
    pub fn new(passages: Vec<Passage>) -> Self {
        let docs: Vec<String> = passages
            .iter()
            .map(|p| format!("{} {}", p.title, p.text))
            .collect();
        Retriever {
            index: Bm25::new(&docs),
            passages,
        }
    }

    pub fn top(&self, question: &str, k: usize) -> Vec<&Passage> {
        self.scored(question, k)
            .into_iter()
            .map(|(p, _)| p)
            .collect()
    }

    /// The best `k` passages above [`MIN_SCORE`], with their scores.
    pub fn scored(&self, question: &str, k: usize) -> Vec<(&Passage, f64)> {
        self.index
            .search(&expand(question), k)
            .into_iter()
            .filter(|(_, s)| *s >= MIN_SCORE)
            .map(|(i, s)| (&self.passages[i], s))
            .collect()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Reply {
    Answer {
        text: String,
        citations: Vec<(String, String)>,
    },
    NotInPolicy,
    /// The model answered but no quote checked out: not shown to the customer.
    Unverified(String),
}

/// The schema lists the ids of the passages shown, so the model can only cite one of them.
fn schema(ids: &[&str]) -> Value {
    json!({
        "type": "object",
        "properties": {
            "found": {"type": "boolean"},
            "answer": {"type": "string"},
            "citations": {"type": "array", "items": {
                "type": "object",
                "properties": {"passage_id": {"type": "string", "enum": ids}, "quote": {"type": "string"}},
                "required": ["passage_id", "quote"],
                "additionalProperties": false
            }}
        },
        "required": ["found", "answer", "citations"],
        "additionalProperties": false
    })
}

const SYSTEM: &str = "You answer customers' questions using only the policy passages given. Answer in the customer's language, \
in one or two sentences. Cite every passage you use: its id (the number in brackets) and a short quote copied exactly from its text. If the passages do not \
answer the question, set found to false and leave answer empty. Never use outside knowledge.";

pub fn ask(llm: &dyn Llm, retriever: &Retriever, question: &str) -> Result<Reply, Error> {
    let found = retriever.top(question, 3);
    if found.is_empty() {
        return Ok(Reply::NotInPolicy);
    }
    let mut prompt = String::from("Policy passages:\n");
    for p in &found {
        prompt.push_str(&format!("[{}] {}: {}\n", p.id, p.title, p.text));
    }
    prompt.push_str(&format!("\nQuestion: {question}"));
    let ids: Vec<&str> = found.iter().map(|p| p.id.as_str()).collect();
    let v = match llm::ask_json(llm, SYSTEM, &prompt, &schema(&ids)) {
        Ok(v) => v,
        // An answer that breaks the schema (say, a made-up passage id) goes to staff, not the customer.
        Err(Error::Invalid(why)) => return Ok(Reply::Unverified(why)),
        Err(e) => return Err(e),
    };
    if !v["found"].as_bool().unwrap_or(false) {
        return Ok(Reply::NotInPolicy);
    }
    let citations: Vec<(String, String)> = v["citations"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| {
            let id = c["passage_id"].as_str()?.to_string();
            let quote = c["quote"].as_str()?.to_string();
            let passage = found.iter().find(|p| p.id == id)?;
            // The prompt shows "Title: text", so a quote may start with the title.
            text::contains_quote(&format!("{}: {}", passage.title, passage.text), &quote)
                .then_some((id, quote))
        })
        .collect();
    let answer = without_inline_citations(v["answer"].as_str().unwrap_or_default());
    if citations.is_empty() || answer.is_empty() {
        return Ok(Reply::Unverified(answer));
    }
    Ok(Reply::Answer {
        text: answer,
        citations,
    })
}

/// Small models sometimes repeat "[2.1] quote" inside the answer; the citations are shown separately.
fn without_inline_citations(answer: &str) -> String {
    let cut = answer
        .char_indices()
        .find(|&(i, c)| c == '[' && answer[i + 1..].starts_with(|d: char| d.is_ascii_digit()))
        .map_or(answer.len(), |(i, _)| i);
    answer[..cut].trim().to_string()
}

pub fn questions() -> Vec<(String, String)> {
    let raw: Value =
        serde_json::from_str(include_str!("../data/questions.json")).expect("questions.json");
    raw.as_array()
        .expect("array")
        .iter()
        .map(|q| {
            (
                q["q"].as_str().unwrap_or_default().to_string(),
                q["passage"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    #[test]
    fn splits_the_policy_into_passages() {
        let p = policy();
        assert_eq!(p.len(), 13);
        assert_eq!(p[4].id, "2.1");
        assert!(p[4].text.contains("24 tháng"));
    }

    #[test]
    fn retrieval_finds_the_right_passage_for_most_questions() {
        let r = Retriever::new(policy());
        let answerable: Vec<_> = questions()
            .into_iter()
            .filter(|(_, p)| !p.is_empty())
            .collect();
        let hits = answerable
            .iter()
            .filter(|(q, p)| r.top(q, 3).iter().any(|x| &x.id == p))
            .count();
        assert!(hits >= 11, "hit@3 {hits}/{}", answerable.len());
    }

    #[test]
    fn inline_citations_are_trimmed_from_the_answer() {
        assert_eq!(
            without_inline_citations("Tủ lạnh được bảo hành 24 tháng. [2.1] 'Tivi, tủ lạnh…'"),
            "Tủ lạnh được bảo hành 24 tháng."
        );
        assert_eq!(
            without_inline_citations("Có [đơn từ 3 triệu]."),
            "Có [đơn từ 3 triệu]."
        );
    }

    #[test]
    fn shorthand_finds_the_policy_wording() {
        let r = Retriever::new(policy());
        assert_eq!(
            r.top("Đơn 300 nghìn có phải trả phí ship không?", 1)[0].id,
            "3.1"
        );
    }

    #[test]
    fn unrelated_questions_never_reach_the_model() {
        let r = Retriever::new(policy());
        let llm = Scripted::new();
        assert_eq!(
            ask(&llm, &r, "Ai đoạt giải Oscar năm ngoái?").unwrap(),
            Reply::NotInPolicy
        );
        assert!(llm.requests().is_empty());
    }

    #[test]
    fn answers_are_shown_only_with_a_real_quote() {
        let r = Retriever::new(policy());
        let llm = Scripted::new()
            .json(json!({"found": true, "answer": "Điện thoại được bảo hành 12 tháng.", "citations": [{"passage_id": "2.1", "quote": "Điện thoại và máy tính bảng được bảo hành 12 tháng."}]}))
            .json(json!({"found": true, "answer": "Điện thoại được bảo hành 36 tháng.", "citations": [{"passage_id": "2.1", "quote": "Điện thoại được bảo hành 36 tháng."}]}));
        let good = ask(&llm, &r, "Mua điện thoại được bảo hành bao lâu?").unwrap();
        assert!(matches!(good, Reply::Answer { .. }));
        let invented = ask(&llm, &r, "Mua điện thoại được bảo hành bao lâu?").unwrap();
        assert!(matches!(invented, Reply::Unverified(_)));
    }

    #[test]
    fn the_model_can_only_cite_passages_it_was_shown() {
        let r = Retriever::new(policy());
        let llm = Scripted::new().json(json!({"found": true, "answer": "Có.", "citations": [{"passage_id": "9.9", "quote": "Có"}]}));
        // A made-up id fails the schema, so the answer never reaches the customer.
        assert!(matches!(
            ask(&llm, &r, "Có trả góp không lãi suất không?").unwrap(),
            Reply::Unverified(_)
        ));
        let sent = &llm.requests()[0];
        let ids = &sent.schema.as_ref().unwrap()["properties"]["citations"]["items"]["properties"]
            ["passage_id"]["enum"];
        assert_eq!(ids[0], "3.3");
    }
}
