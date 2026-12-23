//! CVs turned into profiles a recruiter can filter, with each part done by whatever does it reliably.
//!
//! Code removes birth date, gender, marital status, hometown, ID numbers and similar lines before
//! anything else sees the CV: they must not influence a shortlist. Code also reads e-mail, phone,
//! job date ranges, skills (from a list of names and tools) and the degree level (from its words).
//! The model reads what is free text: job titles, company names, a role from a fixed list, and the
//! school. Titles, companies and the school must be copied from the CV, and code checks that they
//! were.

use czai::llm::{self, Error, Llm, Request};
use czai::text;
use regex::Regex;
use serde_json::{Map, Value, json};
use std::sync::LazyLock;

/// Lines starting with these (accents ignored) are removed before parsing.
pub const SENSITIVE: &[&str] = &[
    "ngay sinh",
    "nam sinh",
    "sinh ngay",
    "date of birth",
    "dob",
    "gioi tinh",
    "gender",
    "tinh trang hon nhan",
    "hon nhan",
    "marital",
    "que quan",
    "noi sinh",
    "dan toc",
    "ton giao",
    "religion",
    "cccd",
    "cmnd",
    "so can cuoc",
    "chieu cao",
    "can nang",
    "suc khoe",
    "anh chan dung",
];

pub const ROLES: [&str; 7] = [
    "developer",
    "team_lead",
    "data_analyst",
    "accountant",
    "sales",
    "intern",
    "other",
];
pub const DEGREES: [&str; 5] = ["none", "college", "bachelor", "master", "phd"];

/// Skills found by name or tool, accents ignored, whole words.
pub const SKILLS: &[(&str, &[&str])] = &[
    (
        "Python",
        &["python", "django", "flask", "fastapi", "pandas"],
    ),
    ("SQL", &["sql", "mysql", "postgresql", "postgres", "oracle"]),
    (
        "JavaScript",
        &["javascript", "typescript", "react", "nodejs", "vue"],
    ),
    ("Java", &["java", "spring"]),
    ("Excel", &["excel"]),
    ("Accounting software", &["misa", "fast accounting"]),
];

/// Today's month, for "nay" / "present".
pub const NOW: (i32, u32) = (2026, 12);

/// Removes sensitive lines; returns the cleaned CV and the labels removed.
pub fn redact(cv: &str) -> (String, Vec<String>) {
    let mut kept = Vec::new();
    let mut removed = Vec::new();
    for line in cv.lines() {
        let f = text::fold(line.trim());
        if let Some(label) = SENSITIVE.iter().find(|s| f.starts_with(*s)) {
            removed.push(label.to_string());
        } else {
            kept.push(line);
        }
    }
    (kept.join("\n"), removed)
}

static EMAIL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[\w.+-]+@[\w-]+(\.[\w-]+)+").expect("regex"));
static PHONE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\+84|0)[\s.]?\d{2,3}[\s.]?\d{3}[\s.]?\d{3,4}").expect("regex"));
static MONTHS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:t(?:hang)?\s*)?(\d{1,2})/(\d{4})\s*(?:-|–|—|den|to)\s*(?:(?:t(?:hang)?\s*)?(\d{1,2})/(\d{4})|(nay|hien tai|present|now))").expect("regex")
});
static YEARS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(\d{4})\s*(?:-|–|—|den|to)\s*(?:(\d{4})\b|(nay|hien tai|present|now))")
        .expect("regex")
});

pub fn contacts(cv: &str) -> (Option<String>, Option<String>) {
    let email = EMAIL.find(cv).map(|m| m.as_str().to_string());
    let phone = PHONE.find(cv).map(|m| {
        m.as_str()
            .chars()
            .filter(|c| c.is_ascii_digit() || *c == '+')
            .collect()
    });
    (email, phone)
}

/// Months as a number (year × 12 + month − 1), first and last month inclusive.
pub type Span = (i32, i32);

fn month(y: i32, m: u32) -> i32 {
    y * 12 + m as i32 - 1
}

/// "03/2021 - nay", "T5/2016 – hiện tại", "Tháng 9/2020 đến tháng 6/2023", "2017 – 2019".
/// Years alone count from July to June: "2017 – 2019" is two years.
pub fn date_range(line: &str) -> Option<Span> {
    let f = text::fold(line);
    if let Some(c) = MONTHS.captures(&f) {
        let start = month(c[2].parse().ok()?, c[1].parse().ok()?);
        let end = match (c.get(3), c.get(4)) {
            (Some(m), Some(y)) => month(y.as_str().parse().ok()?, m.as_str().parse().ok()?),
            _ => month(NOW.0, NOW.1),
        };
        return (end >= start).then_some((start, end));
    }
    let c = YEARS.captures(&f)?;
    let start = month(c[1].parse().ok()?, 7);
    let end = match c.get(2) {
        Some(y) => month(y.as_str().parse().ok()?, 6),
        None => month(NOW.0, NOW.1),
    };
    (end >= start).then_some((start, end))
}

#[derive(Debug, Clone, PartialEq)]
pub enum Section {
    Experience,
    Education,
    Other,
}

fn section_of(line: &str) -> Option<Section> {
    let f = text::fold(line.trim());
    if f.chars().count() > 40 {
        return None;
    }
    if [
        "kinh nghiem",
        "experience",
        "work experience",
        "work history",
        "qua trinh lam viec",
    ]
    .iter()
    .any(|h| f.starts_with(h))
    {
        Some(Section::Experience)
    } else if ["hoc van", "education", "trinh do"]
        .iter()
        .any(|h| f.starts_with(h))
    {
        Some(Section::Education)
    } else if [
        "ky nang",
        "skills",
        "chung chi",
        "certificates",
        "ngoai ngu",
        "languages",
    ]
    .iter()
    .any(|h| f.starts_with(h))
    {
        Some(Section::Other)
    } else {
        None
    }
}

#[derive(Debug, Clone)]
pub struct Job {
    pub text: String,
    pub span: Span,
    pub skills: Vec<&'static str>,
}

pub fn skills_in(s: &str) -> Vec<&'static str> {
    let words = text::words(s);
    let folded = format!(" {} ", words.join(" "));
    SKILLS
        .iter()
        .filter(|(_, aliases)| aliases.iter().any(|a| folded.contains(&format!(" {a} "))))
        .map(|(name, _)| *name)
        .collect()
}

/// Job blocks of the experience section (each starts at a line with a date range), and the
/// education section's text.
pub fn split(cv: &str) -> (Vec<Job>, String) {
    let mut section = Section::Other;
    let mut jobs: Vec<Job> = Vec::new();
    let mut education = String::new();
    for line in cv.lines() {
        if let Some(s) = section_of(line) {
            section = s;
            continue;
        }
        match section {
            Section::Experience => {
                if let Some(span) = date_range(line) {
                    jobs.push(Job {
                        text: String::new(),
                        span,
                        skills: vec![],
                    });
                }
                if let Some(job) = jobs.last_mut() {
                    job.text.push_str(line);
                    job.text.push('\n');
                }
            }
            Section::Education => {
                education.push_str(line);
                education.push('\n');
            }
            Section::Other => {}
        }
    }
    for j in &mut jobs {
        j.skills = skills_in(&j.text);
    }
    (jobs, education)
}

/// Months of experience with a skill, overlapping jobs counted once.
pub fn months_with(jobs: &[Job], skill: &str) -> i32 {
    let mut spans: Vec<Span> = jobs
        .iter()
        .filter(|j| j.skills.contains(&skill))
        .map(|j| j.span)
        .collect();
    spans.sort();
    let mut total = 0;
    let mut current: Option<Span> = None;
    for (s, e) in spans {
        match current {
            Some((cs, ce)) if s <= ce + 1 => current = Some((cs, ce.max(e))),
            Some((cs, ce)) => {
                total += ce - cs + 1;
                current = Some((s, e));
            }
            None => current = Some((s, e)),
        }
    }
    total + current.map_or(0, |(s, e)| e - s + 1)
}

/// What the model read, after code checked it. `None` where the copied text was not in the CV.
#[derive(Debug, Clone, Default)]
pub struct Reading {
    pub titles: Vec<Option<String>>,
    pub companies: Vec<Option<String>>,
    pub roles: Vec<String>,
    pub school: Option<String>,
    pub degree: String,
}

fn schema(jobs: usize) -> Value {
    let mut props = Map::new();
    let mut required = Vec::new();
    for i in 1..=jobs {
        props.insert(
            format!("job_{i}"),
            json!({"type": "object", "properties": {"title": {"type": "string"}, "company": {"type": "string"}, "role": {"enum": ROLES}}, "required": ["title", "company", "role"], "additionalProperties": false}),
        );
        required.push(format!("job_{i}"));
    }
    props.insert("school".into(), json!({"type": "string"}));
    required.push("school".to_string());
    json!({"type": "object", "properties": props, "required": required, "additionalProperties": false})
}

pub const SYSTEM: &str = "You read CVs for a recruiter. Copy job titles, company names and the school exactly as written in the CV. Reply with JSON only.";

pub fn read(llm: &dyn Llm, jobs: &[Job], education: &str) -> Result<Reading, Error> {
    let mut prompt = String::from(
        "For each job below give the title and company exactly as written, and the closest role: developer, team_lead (leads a team), data_analyst, accountant, sales, intern, or other. Then give the school of the highest degree, copied exactly.\n\n",
    );
    for (i, j) in jobs.iter().enumerate() {
        prompt.push_str(&format!("job_{}:\n{}\n", i + 1, j.text.trim()));
    }
    prompt.push_str(&format!("\nEducation:\n{}", education.trim()));
    let schema = schema(jobs.len());
    let answer = llm::json_from(
        llm,
        &Request::new(SYSTEM).user(prompt).schema(schema.clone()),
        &schema,
    )?;
    let mut r = Reading::default();
    for (i, j) in jobs.iter().enumerate() {
        let a = &answer[format!("job_{}", i + 1)];
        let quoted = |field: &str| {
            a[field]
                .as_str()
                .filter(|s| text::contains_quote(&j.text, s))
                .map(str::to_string)
        };
        r.titles.push(quoted("title"));
        r.companies.push(quoted("company"));
        r.roles
            .push(a["role"].as_str().unwrap_or("other").to_string());
    }
    r.school = answer["school"]
        .as_str()
        .filter(|s| text::contains_quote(education, s))
        .map(str::to_string);
    r.degree = degree_level(education).to_string();
    Ok(r)
}

/// The highest degree named in the education section. The local model answered "none" for all six
/// sample CVs; the words are few and fixed, so code reads them.
pub fn degree_level(education: &str) -> &'static str {
    let f = text::fold(education);
    let has = |words: &[&str]| words.iter().any(|w| f.contains(w));
    if has(&["tien si", "phd", "ph.d"]) {
        "phd"
    } else if has(&["thac si", "master", "m.sc", "mba"]) {
        "master"
    } else if has(&["cu nhan", "ky su", "bachelor", "b.sc", "bsc"]) {
        "bachelor"
    } else if has(&["cao dang", "college"]) {
        "college"
    } else {
        "none"
    }
}

/// A backend developer opening: at least three years of Python, SQL, and a bachelor's degree.
pub fn shortlist(jobs: &[Job], degree: &str) -> (bool, Vec<String>) {
    let python = months_with(jobs, "Python");
    let sql = months_with(jobs, "SQL");
    let level = DEGREES.iter().position(|d| *d == degree).unwrap_or(0);
    let mut reasons = vec![
        format!("Python {:.1} years", python as f64 / 12.0),
        format!("SQL {:.1} years", sql as f64 / 12.0),
        format!("degree: {degree}"),
    ];
    let ok = python >= 36 && sql > 0 && level >= 2;
    if python < 36 {
        reasons.push("needs 3 years of Python".into());
    }
    if level < 2 {
        reasons.push("needs a bachelor's degree".into());
    }
    (ok, reasons)
}

/// A sample CV with what a careful person would record from it.
pub struct Sample {
    pub cv: &'static str,
    pub roles: &'static [&'static str],
    pub companies: &'static [&'static str],
    pub degree: &'static str,
    pub shortlisted: bool,
}

pub fn samples() -> Vec<Sample> {
    vec![
        Sample {
            cv: include_str!("../cvs/an.txt"),
            roles: &["developer", "developer"],
            companies: &[
                "Công ty TNHH Phần mềm Mẫu Xanh",
                "Công ty CP Công nghệ Mẫu Đỏ",
            ],
            degree: "bachelor",
            shortlisted: true,
        },
        Sample {
            cv: include_str!("../cvs/binh.txt"),
            roles: &["accountant", "accountant"],
            companies: &["Công ty CP Thương mại Mẫu Phát", "Công ty TNHH Mẫu Thịnh"],
            degree: "bachelor",
            shortlisted: false,
        },
        Sample {
            cv: include_str!("../cvs/chau.txt"),
            roles: &["team_lead", "data_analyst"],
            companies: &["Ngân hàng TMCP Mẫu", "Công ty CP Bán lẻ Mẫu"],
            degree: "master",
            shortlisted: true,
        },
        Sample {
            cv: include_str!("../cvs/dung.txt"),
            roles: &["developer", "developer"],
            companies: &["Mau Fintech Co., Ltd", "Mau Global Solutions JSC"],
            degree: "bachelor",
            shortlisted: true,
        },
        Sample {
            cv: include_str!("../cvs/giang.txt"),
            roles: &["team_lead", "sales"],
            companies: &["Công ty CP Phân phối Mẫu", "Công ty TNHH Mẫu An"],
            degree: "college",
            shortlisted: false,
        },
        Sample {
            cv: include_str!("../cvs/ha.txt"),
            roles: &["developer", "intern"],
            companies: &["Công ty TNHH Mẫu Lộc", "Công ty CP Mẫu Tín"],
            degree: "bachelor",
            shortlisted: false,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    #[test]
    fn sensitive_lines_never_reach_the_parser() {
        let (cv, removed) = redact(samples()[0].cv);
        assert!(
            !cv.contains("1995")
                && !cv.contains("Nam Định")
                && !text::fold(&cv).contains("gioi tinh")
        );
        assert_eq!(removed.len(), 3);
    }

    #[test]
    fn date_ranges_in_many_formats() {
        let m = |y, mo| month(y, mo);
        assert_eq!(
            date_range("03/2021 - nay | Công ty"),
            Some((m(2021, 3), m(2026, 12)))
        );
        assert_eq!(
            date_range("T5/2016 – hiện tại"),
            Some((m(2016, 5), m(2026, 12)))
        );
        assert_eq!(
            date_range("Tháng 9/2020 đến tháng 6/2023"),
            Some((m(2020, 9), m(2023, 6)))
        );
        assert_eq!(
            date_range("2017 – 2019: Công ty"),
            Some((m(2017, 7), m(2019, 6)))
        );
    }

    #[test]
    fn experience_merges_overlapping_jobs() {
        let job = |s, e, skills| Job {
            text: String::new(),
            span: (s, e),
            skills,
        };
        let jobs = vec![
            job(0, 23, vec!["Python"]),
            job(12, 35, vec!["Python"]),
            job(48, 59, vec!["Python"]),
        ];
        assert_eq!(months_with(&jobs, "Python"), 48);
    }

    #[test]
    fn code_reads_contacts_jobs_and_skills_without_a_model() {
        let (cv, _) = redact(samples()[0].cv);
        let (email, phone) = contacts(&cv);
        assert_eq!(email.as_deref(), Some("an.mau@example.com"));
        assert_eq!(phone.as_deref(), Some("0901234567"));
        let (jobs, education) = split(&cv);
        assert_eq!(jobs.len(), 2);
        assert_eq!(jobs[0].skills, vec!["Python", "SQL"]);
        assert!(education.contains("Đại học"));
        assert_eq!(months_with(&jobs, "SQL"), 102);
    }

    #[test]
    fn invented_titles_are_dropped() {
        let (cv, _) = redact(samples()[0].cv);
        let (jobs, education) = split(&cv);
        let llm = Scripted::new().json(json!({
            "job_1": {"title": "Lập trình viên Backend", "company": "Công ty TNHH Phần mềm Mẫu Xanh", "role": "developer"},
            "job_2": {"title": "Kỹ sư trưởng", "company": "Công ty CP Công nghệ Mẫu Đỏ", "role": "developer"},
            "school": "Đại học Mẫu Bách khoa"
        }));
        let r = read(&llm, &jobs, &education).unwrap();
        assert_eq!(r.titles[0].as_deref(), Some("Lập trình viên Backend"));
        assert_eq!(r.titles[1], None);
        assert!(r.school.is_some());
        assert_eq!(r.degree, "bachelor");
    }

    #[test]
    fn degree_level_from_its_words() {
        let levels: Vec<&str> = samples()
            .iter()
            .map(|s| degree_level(&split(&redact(s.cv).0).1))
            .collect();
        let expected: Vec<&str> = samples().iter().map(|s| s.degree).collect();
        assert_eq!(levels, expected);
    }

    #[test]
    fn shortlist_uses_code_computed_years() {
        let expected: Vec<bool> = samples().iter().map(|s| s.shortlisted).collect();
        let got: Vec<bool> = samples()
            .iter()
            .map(|s| shortlist(&split(&redact(s.cv).0).0, s.degree).0)
            .collect();
        assert_eq!(got, expected);
    }
}
