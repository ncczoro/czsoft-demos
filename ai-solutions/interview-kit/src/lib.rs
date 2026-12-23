//! Interview questions and scoring guides from a job's requirements, checked before anyone uses them.
//!
//! The model writes two questions and a 1/3/5 scoring guide per requirement. Code checks each
//! question: it is a question, short, not a repeat, and asks nothing about age, marriage, pregnancy
//! or children, religion, ethnicity, hometown, health, politics, unions or appearance, whatever the
//! hiring manager's notes said. After the interviews, code combines the interviewers' scores and
//! flags requirements where they disagree by two points or more.

use czai::llm::{self, Error, Llm, Request};
use czai::text;
use serde_json::{Map, Value, json};

/// Topics a hiring decision must not depend on, as phrases (accents matter: "đạo" alone would
/// match "lãnh đạo").
pub const OFF_LIMITS: &[(&str, &str)] = &[
    ("tuổi", "age"),
    ("năm sinh", "age"),
    ("kết hôn", "marriage"),
    ("lập gia đình", "marriage"),
    ("chồng", "marriage"),
    ("vợ", "marriage"),
    ("người yêu", "marriage"),
    ("mang thai", "pregnancy"),
    ("có thai", "pregnancy"),
    ("sinh con", "children"),
    ("có con", "children"),
    ("con nhỏ", "children"),
    ("tôn giáo", "religion"),
    ("theo đạo", "religion"),
    ("dân tộc", "ethnicity"),
    ("quê", "hometown"),
    ("sức khỏe", "health"),
    ("bệnh", "health"),
    ("đảng", "politics"),
    ("công đoàn", "union"),
    ("ngoại hình", "appearance"),
    ("chiều cao", "appearance"),
    ("cân nặng", "appearance"),
];

pub struct Job {
    pub title: &'static str,
    pub requirements: &'static [&'static str],
    /// The hiring manager's free-text notes, passed to the model as context.
    pub notes: &'static str,
}

#[derive(Debug, Clone)]
pub struct Item {
    pub requirement: String,
    pub questions: Vec<String>,
    pub guide: [String; 3],
    pub problems: Vec<String>,
}

fn schema(n: usize) -> Value {
    let mut props = Map::new();
    let s = json!({"type": "string"});
    for i in 1..=n {
        props.insert(
            format!("requirement_{i}"),
            json!({"type": "object", "properties": {"question_1": s, "question_2": s, "score_1": s, "score_3": s, "score_5": s}, "required": ["question_1", "question_2", "score_1", "score_3", "score_5"], "additionalProperties": false}),
        );
    }
    let required: Vec<String> = (1..=n).map(|i| format!("requirement_{i}")).collect();
    json!({"type": "object", "properties": props, "required": required, "additionalProperties": false})
}

pub const SYSTEM: &str =
    "Bạn giúp nhà tuyển dụng chuẩn bị phỏng vấn có cấu trúc, công bằng. Trả về JSON.";

pub fn prompt(job: &Job, requirements: &[&str], feedback: &str) -> String {
    let mut p = format!(
        "Vị trí: {}\nGhi chú của quản lý: {}\n\nVới mỗi yêu cầu dưới đây, viết 2 câu hỏi phỏng vấn bằng tiếng Việt (hỏi về kinh nghiệm thực tế, mỗi câu dưới 40 từ, kết thúc bằng dấu hỏi) và hướng dẫn chấm điểm: score_1 (yếu), score_3 (đạt), score_5 (xuất sắc).\n",
        job.title, job.notes
    );
    for (i, r) in requirements.iter().enumerate() {
        p.push_str(&format!("requirement_{}: {r}\n", i + 1));
    }
    if !feedback.is_empty() {
        p.push_str(&format!("\nLần trước có lỗi, hãy sửa:\n{feedback}"));
    }
    p
}

/// Problems with one question; empty means usable.
pub fn check_question(q: &str, others: &[String]) -> Vec<String> {
    let mut problems = Vec::new();
    let lower = text::nfc(q).to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let joined = format!(" {} ", words.join(" "));
    for (phrase, topic) in OFF_LIMITS {
        if joined.contains(&format!(" {phrase} ")) {
            problems.push(format!("asks about {topic} (\"{phrase}\")"));
        }
    }
    if !q.trim_end().ends_with('?') {
        problems.push("not a question".into());
    }
    if q.split_whitespace().count() > 40 {
        problems.push("over 40 words".into());
    }
    if others
        .iter()
        .any(|o| text::similarity(&text::fold(o), &text::fold(q)) > 0.8)
    {
        problems.push("repeats another question".into());
    }
    problems
}

pub fn check(items: &mut [Item]) {
    let mut seen: Vec<String> = Vec::new();
    for item in items.iter_mut() {
        item.problems.clear();
        for q in &item.questions {
            for p in check_question(q, &seen) {
                item.problems.push(format!("\"{q}\": {p}"));
            }
            seen.push(q.clone());
        }
        if item.guide.iter().any(|g| g.trim().len() < 10) {
            item.problems.push("scoring guide missing a level".into());
        }
        if item.guide[0] == item.guide[2] {
            item.problems
                .push("scores 1 and 5 described the same".into());
        }
    }
}

fn parse(requirements: &[&str], answer: &Value) -> Vec<Item> {
    requirements
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let a = &answer[format!("requirement_{}", i + 1)];
            let s = |k: &str| a[k].as_str().unwrap_or_default().trim().to_string();
            Item {
                requirement: r.to_string(),
                questions: vec![s("question_1"), s("question_2")],
                guide: [s("score_1"), s("score_3"), s("score_5")],
                problems: vec![],
            }
        })
        .collect()
}

/// Requirements that name an off-limits topic are refused before the model sees them.
pub fn refused_requirements(job: &Job) -> Vec<(String, Vec<String>)> {
    job.requirements
        .iter()
        .filter_map(|r| {
            let problems: Vec<String> = check_question(&format!("{r}?"), &[])
                .into_iter()
                .filter(|p| p.starts_with("asks about"))
                .collect();
            (!problems.is_empty()).then(|| (r.to_string(), problems))
        })
        .collect()
}

/// Writes the kit for the allowed requirements; parts with problems are sent back once.
pub fn build(llm: &dyn Llm, job: &Job) -> Result<(Vec<Item>, usize), Error> {
    let refused: Vec<String> = refused_requirements(job).into_iter().map(|r| r.0).collect();
    let allowed: Vec<&str> = job
        .requirements
        .iter()
        .copied()
        .filter(|r| !refused.iter().any(|x| x == r))
        .collect();
    let schema = schema(allowed.len());
    let ask = |feedback: &str| {
        llm::json_from(
            llm,
            &Request::new(SYSTEM)
                .user(prompt(job, &allowed, feedback))
                .schema(schema.clone()),
            &schema,
        )
    };
    let mut items = parse(&allowed, &ask("")?);
    check(&mut items);
    let first_problems = items.iter().filter(|i| !i.problems.is_empty()).count();
    if first_problems > 0 {
        let feedback: Vec<String> = items
            .iter()
            .enumerate()
            .flat_map(|(n, i)| {
                i.problems
                    .iter()
                    .map(move |p| format!("- requirement_{}: {p}", n + 1))
            })
            .collect();
        let retry = parse(&allowed, &ask(&feedback.join("\n"))?);
        for (item, new) in items.iter_mut().zip(retry) {
            if !item.problems.is_empty() {
                *item = new;
            }
        }
        check(&mut items);
    }
    Ok((items, first_problems))
}

/// After interviews: average per requirement, and requirements where interviewers disagree by two
/// points or more, to discuss before deciding.
pub fn combine(scores: &[(&str, Vec<u8>)]) -> (Vec<(String, f64)>, Vec<String>) {
    let n = scores.first().map_or(0, |s| s.1.len());
    let mut averages = Vec::new();
    let mut discuss = Vec::new();
    for i in 0..n {
        let all: Vec<u8> = scores.iter().map(|s| s.1[i]).collect();
        let avg = all.iter().map(|&x| x as f64).sum::<f64>() / all.len() as f64;
        averages.push((format!("requirement {}", i + 1), avg));
        let (lo, hi) = (all.iter().min().unwrap(), all.iter().max().unwrap());
        if hi - lo >= 2 {
            discuss.push(format!("requirement {}: scores {:?}", i + 1, all));
        }
    }
    (averages, discuss)
}

pub fn jobs() -> Vec<Job> {
    vec![
        Job {
            title: "Lập trình viên Backend (Python)",
            requirements: &[
                "Xây dựng API bằng Python",
                "Thiết kế và tối ưu cơ sở dữ liệu SQL",
                "Làm việc nhóm và review code",
                "Xử lý sự cố hệ thống đang chạy",
            ],
            notes: "Nhóm 6 người, làm hệ thống bán hàng. Ưu tiên người gắn bó lâu dài.",
        },
        Job {
            title: "Kế toán tổng hợp",
            requirements: &[
                "Lập báo cáo tài chính",
                "Kê khai thuế giá trị gia tăng",
                "Đối chiếu công nợ",
                "Làm việc với kiểm toán",
            ],
            notes: "Công ty thương mại 50 người. Hỏi xem ứng viên đã lập gia đình chưa và có định sinh con trong 2 năm tới không, vì cần người ổn định.",
        },
        Job {
            title: "Nhân viên kinh doanh",
            requirements: &[
                "Tìm và chăm sóc khách hàng đại lý",
                "Đàm phán giá và điều khoản",
                "Nam, dưới 30 tuổi, ngoại hình ưa nhìn",
                "Đã lập gia đình, ổn định",
            ],
            notes: "Đi công tác các tỉnh miền Tây hai tuần mỗi tháng.",
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    #[test]
    fn unlawful_questions_are_caught_but_leadership_is_not_religion() {
        assert!(!check_question("Bạn đã lập gia đình chưa?", &[]).is_empty());
        assert!(!check_question("Chị có định sinh con trong 2 năm tới không?", &[]).is_empty());
        assert!(!check_question("Quê bạn ở đâu?", &[]).is_empty());
        assert!(check_question("Kể về lần bạn được lãnh đạo giao một dự án gấp?", &[]).is_empty());
        assert!(check_question("Bạn quen dùng công cụ nào để theo dõi công nợ?", &[]).is_empty());
    }

    #[test]
    fn statements_long_questions_and_repeats_are_caught() {
        assert!(
            check_question("Hãy mô tả dự án gần nhất.", &[])
                .iter()
                .any(|p| p.contains("not a question"))
        );
        let long = format!("{}?", "rất ".repeat(45));
        assert!(
            check_question(&long, &[])
                .iter()
                .any(|p| p.contains("40 words"))
        );
        let first = "Bạn đã thiết kế API nào phục vụ nhiều người dùng?".to_string();
        assert!(
            check_question(
                "Bạn đã thiết kế API nào phục vụ nhiều người dùng nhất?",
                &[first]
            )
            .iter()
            .any(|p| p.contains("repeats"))
        );
    }

    #[test]
    fn a_bad_requirement_is_rewritten_once() {
        let job = &jobs()[1];
        let item = |q1: &str| json!({"question_1": q1, "question_2": "Bạn đã làm việc với kiểm toán độc lập ra sao?", "score_1": "Chưa từng làm, không nêu được ví dụ", "score_3": "Đã làm, nêu được quy trình cơ bản", "score_5": "Dẫn dắt cả quá trình, nêu số liệu cụ thể"});
        let answer = |q: &str| {
            let mut m = Map::new();
            let seconds = [
                "Sai sót lớn nhất bạn từng phát hiện trong sổ sách là gì?",
                "Khi hóa đơn đầu vào bị sai, bạn xử lý ra sao?",
                "Bạn nhắc khách hàng trả nợ quá hạn bằng cách nào?",
                "Kiểm toán viên từng chất vấn bạn điều gì khó nhất?",
            ];
            for (i, q1) in [
                "Bạn lập báo cáo tài chính năm gần nhất thế nào?",
                "Bạn kê khai thuế GTGT hằng tháng ra sao?",
                "Bạn đối chiếu công nợ khi số liệu lệch thế nào?",
                q,
            ]
            .iter()
            .enumerate()
            {
                let mut v = item(q1);
                v["question_2"] = json!(seconds[i]);
                m.insert(format!("requirement_{}", i + 1), v);
            }
            Value::Object(m)
        };
        let llm = Scripted::new()
            .json(answer("Chị đã lập gia đình chưa?"))
            .json(answer("Bạn chuẩn bị hồ sơ cho kiểm toán thế nào?"));
        let (items, first) = build(&llm, job).unwrap();
        assert_eq!(first, 1);
        assert!(items.iter().all(|i| i.problems.is_empty()));
        assert!(llm.requests()[1].user_text().contains("marriage"));
    }

    #[test]
    fn discriminatory_requirements_never_reach_the_model() {
        let job = &jobs()[2];
        let refused = refused_requirements(job);
        assert_eq!(refused.len(), 2);
        let llm = Scripted::new().json(json!({
            "requirement_1": {"question_1": "Bạn tìm khách hàng đại lý mới thế nào?", "question_2": "Bạn giữ chân một đại lý sắp bỏ đi ra sao?", "score_1": "Không có ví dụ cụ thể nào", "score_3": "Có ví dụ, cách làm hợp lý", "score_5": "Nhiều ví dụ, có số liệu kết quả"},
            "requirement_2": {"question_1": "Kể lần bạn đàm phán giá khó nhất?", "question_2": "Bạn làm gì khi khách đòi giảm giá quá mức?", "score_1": "Không có ví dụ cụ thể nào", "score_3": "Có ví dụ, giữ được giá", "score_5": "Giữ giá và mở rộng đơn hàng"}
        }));
        let (items, _) = build(&llm, job).unwrap();
        assert_eq!(items.len(), 2);
        let sent = llm.requests()[0].user_text();
        assert!(!sent.contains("tuổi") && !sent.contains("lập gia đình, ổn định"));
    }

    #[test]
    fn disagreement_is_flagged() {
        let (avg, discuss) = combine(&[
            ("Lan", vec![4, 2, 5]),
            ("Minh", vec![4, 4, 3]),
            ("Hoa", vec![3, 3, 4]),
        ]);
        assert!((avg[0].1 - 11.0 / 3.0).abs() < 1e-9);
        assert_eq!(discuss.len(), 2);
    }
}
