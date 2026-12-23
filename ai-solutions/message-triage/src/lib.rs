//! Routes customer messages to the team that handles them, without a language model.
//!
//! A Naive Bayes classifier over words and word pairs (accents removed, chat shorthand expanded)
//! picks the team. When it is not sure, a person routes the message. Urgent messages (threats to
//! go public, safety, repeated contact) are flagged by rules, because they are rare and a missed one
//! is expensive: every flag names the words that triggered it.

use czai::ml::{NaiveBayes, Rng};
use czai::text;
use serde_json::Value;

pub const TEAMS: &[(&str, &str)] = &[
    ("delivery", "Giao hàng"),
    ("returns", "Đổi trả"),
    ("payment", "Thanh toán"),
    ("technical", "Kỹ thuật"),
    ("other", "Khác"),
];

/// Chat shorthand -> words.
const SHORTHAND: &[(&str, &str)] = &[
    ("ko", "khong"),
    ("k", "khong"),
    ("kh", "khong"),
    ("hok", "khong"),
    ("dc", "duoc"),
    ("đc", "duoc"),
    ("sp", "san pham"),
    ("dh", "don hang"),
    ("đh", "don hang"),
    ("ck", "chuyen khoan"),
    ("tk", "tai khoan"),
    ("ship", "giao hang"),
    ("shipper", "giao hang"),
    ("hd", "hoa don"),
    ("bh", "bao hanh"),
    ("nv", "nhan vien"),
];

/// Folded words with shorthand expanded, plus word pairs.
pub fn features(message: &str) -> Vec<String> {
    let mut words = Vec::new();
    for w in text::words(message) {
        match SHORTHAND.iter().find(|(s, _)| text::fold(s) == w) {
            Some((_, full)) => words.extend(full.split(' ').map(str::to_string)),
            None => words.push(w),
        }
    }
    let pairs: Vec<String> = words
        .windows(2)
        .map(|p| format!("{}_{}", p[0], p[1]))
        .collect();
    words.extend(pairs);
    words
}

/// Below this probability the message goes to a person.
pub const CONFIDENT: f64 = 0.6;

pub struct Router {
    model: NaiveBayes,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Routing {
    /// `None`: not sure, a person routes it.
    pub team: Option<String>,
    pub best_guess: String,
    pub confidence: f64,
    pub urgent: Vec<String>,
}

impl Router {
    pub fn train(examples: &[(String, String)]) -> Self {
        let data: Vec<(Vec<String>, String)> = examples
            .iter()
            .map(|(t, c)| (features(t), c.clone()))
            .collect();
        Router {
            model: NaiveBayes::fit(&data),
        }
    }

    pub fn route(&self, message: &str) -> Routing {
        let ranked = self.model.predict(&features(message));
        let (best, p) = ranked.first().cloned().unwrap_or(("other".into(), 0.0));
        Routing {
            team: (p >= CONFIDENT).then(|| best.clone()),
            best_guess: best,
            confidence: p,
            urgent: urgency(message),
        }
    }

    pub fn top_words(&self, team: &str, n: usize) -> Vec<String> {
        self.model.top_words(team, n)
    }
}

/// Phrases with accents. In a message typed without accents they are matched without them, which
/// is less precise ("gap" can be "gấp" or "gặp"); a false alarm costs less than a missed one.
const URGENT_PHRASES: &[(&str, &str)] = &[
    ("báo công an", "threatens police"),
    ("luật sư", "mentions a lawyer"),
    ("bóc phốt", "threatens to go public"),
    ("lên mạng", "threatens to go public"),
    ("lừa đảo", "calls us a scam"),
    ("khiếu nại", "formal complaint"),
    ("gấp", "asks for urgency"),
    ("khẩn cấp", "asks for urgency"),
    ("bốc khói", "safety: smoke"),
    ("cháy nổ", "safety: fire"),
    ("chập điện", "safety: electrical"),
    ("điện giật", "safety: electric shock"),
    ("nguy hiểm", "safety: danger"),
    ("lần thứ 3", "contacted several times"),
    ("lần thứ 4", "contacted several times"),
    ("nhiều lần", "contacted several times"),
];

fn plain_words(s: &str) -> String {
    let lower = text::nfc(&s.to_lowercase());
    lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The reasons a message is urgent; empty if it is not.
pub fn urgency(message: &str) -> Vec<String> {
    // Folding changes the words only if the message has accents (or đ).
    let typed_with_accents = plain_words(message) != text::words(message).join(" ");
    let padded = format!(
        " {} ",
        if typed_with_accents {
            plain_words(message)
        } else {
            text::words(message).join(" ")
        }
    );
    let mut reasons: Vec<String> = Vec::new();
    for (phrase, why) in URGENT_PHRASES {
        let phrase = if typed_with_accents {
            plain_words(phrase)
        } else {
            text::fold(phrase)
        };
        if padded.contains(&format!(" {phrase} ")) && !reasons.iter().any(|r| r.starts_with(why)) {
            reasons.push(format!("{why} (\"{phrase}\")"));
        }
    }
    let letters: Vec<char> = message.chars().filter(|c| c.is_alphabetic()).collect();
    let capitals = letters.iter().filter(|c| c.is_uppercase()).count();
    if letters.len() >= 15 && capitals * 2 > letters.len() || message.contains("!!!") {
        reasons.push("shouting (capitals or !!!)".into());
    }
    reasons
}

// ---- synthetic training messages -------------------------------------------------------

const TEMPLATES: &[(&str, &[&str])] = &[
    (
        "delivery",
        &[
            "Đơn hàng {id} đặt {n} ngày rồi sao chưa thấy giao",
            "Bao giờ thì hàng của em tới vậy shop",
            "Shipper chưa giao hàng mà báo đã giao",
            "Mình muốn đổi địa chỉ giao hàng cho đơn {id}",
            "Giao nhầm địa chỉ rồi shop ơi",
            "Kiểm tra giúp em tình trạng vận chuyển đơn {id}",
            "Hàng đang ở kho nào rồi, sao lâu vậy",
            "Em không có nhà, hẹn giao lại ngày mai được không",
            "Phí vận chuyển đơn này bao nhiêu",
            "Tra mã vận đơn {id} không thấy cập nhật",
        ],
    ),
    (
        "returns",
        &[
            "Sản phẩm bị lỗi, em muốn đổi cái khác",
            "Áo không vừa, đổi size được không shop",
            "Hàng nhận về bị vỡ, em muốn trả hàng",
            "Cho em trả hàng và hoàn tiền đơn {id}",
            "Giao sai mẫu so với đơn đặt, đổi giúp em",
            "Sản phẩm không giống hình, em muốn trả lại",
            "Đổi trả trong bao nhiêu ngày vậy shop",
            "Máy dùng {n} ngày đã hỏng, cho đổi máy mới",
            "Nhận thiếu hàng, thiếu {n} món trong đơn",
            "Hộp bị móp méo, sản phẩm bên trong trầy xước",
        ],
    ),
    (
        "payment",
        &[
            "Em chuyển khoản rồi mà đơn vẫn báo chưa thanh toán",
            "Bị trừ tiền hai lần cho đơn {id}",
            "Cho em xin hóa đơn VAT cho công ty",
            "Mua trả góp được không, lãi suất bao nhiêu",
            "Thanh toán thẻ bị lỗi nhưng vẫn trừ tiền",
            "Hoàn tiền về tài khoản mất bao lâu",
            "Số tài khoản của shop là gì để chuyển khoản",
            "Mã giảm giá không áp dụng được khi thanh toán",
            "Thanh toán khi nhận hàng có được không",
            "Xuất hóa đơn đỏ cho đơn {id} giúp em",
        ],
    ),
    (
        "technical",
        &[
            "Máy không lên nguồn dù đã cắm điện",
            "Cách kết nối wifi cho tivi như thế nào",
            "Ứng dụng báo lỗi đăng nhập liên tục",
            "Tủ lạnh chạy kêu to và không lạnh",
            "Máy giặt báo lỗi {code} là sao",
            "Điện thoại sạc pin không vào",
            "Hướng dẫn cài đặt máy in giúp em",
            "Loa bluetooth không kết nối được với điện thoại",
            "Màn hình bị sọc sau khi cập nhật phần mềm",
            "Bảo hành máy ở trung tâm nào gần nhất",
        ],
    ),
    (
        "other",
        &[
            "Cửa hàng mở cửa từ mấy giờ",
            "Shop có tuyển nhân viên không",
            "Địa chỉ cửa hàng ở đâu vậy",
            "Góp ý về thái độ nhân viên",
            "Cảm ơn shop, hàng rất tốt",
            "Shop có bán sỉ không",
            "Có chương trình khuyến mãi nào tháng này",
            "Cho mình hỏi số tổng đài",
            "Shop có nhận làm đại lý không",
            "Chúc shop buôn bán đắt hàng",
        ],
    ),
];

const OPENERS: &[&str] = &[
    "",
    "",
    "Shop ơi ",
    "Chào shop, ",
    "Alo ",
    "Dạ cho em hỏi ",
    "Mình hỏi chút, ",
];
const CLOSERS: &[&str] = &["", "", " ạ", " nhé", " với", ", cảm ơn", " ạ!!", "?"];

fn casual(s: &str, rng: &mut Rng) -> String {
    let mut out = s.to_string();
    if rng.chance(0.4) {
        out = out
            .replace("không", "ko")
            .replace("được", "dc")
            .replace("sản phẩm", "sp")
            .replace("chuyển khoản", "ck");
    }
    if rng.chance(0.35) {
        out = text::fold(&out);
    }
    out
}

/// `n` labelled messages from templates, with openers, shorthand and missing accents.
pub fn generate(n: usize, seed: u64) -> Vec<(String, String)> {
    let mut rng = Rng::new(seed);
    (0..n)
        .map(|_| {
            let (team, templates) = rng.pick(TEMPLATES);
            let body = rng
                .pick(templates)
                .replace("{id}", &format!("DH{}", rng.range(10_000, 99_999)))
                .replace("{n}", &rng.range(2, 15).to_string())
                .replace("{code}", &format!("E{}", rng.range(10, 99)));
            let message = format!("{}{}{}", rng.pick(OPENERS), body, rng.pick(CLOSERS));
            (casual(&message, &mut rng), team.to_string())
        })
        .collect()
}

pub struct Handwritten {
    pub text: String,
    pub team: String,
    pub urgent: bool,
}

pub fn handwritten() -> Vec<Handwritten> {
    let raw: Value =
        serde_json::from_str(include_str!("../data/handwritten.json")).expect("handwritten.json");
    raw.as_array()
        .expect("array")
        .iter()
        .map(|m| Handwritten {
            text: m["text"].as_str().unwrap_or_default().into(),
            team: m["team"].as_str().unwrap_or_default().into(),
            urgent: m["urgent"].as_bool().unwrap_or(false),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn router() -> Router {
        Router::train(&generate(1500, 1))
    }

    #[test]
    fn shorthand_and_missing_accents_give_the_same_features() {
        assert_eq!(
            features("ko nhận dc sp"),
            features("không nhận được sản phẩm")
        );
        assert_eq!(
            features("khong nhan duoc san pham"),
            features("không nhận được sản phẩm")
        );
    }

    #[test]
    fn routes_most_generated_messages_correctly() {
        let r = router();
        let test = generate(500, 2);
        let right = test
            .iter()
            .filter(|(t, team)| r.route(t).best_guess == *team)
            .count();
        assert!(right >= 450, "{right}/500");
    }

    #[test]
    fn routes_most_handwritten_messages_or_asks() {
        let r = router();
        let wrong = handwritten()
            .iter()
            .filter(|m| matches!(r.route(&m.text).team, Some(ref t) if *t != m.team))
            .count();
        assert!(wrong <= 4, "{wrong} confidently wrong");
    }

    #[test]
    fn urgent_messages_are_flagged_with_reasons() {
        for m in handwritten() {
            assert_eq!(!urgency(&m.text).is_empty(), m.urgent, "{}", m.text);
        }
        let why = urgency("Bán hàng lỗi mà không cho đổi, em sẽ bóc phốt lên mạng");
        assert!(why[0].contains("go public"));
    }
}
