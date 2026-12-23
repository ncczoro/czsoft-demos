//! Action items from a meeting transcript: who does what, by when.
//!
//! The model lists the tasks, picks the owner from the participants and copies the words that set the
//! deadline ("trước thứ Sáu tuần này"). Code checks the quote is in the transcript and turns the words
//! into a date counted from the meeting day. Words it cannot turn into one date are flagged, not guessed.

use czai::date::{Date, days_in_month};
use czai::llm::{self, Error, Llm};
use czai::text;
use serde_json::{Value, json};

pub struct Meeting {
    pub title: String,
    pub date: Date,
    pub participants: Vec<String>,
    pub transcript: String,
}

pub fn meetings() -> Vec<Meeting> {
    let raw: Value =
        serde_json::from_str(include_str!("../data/meetings.json")).expect("meetings.json");
    raw.as_array()
        .expect("array")
        .iter()
        .map(|m| Meeting {
            title: m["title"].as_str().unwrap_or_default().into(),
            date: Date::parse(m["date"].as_str().unwrap_or_default()).expect("date"),
            participants: m["participants"]
                .as_array()
                .expect("participants")
                .iter()
                .filter_map(|p| p.as_str().map(str::to_string))
                .collect(),
            transcript: m["transcript"].as_str().unwrap_or_default().into(),
        })
        .collect()
}

const WEEKDAYS: &[(&str, u32)] = &[
    ("thu hai", 0),
    ("thu ba", 1),
    ("thu tu", 2),
    ("thu nam", 3),
    ("thu sau", 4),
    ("thu bay", 5),
    ("chu nhat", 6),
];

/// Turns deadline words into a date, counting from the meeting day. `None` when the words do not fix
/// one date ("tuần sau", "sau Tết"): a person should ask.
pub fn resolve_due(words: &str, meeting: Date) -> Option<Date> {
    let w = text::words(words).join(" ");
    let padded = format!(" {w} ");
    let has = |s: &str| padded.contains(&format!(" {s} "));
    if has("hom nay") || has("trong ngay") || has("sang nay") || has("chieu nay") || has("toi nay")
    {
        return Some(meeting);
    }
    // "mai" alone also means tomorrow, but only at the start: "Hoa Mai" is a name.
    if has("ngay mai") || w == "mai" || w.starts_with("mai ") {
        return Some(meeting.add_days(1));
    }
    if has("ngay kia") {
        return Some(meeting.add_days(2));
    }
    // "trong 3 ngày", "sau 3 ngày", "3 ngày nữa"
    let tokens: Vec<&str> = w.split(' ').collect();
    for (i, t) in tokens.iter().enumerate() {
        if let Ok(n) = t.parse::<i64>()
            && tokens.get(i + 1) == Some(&"ngay")
            && (i > 0 && matches!(tokens[i - 1], "trong" | "sau")
                || tokens.get(i + 2) == Some(&"nua"))
        {
            return Some(meeting.add_days(n));
        }
    }
    // "ngày 8/1", "8/1/2027"
    for t in words.split(|c: char| c.is_whitespace() || c == ',' || c == '.') {
        let parts: Vec<&str> = t.split('/').collect();
        if parts.len() >= 2
            && parts
                .iter()
                .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
        {
            let day: u32 = parts[0].parse().ok()?;
            let month: u32 = parts[1].parse().ok()?;
            if let Some(year) = parts.get(2).and_then(|y| y.parse::<i32>().ok()) {
                return Date::new(year, month, day);
            }
            let this_year = Date::new(meeting.year, month, day)?;
            return if this_year.days() >= meeting.days() {
                Some(this_year)
            } else {
                Date::new(meeting.year + 1, month, day)
            };
        }
    }
    if has("cuoi thang") {
        let (y, m) = if has("thang sau") {
            if meeting.month == 12 {
                (meeting.year + 1, 1)
            } else {
                (meeting.year, meeting.month + 1)
            }
        } else {
            (meeting.year, meeting.month)
        };
        return Date::new(y, m, days_in_month(y, m));
    }
    for (name, day) in WEEKDAYS {
        if has(name) {
            let monday = meeting.add_days(-i64::from(meeting.weekday()));
            let this_week = monday.add_days(i64::from(*day));
            if has("tuan sau") || has("tuan toi") {
                return Some(this_week.add_days(7));
            }
            if has("tuan nay") || this_week.days() >= meeting.days() {
                return Some(this_week);
            }
            return Some(this_week.add_days(7));
        }
    }
    None
}

#[derive(Clone, Debug, PartialEq)]
pub enum Due {
    On(Date),
    /// Deadline words that do not fix a date.
    Unclear(String),
    None,
}

#[derive(Clone, Debug)]
pub struct Action {
    pub task: String,
    pub owner: String,
    pub due: Due,
    pub quote: String,
}

#[derive(Debug, Default)]
pub struct Minutes {
    pub actions: Vec<Action>,
    /// Items the model proposed that failed a check, with the reason.
    pub rejected: Vec<(String, String)>,
}

fn schema(participants: &[String]) -> Value {
    let mut owners: Vec<&str> = participants.iter().map(String::as_str).collect();
    owners.push("");
    json!({
        "type": "object",
        "properties": {"actions": {"type": "array", "items": {
            "type": "object",
            "properties": {
                "task": {"type": "string"},
                "owner": {"type": "string", "enum": owners},
                "deadline_words": {"type": "string"},
                "quote": {"type": "string"}
            },
            "required": ["task", "owner", "deadline_words", "quote"],
            "additionalProperties": false
        }}},
        "required": ["actions"],
        "additionalProperties": false
    })
}

const SYSTEM: &str = "You take minutes. List every task someone agreed or was asked to do. For each: the task in a few \
Vietnamese words; the owner (one of the participants, or empty if nobody was named); deadline_words, the exact words from the \
transcript that set the deadline (for example \"trước thứ Sáu tuần này\"), or empty if none; and quote, the sentence where the \
task was given, copied exactly. Do not list ideas that were postponed or not decided. Do not compute dates.";

pub fn minutes(llm: &dyn Llm, meeting: &Meeting) -> Result<Minutes, Error> {
    let prompt = format!(
        "Participants: {}\nMeeting date: {}\n\nTranscript:\n{}",
        meeting.participants.join(", "),
        meeting.date,
        meeting.transcript
    );
    let v = llm::ask_json(llm, SYSTEM, &prompt, &schema(&meeting.participants))?;
    let mut out = Minutes::default();
    for item in v["actions"].as_array().into_iter().flatten() {
        let task = item["task"].as_str().unwrap_or_default().trim().to_string();
        let owner = item["owner"].as_str().unwrap_or_default().to_string();
        let words = item["deadline_words"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .to_string();
        let quote = item["quote"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .to_string();
        if !text::contains_quote(&meeting.transcript, &quote) {
            out.rejected
                .push((task, "quote is not in the transcript".into()));
            continue;
        }
        if !words.is_empty() && !text::contains_quote(&meeting.transcript, &words) {
            out.rejected.push((
                task,
                format!("deadline words \"{words}\" are not in the transcript"),
            ));
            continue;
        }
        let due = if words.is_empty() {
            Due::None
        } else {
            resolve_due(&words, meeting.date).map_or(Due::Unclear(words), Due::On)
        };
        out.actions.push(Action {
            task,
            owner,
            due,
            quote,
        });
    }
    Ok(out)
}

/// For `--eval`: how many expected items were found with the right owner and due date.
pub fn score(expected: &[(String, Option<Date>)], found: &[Action]) -> (usize, usize) {
    let mut used = vec![false; found.len()];
    let mut hits = 0;
    for (owner, due) in expected {
        let want = due.map_or(Due::None, Due::On);
        if let Some(i) =
            (0..found.len()).find(|&i| !used[i] && &found[i].owner == owner && found[i].due == want)
        {
            used[i] = true;
            hits += 1;
        }
    }
    (hits, used.iter().filter(|u| !**u).count())
}

pub fn expected() -> Vec<Vec<(String, Option<Date>, String)>> {
    let raw: Value =
        serde_json::from_str(include_str!("../data/expected.json")).expect("expected.json");
    raw.as_array()
        .expect("array")
        .iter()
        .map(|m| {
            m.as_array()
                .expect("items")
                .iter()
                .map(|i| {
                    (
                        i["owner"].as_str().unwrap_or_default().to_string(),
                        i["due"].as_str().and_then(Date::parse),
                        i["task"].as_str().unwrap_or_default().to_string(),
                    )
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    fn d(s: &str) -> Date {
        Date::parse(s).unwrap()
    }

    #[test]
    fn turns_vietnamese_deadline_words_into_dates() {
        let monday = d("2026-12-21");
        assert_eq!(
            resolve_due("trước thứ Tư tuần này", monday),
            Some(d("2026-12-23"))
        );
        assert_eq!(
            resolve_due("thứ Hai tuần sau", monday),
            Some(d("2026-12-28"))
        );
        assert_eq!(resolve_due("cuối tháng", monday), Some(d("2026-12-31")));
        assert_eq!(resolve_due("cuối tháng sau", monday), Some(d("2027-01-31")));
        assert_eq!(resolve_due("trong hôm nay", monday), Some(monday));
        assert_eq!(resolve_due("ngày mai", monday), Some(d("2026-12-22")));
        assert_eq!(resolve_due("trong 3 ngày", monday), Some(d("2026-12-24")));
        assert_eq!(resolve_due("xong ngày 8/1", monday), Some(d("2027-01-08")));
        assert_eq!(resolve_due("ngày 15/3/2027", monday), Some(d("2027-03-15")));
    }

    #[test]
    fn a_weekday_already_past_means_next_week() {
        let thursday = d("2026-12-24");
        assert_eq!(resolve_due("thứ Hai", thursday), Some(d("2026-12-28")));
        assert_eq!(resolve_due("thứ Sáu", thursday), Some(d("2026-12-25")));
    }

    #[test]
    fn vague_deadlines_are_not_guessed() {
        let monday = d("2026-12-21");
        assert_eq!(resolve_due("tuần sau", monday), None);
        assert_eq!(resolve_due("sau Tết", monday), None);
        assert_eq!(resolve_due("sớm nhất có thể", monday), None);
    }

    #[test]
    fn items_must_quote_the_transcript_and_owners_must_be_participants() {
        let m = &meetings()[0];
        let llm = Scripted::new().json(json!({"actions": [
            {"task": "đặt giấy", "owner": "Minh", "deadline_words": "trước thứ Tư tuần này", "quote": "Minh liên hệ nhà cung cấp Hoa Mai để đặt thêm 300 ram giấy, xong trước thứ Tư tuần này nhé."},
            {"task": "giảm giá 20%", "owner": "Tuấn", "deadline_words": "", "quote": "Tuấn giảm giá 20% cho Sao Kim."},
            {"task": "in catalogue", "owner": "Hà", "deadline_words": "thứ Hai", "quote": "Chưa quyết, tuần sau bàn tiếp."}
        ]}));
        let out = minutes(&llm, m).unwrap();
        assert_eq!(out.actions.len(), 1);
        assert_eq!(out.actions[0].due, Due::On(d("2026-12-23")));
        assert_eq!(out.rejected.len(), 2);
        let sent = llm.requests();
        let owners = &sent[0].schema.as_ref().unwrap()["properties"]["actions"]["items"]["properties"]
            ["owner"]["enum"];
        assert_eq!(owners.as_array().unwrap().len(), 5);
    }

    #[test]
    fn expected_items_use_the_same_date_rules() {
        // The reference answers were written by hand; the date rules must agree with them.
        let all = meetings();
        let truth = expected();
        let checks = [
            (
                0,
                "Lan: Minh liên hệ nhà cung cấp Hoa Mai để đặt thêm 300 ram giấy, xong trước thứ Tư tuần này nhé.",
                "trước thứ Tư tuần này",
            ),
            (1, "", "chậm nhất thứ Hai tuần sau"),
            (1, "", "trong 3 ngày"),
        ];
        for (m, _, words) in checks {
            let due = resolve_due(words, all[m].date);
            assert!(truth[m].iter().any(|(_, d, _)| *d == due), "{words}");
        }
    }
}
