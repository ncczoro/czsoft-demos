//! Cleans Vietnamese addresses and maps the 63 old provinces to the 34 new ones (AI solution 49).
//!
//! On 12 June 2025 the National Assembly merged 63 provinces into 34 (Nghị quyết 202/2025/QH15),
//! and from 1 July 2025 there are no more districts: an address is street, ward or commune, and
//! province. Customer lists, delivery zones and tax records still say "Quận 1, TP.HCM", "Bình
//! Dương", "binh dinh" or "BRVT". This finds the old province in a messy address, gives the new
//! one for any date, and says what else to check.

use czai::date::Date;
use czai::ml::Rng;
use czai::text::{fold, levenshtein};

/// A date known to be valid.
pub fn day(year: i32, month: u32, d: u32) -> Date {
    Date::new(year, month, d).expect("a valid date")
}

/// The 63 provinces before 1 July 2025, with the province they became part of.
pub const PROVINCES: [(&str, &str); 63] = [
    ("Hà Nội", "Hà Nội"),
    ("Hà Giang", "Tuyên Quang"),
    ("Cao Bằng", "Cao Bằng"),
    ("Bắc Kạn", "Thái Nguyên"),
    ("Tuyên Quang", "Tuyên Quang"),
    ("Lào Cai", "Lào Cai"),
    ("Điện Biên", "Điện Biên"),
    ("Lai Châu", "Lai Châu"),
    ("Sơn La", "Sơn La"),
    ("Yên Bái", "Lào Cai"),
    ("Hòa Bình", "Phú Thọ"),
    ("Thái Nguyên", "Thái Nguyên"),
    ("Lạng Sơn", "Lạng Sơn"),
    ("Quảng Ninh", "Quảng Ninh"),
    ("Bắc Giang", "Bắc Ninh"),
    ("Phú Thọ", "Phú Thọ"),
    ("Vĩnh Phúc", "Phú Thọ"),
    ("Bắc Ninh", "Bắc Ninh"),
    ("Hải Dương", "Hải Phòng"),
    ("Hải Phòng", "Hải Phòng"),
    ("Hưng Yên", "Hưng Yên"),
    ("Thái Bình", "Hưng Yên"),
    ("Hà Nam", "Ninh Bình"),
    ("Nam Định", "Ninh Bình"),
    ("Ninh Bình", "Ninh Bình"),
    ("Thanh Hóa", "Thanh Hóa"),
    ("Nghệ An", "Nghệ An"),
    ("Hà Tĩnh", "Hà Tĩnh"),
    ("Quảng Bình", "Quảng Trị"),
    ("Quảng Trị", "Quảng Trị"),
    ("Huế", "Huế"),
    ("Đà Nẵng", "Đà Nẵng"),
    ("Quảng Nam", "Đà Nẵng"),
    ("Quảng Ngãi", "Quảng Ngãi"),
    ("Bình Định", "Gia Lai"),
    ("Phú Yên", "Đắk Lắk"),
    ("Khánh Hòa", "Khánh Hòa"),
    ("Ninh Thuận", "Khánh Hòa"),
    ("Bình Thuận", "Lâm Đồng"),
    ("Kon Tum", "Quảng Ngãi"),
    ("Gia Lai", "Gia Lai"),
    ("Đắk Lắk", "Đắk Lắk"),
    ("Đắk Nông", "Lâm Đồng"),
    ("Lâm Đồng", "Lâm Đồng"),
    ("Bình Phước", "Đồng Nai"),
    ("Tây Ninh", "Tây Ninh"),
    ("Bình Dương", "Hồ Chí Minh"),
    ("Đồng Nai", "Đồng Nai"),
    ("Bà Rịa – Vũng Tàu", "Hồ Chí Minh"),
    ("Hồ Chí Minh", "Hồ Chí Minh"),
    ("Long An", "Tây Ninh"),
    ("Tiền Giang", "Đồng Tháp"),
    ("Bến Tre", "Vĩnh Long"),
    ("Trà Vinh", "Vĩnh Long"),
    ("Vĩnh Long", "Vĩnh Long"),
    ("Đồng Tháp", "Đồng Tháp"),
    ("An Giang", "An Giang"),
    ("Kiên Giang", "An Giang"),
    ("Cần Thơ", "Cần Thơ"),
    ("Hậu Giang", "Cần Thơ"),
    ("Sóc Trăng", "Cần Thơ"),
    ("Bạc Liêu", "Cà Mau"),
    ("Cà Mau", "Cà Mau"),
];

/// Centrally-run cities among the 34, from the date they became one.
const CITIES: [(&str, (i32, u32, u32)); 9] = [
    ("Hà Nội", (2025, 7, 1)),
    ("Huế", (2025, 7, 1)),
    ("Hải Phòng", (2025, 7, 1)),
    ("Đà Nẵng", (2025, 7, 1)),
    ("Hồ Chí Minh", (2025, 7, 1)),
    ("Cần Thơ", (2025, 7, 1)),
    // From Wikipedia's account of the 2026 resolutions; check the resolution text before relying on it.
    ("Đồng Nai", (2026, 4, 30)),
    ("Quảng Ninh", (2026, 9, 1)),
    ("Bắc Ninh", (2026, 9, 20)),
];

/// Other ways people write a province, folded (lower case, no accents).
const ALIASES: [(&str, &str); 22] = [
    ("hcm", "Hồ Chí Minh"),
    ("tphcm", "Hồ Chí Minh"),
    ("tp hcm", "Hồ Chí Minh"),
    ("sai gon", "Hồ Chí Minh"),
    ("saigon", "Hồ Chí Minh"),
    ("sg", "Hồ Chí Minh"),
    ("hn", "Hà Nội"),
    ("ha tay", "Hà Nội"),
    ("brvt", "Bà Rịa – Vũng Tàu"),
    ("ba ria vung tau", "Bà Rịa – Vũng Tàu"),
    ("ba ria", "Bà Rịa – Vũng Tàu"),
    ("vung tau", "Bà Rịa – Vũng Tàu"),
    ("thua thien hue", "Huế"),
    ("tt hue", "Huế"),
    ("dak lak", "Đắk Lắk"),
    ("daklak", "Đắk Lắk"),
    ("dac lac", "Đắk Lắk"),
    ("dak nong", "Đắk Nông"),
    ("dn", "Đà Nẵng"),
    ("bd", "Bình Dương"),
    ("hp", "Hải Phòng"),
    ("ct", "Cần Thơ"),
];

/// Cities and districts whose name points to one province, for addresses without a province.
const PLACES: [(&str, &str); 88] = [
    ("Thủ Đức", "Hồ Chí Minh"),
    ("Bình Thạnh", "Hồ Chí Minh"),
    ("Gò Vấp", "Hồ Chí Minh"),
    ("Tân Bình", "Hồ Chí Minh"),
    ("Tân Phú", "Hồ Chí Minh"),
    ("Phú Nhuận", "Hồ Chí Minh"),
    ("Bình Tân", "Hồ Chí Minh"),
    ("Củ Chi", "Hồ Chí Minh"),
    ("Hóc Môn", "Hồ Chí Minh"),
    ("Bình Chánh", "Hồ Chí Minh"),
    ("Nhà Bè", "Hồ Chí Minh"),
    ("Cần Giờ", "Hồ Chí Minh"),
    ("Ba Đình", "Hà Nội"),
    ("Hoàn Kiếm", "Hà Nội"),
    ("Hai Bà Trưng", "Hà Nội"),
    ("Đống Đa", "Hà Nội"),
    ("Cầu Giấy", "Hà Nội"),
    ("Thanh Xuân", "Hà Nội"),
    ("Hoàng Mai", "Hà Nội"),
    ("Long Biên", "Hà Nội"),
    ("Tây Hồ", "Hà Nội"),
    ("Nam Từ Liêm", "Hà Nội"),
    ("Bắc Từ Liêm", "Hà Nội"),
    ("Hà Đông", "Hà Nội"),
    ("Sơn Tây", "Hà Nội"),
    ("Gia Lâm", "Hà Nội"),
    ("Đông Anh", "Hà Nội"),
    ("Sóc Sơn", "Hà Nội"),
    ("Hải Châu", "Đà Nẵng"),
    ("Thanh Khê", "Đà Nẵng"),
    ("Sơn Trà", "Đà Nẵng"),
    ("Ngũ Hành Sơn", "Đà Nẵng"),
    ("Liên Chiểu", "Đà Nẵng"),
    ("Cẩm Lệ", "Đà Nẵng"),
    ("Hòa Vang", "Đà Nẵng"),
    ("Hồng Bàng", "Hải Phòng"),
    ("Lê Chân", "Hải Phòng"),
    ("Ngô Quyền", "Hải Phòng"),
    ("Kiến An", "Hải Phòng"),
    ("Đồ Sơn", "Hải Phòng"),
    ("Ninh Kiều", "Cần Thơ"),
    ("Bình Thủy", "Cần Thơ"),
    ("Cái Răng", "Cần Thơ"),
    ("Ô Môn", "Cần Thơ"),
    ("Thủ Dầu Một", "Bình Dương"),
    ("Thuận An", "Bình Dương"),
    ("Dĩ An", "Bình Dương"),
    ("Bến Cát", "Bình Dương"),
    ("Tân Uyên", "Bình Dương"),
    ("Biên Hòa", "Đồng Nai"),
    ("Long Thành", "Đồng Nai"),
    ("Nhơn Trạch", "Đồng Nai"),
    ("Long Khánh", "Đồng Nai"),
    ("Trảng Bom", "Đồng Nai"),
    ("Phú Mỹ", "Bà Rịa – Vũng Tàu"),
    ("Côn Đảo", "Bà Rịa – Vũng Tàu"),
    ("Nha Trang", "Khánh Hòa"),
    ("Cam Ranh", "Khánh Hòa"),
    ("Đà Lạt", "Lâm Đồng"),
    ("Bảo Lộc", "Lâm Đồng"),
    ("Hạ Long", "Quảng Ninh"),
    ("Cẩm Phả", "Quảng Ninh"),
    ("Móng Cái", "Quảng Ninh"),
    ("Uông Bí", "Quảng Ninh"),
    ("Vinh", "Nghệ An"),
    ("Cửa Lò", "Nghệ An"),
    ("Rạch Giá", "Kiên Giang"),
    ("Phú Quốc", "Kiên Giang"),
    ("Hà Tiên", "Kiên Giang"),
    ("Quy Nhơn", "Bình Định"),
    ("Tuy Hòa", "Phú Yên"),
    ("Pleiku", "Gia Lai"),
    ("Buôn Ma Thuột", "Đắk Lắk"),
    ("Phan Thiết", "Bình Thuận"),
    ("Mũi Né", "Bình Thuận"),
    ("Phan Rang", "Ninh Thuận"),
    ("Hội An", "Quảng Nam"),
    ("Tam Kỳ", "Quảng Nam"),
    ("Mỹ Tho", "Tiền Giang"),
    ("Long Xuyên", "An Giang"),
    ("Châu Đốc", "An Giang"),
    ("Sầm Sơn", "Thanh Hóa"),
    ("Đồng Hới", "Quảng Bình"),
    ("Sa Pa", "Lào Cai"),
    ("Từ Sơn", "Bắc Ninh"),
    ("Vĩnh Yên", "Vĩnh Phúc"),
    ("Phúc Yên", "Vĩnh Phúc"),
    ("Phủ Lý", "Hà Nam"),
];

/// Words that say what kind of unit follows, folded, longest first.
const UNIT_WORDS: [&str; 16] = [
    "thanh pho",
    "thi tran",
    "thi xa",
    "phuong",
    "quan",
    "huyen",
    "tinh",
    "tp",
    "tx",
    "tt",
    "xa",
    "p",
    "q",
    "h",
    "t",
    "x",
];

/// A comma-separated part with its unit word removed and folded: "TP. Hồ Chí Minh" → "ho chi minh".
fn bare(part: &str) -> String {
    let mut s = fold(part).replace(['.', '-', '–', '_'], " ");
    s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    for w in UNIT_WORDS {
        if let Some(rest) = s.strip_prefix(w)
            && rest.starts_with(' ')
        {
            return rest.trim().to_string();
        }
    }
    // "TP.HCM" and "Q1" are written without a space.
    for w in ["tp", "q", "p"] {
        if let Some(rest) = s.strip_prefix(w)
            && !rest.is_empty()
            && (rest == "hcm" || rest.chars().all(|c| c.is_ascii_digit()))
        {
            return rest.to_string();
        }
    }
    s
}

#[derive(Clone, Debug, PartialEq)]
pub enum How {
    /// A part of the address is the province's name or a known way of writing it.
    Named,
    /// No province, but a city or district that belongs to one.
    FromPlace(String),
    /// Within one letter of a province's name.
    Typo,
    /// The last words of an address written without commas: this many words.
    AtEnd(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    /// One of the 63 provinces.
    pub old: &'static str,
    pub how: How,
    /// Index of the comma-separated part that named it.
    pub part: usize,
}

fn canonical(name: &str) -> &'static str {
    PROVINCES
        .iter()
        .find(|(p, _)| *p == name)
        .map(|(p, _)| *p)
        .expect("a province")
}

/// A name folded with its dash removed: "Bà Rịa – Vũng Tàu" → "ba ria vung tau".
fn plain(name: &str) -> String {
    fold(name)
        .replace(['–', '-'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The province a part names, once passed through `bare`: its name or a known way of writing it.
fn named(b: &str) -> Option<&'static str> {
    if let Some((name, _)) = PROVINCES.iter().find(|(p, _)| plain(p) == b) {
        return Some(name);
    }
    let squashed = b.replace(' ', "");
    ALIASES
        .iter()
        .find(|(a, _)| *a == b || a.replace(' ', "") == squashed)
        .map(|(_, name)| canonical(name))
}

/// Whether a part starts with a word for a district, ward or commune ("Q.", "huyện", "xã").
fn below_province(part: &str) -> bool {
    let s = fold(part).replace(['.', '-', '–', '_'], " ");
    let words: Vec<&str> = s.split_whitespace().take(2).collect();
    match words.as_slice() {
        ["thi", "tran" | "xa", ..] => true,
        [w, ..] => matches!(
            *w,
            "quan" | "huyen" | "phuong" | "xa" | "q" | "h" | "p" | "x" | "tx"
        ),
        [] => false,
    }
}

/// Words before a name that make it a street: "Xa lộ Hà Nội" is a road in Hồ Chí Minh City.
const STREET_WORDS: [&str; 6] = ["duong", "pho", "lo", "ngo", "hem", "kiet"];

/// The old province an address is in, if any part of it says so. Parts are read from the end,
/// and the surest evidence wins: a name, then a city or district, then a spelling one letter
/// off, then the last words of an address written without commas.
pub fn find_province(address: &str) -> Option<Found> {
    let parts: Vec<&str> = address.split([',', ';', '\n']).collect();
    let folded: Vec<String> = parts.iter().map(|p| bare(p)).collect();
    // 1. A part that is a province name or a known way of writing it.
    for (i, b) in folded.iter().enumerate().rev() {
        if let Some(old) = named(b) {
            return Some(Found {
                old,
                how: How::Named,
                part: i,
            });
        }
    }
    // 2. A city or district that belongs to one province.
    for (i, b) in folded.iter().enumerate().rev() {
        if let Some((place, name)) = PLACES.iter().find(|(p, _)| fold(p) == *b) {
            return Some(Found {
                old: canonical(name),
                how: How::FromPlace(place.to_string()),
                part: i,
            });
        }
    }
    // 3. Within one letter of a name (six letters or more), unless the part says it is a
    //    district or ward.
    for (i, b) in folded.iter().enumerate().rev() {
        if b.len() < 6 || below_province(parts[i]) {
            continue;
        }
        let close: Vec<&str> = PROVINCES
            .iter()
            .map(|(p, _)| *p)
            .filter(|p| levenshtein(&fold(p), b) == 1)
            .collect();
        if let [one] = close.as_slice() {
            return Some(Found {
                old: one,
                how: How::Typo,
                part: i,
            });
        }
    }
    // 4. The last words of the last part: "88 Nguyễn Văn Linh Q7 HCM". Names only, not
    //    districts, because streets are often named after districts.
    let (i, last) = parts
        .iter()
        .enumerate()
        .rev()
        .find(|(_, p)| !p.trim().is_empty())?;
    let tokens: Vec<&str> = last.split_whitespace().collect();
    for k in (1..=4.min(tokens.len().saturating_sub(1))).rev() {
        let tail = tokens[tokens.len() - k..].join(" ");
        let before = fold(tokens[tokens.len() - k - 1]);
        if (k == 1 && fold(&tail).chars().filter(|c| c.is_alphanumeric()).count() < 3)
            || STREET_WORDS.contains(&before.as_str())
        {
            continue;
        }
        if let Some(old) = named(&bare(&tail)) {
            return Some(Found {
                old,
                how: How::AtEnd(k),
                part: i,
            });
        }
    }
    None
}

/// The province an old province belongs to on a date, and whether it is a city then.
pub fn province_on(old: &str, date: Date) -> (String, bool) {
    let merged = date >= day(2025, 7, 1);
    let name = if merged {
        PROVINCES
            .iter()
            .find(|(p, _)| *p == old)
            .map_or(old, |(_, n)| *n)
    } else {
        old
    };
    let city = CITIES
        .iter()
        .any(|(c, (y, m, d))| *c == name && date >= day(*y, *m, *d))
        || (!merged
            && matches!(
                old,
                "Hà Nội" | "Hải Phòng" | "Đà Nẵng" | "Hồ Chí Minh" | "Cần Thơ" | "Huế"
            ));
    (name.to_string(), city)
}

fn full_name(name: &str, city: bool) -> String {
    match (name, city) {
        ("Hồ Chí Minh", _) => "Thành phố Hồ Chí Minh".into(),
        (n, true) => format!("Thành phố {n}"),
        (n, false) => format!("Tỉnh {n}"),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Normalized {
    pub old: Option<&'static str>,
    pub how: Option<How>,
    /// The address with the province written in full and the district part removed.
    pub address: String,
    pub notes: Vec<String>,
}

/// Rewrite an address for `date`: the province by its name on that date, and from 1 July 2025
/// without the district, which no longer exists.
pub fn normalize(address: &str, date: Date) -> Normalized {
    let parts: Vec<String> = address
        .split([',', ';', '\n'])
        .map(|p| p.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|p| !p.is_empty())
        .collect();
    let joined = parts.join(", ");
    let Some(found) = find_province(&joined) else {
        return Normalized {
            old: None,
            how: None,
            address: joined,
            notes: vec!["no province found: ask the customer".into()],
        };
    };
    let (new, city) = province_on(found.old, date);
    let mut notes = Vec::new();
    let merged = date >= day(2025, 7, 1);
    let mut kept = Vec::new();
    for (i, p) in parts.iter().enumerate() {
        if i == found.part {
            match &found.how {
                How::Named | How::Typo => continue,
                How::AtEnd(k) => {
                    let tokens: Vec<&str> = p.split_whitespace().collect();
                    kept.push(tokens[..tokens.len() - k].join(" "));
                    if merged {
                        notes.push(
                            "written without commas: a district in it, if any, is left in place"
                                .into(),
                        );
                    }
                    continue;
                }
                How::FromPlace(_) => {}
            }
        }
        let f = fold(p);
        let district = ["quan ", "huyen ", "q.", "q ", "h.", "thi xa ", "tx "]
            .iter()
            .any(|w| f.starts_with(w))
            || matches!(&found.how, How::FromPlace(_) if i == found.part)
            || (f.starts_with("tp") || f.starts_with("thanh pho")) && i + 1 < parts.len();
        if merged && district {
            notes.push(format!("removed \"{p}\": districts no longer exist"));
            continue;
        }
        kept.push(p.clone());
    }
    if merged && new != found.old {
        notes.push(format!(
            "{} is now part of {}",
            found.old,
            full_name(&new, city)
        ));
    }
    if merged {
        notes.push(
            "the ward or commune may have merged too: check it against the province's list".into(),
        );
    }
    if found.how == How::Typo {
        notes.push(format!("read as {} (spelling)", found.old));
    }
    kept.push(full_name(&new, city));
    Normalized {
        old: Some(found.old),
        how: Some(found.how),
        address: kept.join(", "),
        notes,
    }
}

/// The rule many lists start with: the last part, exactly as written, against the 63 names.
pub fn naive_province(address: &str) -> Option<&'static str> {
    let last = address.rsplit(',').next()?.trim();
    let last = last
        .trim_start_matches("Tỉnh ")
        .trim_start_matches("Thành phố ")
        .trim_start_matches("TP. ");
    PROVINCES.iter().find(|(p, _)| *p == last).map(|(p, _)| *p)
}

// ---------------------------------------------------------------------------------------------
// Test addresses.

const STREETS: [&str; 10] = [
    "Lê Lợi",
    "Nguyễn Huệ",
    "Trần Hưng Đạo",
    "Nguyễn Trãi",
    "Lý Thường Kiệt",
    "Quang Trung",
    "Lê Duẩn",
    "Hùng Vương",
    "Phan Chu Trinh",
    "Nguyễn Văn Cừ",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Style {
    Full,
    Short,
    NoAccents,
    Abbreviated,
    Typo,
    OnlyDistrict,
}

impl Style {
    pub const ALL: [Style; 6] = [
        Style::Full,
        Style::Short,
        Style::NoAccents,
        Style::Abbreviated,
        Style::Typo,
        Style::OnlyDistrict,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Style::Full => "full (\"Tỉnh Bình Định\")",
            Style::Short => "name only (\"Bình Định\")",
            Style::NoAccents => "no accents, lower case (\"binh dinh\")",
            Style::Abbreviated => "abbreviated (\"TP.HCM\", \"BRVT\", \"T. Bình Định\")",
            Style::Typo => "one letter wrong (\"Bình Đinh\")",
            Style::OnlyDistrict => "no province, a known city or district",
        }
    }
}

pub struct Example {
    pub address: String,
    pub old: &'static str,
    pub style: Style,
}

/// Addresses in every style for every province, with the province they are in.
pub fn examples(seed: u64) -> Vec<Example> {
    let mut rng = Rng::new(seed);
    let mut out = Vec::new();
    for (old, _) in PROVINCES {
        let city = matches!(
            old,
            "Hà Nội" | "Hải Phòng" | "Đà Nẵng" | "Hồ Chí Minh" | "Cần Thơ" | "Huế"
        );
        let places: Vec<&str> = PLACES
            .iter()
            .filter(|(_, p)| *p == old)
            .map(|(n, _)| *n)
            .collect();
        for style in Style::ALL {
            let street = format!("{} {}", rng.range(1, 400), rng.pick(&STREETS));
            let ward = format!("Phường {}", rng.range(1, 15));
            let district = places
                .first()
                .map(|p| format!("{} {p}", if city { "Quận" } else { "Thành phố" }))
                .unwrap_or_else(|| "Huyện Mẫu Sơn".to_string());
            let province = match style {
                Style::Full => full_name(old, city),
                Style::Short => old.to_string(),
                Style::NoAccents => fold(old),
                Style::Abbreviated => match old {
                    "Hồ Chí Minh" => "TP.HCM".into(),
                    "Hà Nội" => "HN".into(),
                    "Bà Rịa – Vũng Tàu" => "BRVT".into(),
                    o if city => format!("Tp. {o}"),
                    o => format!("T. {o}"),
                },
                Style::Typo => {
                    let mut chars: Vec<char> = old.chars().collect();
                    let letters: Vec<usize> = (1..chars.len())
                        .filter(|&i| chars[i].is_alphabetic())
                        .collect();
                    let at = *rng.pick(&letters);
                    chars[at] = if fold(&chars[at].to_string()) == chars[at].to_string() {
                        'x'
                    } else {
                        fold(&chars[at].to_string()).chars().next().unwrap_or('x')
                    };
                    chars.into_iter().collect()
                }
                Style::OnlyDistrict => String::new(),
            };
            let address = if style == Style::OnlyDistrict {
                let Some(place) = places.first() else {
                    continue;
                };
                format!("{street}, {ward}, {place}")
            } else {
                format!("{street}, {ward}, {district}, {province}")
            };
            out.push(Example {
                address,
                old,
                style,
            });
        }
    }
    out
}

/// Hand-written addresses: (address, the old province, or None when it cannot be told).
pub const HARD: [(&str, Option<&str>); 14] = [
    ("KCN VSIP 1, Thuận An, BD", Some("Bình Dương")),
    ("Tp. Vũng Tàu", Some("Bà Rịa – Vũng Tàu")),
    ("Bãi Trường, Phú Quốc", Some("Kiên Giang")),
    ("Ấp 3, xã Tân Thạnh, huyện Châu Thành", None),
    ("45 Bạch Đằng, Q. Hải Châu", Some("Đà Nẵng")),
    ("số 7 ngõ 15 Ngọc Lâm, Long Biên", Some("Hà Nội")),
    ("12 Lê Lợi, Hội An, Quảng Nam", Some("Quảng Nam")),
    ("Xóm 2, Hà Tây", Some("Hà Nội")),
    ("88 Nguyễn Văn Linh Q7 HCM", Some("Hồ Chí Minh")),
    ("Đường 3/2, P.10, Q.10, Sài Gòn", Some("Hồ Chí Minh")),
    ("thon 5 xa ea tu tp buon ma thuot dak lak", Some("Đắk Lắk")),
    ("Lô B2 KCN Tân Bình", Some("Hồ Chí Minh")),
    ("21 Trần Phú, Hải Dương", Some("Hải Dương")),
    ("Phường Bến Nghé, Quận 1", None),
];

/// More hand-written addresses, written after the first run and before the two fixes in
/// `find_province` (places before spelling; the last words of an address without commas). The
/// author knew how the code works, so this is a check, not an independent test.
pub const UNSEEN: [(&str, Option<&str>); 15] = [
    ("123 Nguyễn Trãi P2 Q5 TPHCM", Some("Hồ Chí Minh")),
    ("Số 9 Lý Thường Kiệt, Hoàn Kiếm", Some("Hà Nội")),
    ("Tổ 4, phường Quang Trung, Quy Nhơn", Some("Bình Định")),
    ("ấp Phú Hòa, xã Phú An, huyện Phú Tân", None),
    ("12 Hùng Vương, Tp Pleiku, Gia Lai", Some("Gia Lai")),
    ("45 Ngô Quyền, Phường 6, Quận 10", Some("Hồ Chí Minh")),
    ("Lô 5 KCN Long Hậu, Cần Giuộc, Long An", Some("Long An")),
    (
        "thôn Phú Lộc, xã Hòa Phong, Hòa Vang, Đà Nẵng",
        Some("Đà Nẵng"),
    ),
    ("87 Trần Hưng Đạo, TP Phan Thiết", Some("Bình Thuận")),
    (
        "số 2 đường 30/4, phường 9, Tp. Vũng Tàu, Bà Rịa Vũng Tàu",
        Some("Bà Rịa – Vũng Tàu"),
    ),
    ("Ninh Kieu Can Tho", Some("Cần Thơ")),
    ("Hai Bà Trưng, Q1", Some("Hồ Chí Minh")),
    ("Xã Tân Lập, Đồng Phú, Bình Phước", Some("Bình Phước")),
    ("22 Lê Duẩn, Buôn Ma Thuột", Some("Đắk Lắk")),
    ("56 Xa lộ Hà Nội, phường Hiệp Phú", Some("Hồ Chí Minh")),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sixty_three_provinces_become_thirty_four() {
        let mut new: Vec<&str> = PROVINCES.iter().map(|(_, n)| *n).collect();
        new.sort_unstable();
        new.dedup();
        assert_eq!(new.len(), 34);
        let unchanged = PROVINCES.iter().filter(|(o, n)| o == n).count();
        assert_eq!(
            unchanged, 34,
            "each new province keeps the name of one old one"
        );
        // The 11 the resolution leaves as they were.
        let mut alone: Vec<&str> = new
            .iter()
            .copied()
            .filter(|n| PROVINCES.iter().filter(|(_, m)| m == n).count() == 1)
            .collect();
        alone.sort_unstable();
        let mut expected = [
            "Cao Bằng",
            "Điện Biên",
            "Hà Tĩnh",
            "Lai Châu",
            "Lạng Sơn",
            "Nghệ An",
            "Quảng Ninh",
            "Thanh Hóa",
            "Sơn La",
            "Hà Nội",
            "Huế",
        ];
        expected.sort_unstable();
        assert_eq!(alone, expected);
    }

    #[test]
    fn the_province_depends_on_the_date() {
        assert_eq!(
            province_on("Bình Dương", day(2025, 6, 30)),
            ("Bình Dương".into(), false)
        );
        assert_eq!(
            province_on("Bình Dương", day(2025, 7, 1)),
            ("Hồ Chí Minh".into(), true)
        );
        assert_eq!(
            province_on("Bình Phước", day(2026, 1, 1)),
            ("Đồng Nai".into(), false)
        );
        assert_eq!(
            province_on("Bình Phước", day(2026, 5, 1)),
            ("Đồng Nai".into(), true)
        );
        assert!(!province_on("Bắc Giang", day(2026, 9, 19)).1);
        assert_eq!(
            province_on("Bắc Giang", day(2026, 9, 20)),
            ("Bắc Ninh".into(), true)
        );
    }

    #[test]
    fn messy_ways_of_writing_a_province_are_read() {
        let old = |a: &str| find_province(a).map(|f| f.old);
        assert_eq!(old("123 Lê Lợi, P.2, Q.5, TP.HCM"), Some("Hồ Chí Minh"));
        assert_eq!(old("so 45 le loi, phuong 3, binh dinh"), Some("Bình Định"));
        assert_eq!(old("Khu phố 2, BRVT"), Some("Bà Rịa – Vũng Tàu"));
        assert_eq!(old("12 Hùng Vương, Bình Đinh"), Some("Bình Định"));
        assert_eq!(old("KCN VSIP, Thuận An"), Some("Bình Dương"));
        assert_eq!(old("Ấp 3, huyện Châu Thành"), None);
    }

    #[test]
    fn an_exact_district_beats_a_province_one_letter_away() {
        // "Gia Lâm" is one letter from "Gia Lai", "Phúc Yên" from "Phú Yên".
        assert_eq!(
            find_province("12 Lê Lợi, Gia Lâm").map(|f| f.old),
            Some("Hà Nội")
        );
        assert_eq!(
            find_province("3 Hùng Vương, Phúc Yên").map(|f| f.old),
            Some("Vĩnh Phúc")
        );
    }

    #[test]
    fn the_last_words_name_the_province_when_there_are_no_commas() {
        let found = find_province("88 Nguyễn Văn Linh Q7 HCM").unwrap();
        assert_eq!((found.old, found.how), ("Hồ Chí Minh", How::AtEnd(1)));
        // A street named after a province is not the province.
        assert_eq!(find_province("56 Xa lộ Hà Nội"), None);
        let n = normalize("88 Nguyễn Văn Linh Q7 HCM", day(2026, 12, 24));
        assert_eq!(n.address, "88 Nguyễn Văn Linh Q7, Thành phố Hồ Chí Minh");
    }

    #[test]
    fn an_old_address_is_rewritten_for_today() {
        let n = normalize(
            "15 Lê Lợi, Phường 3, Thành phố Thủ Dầu Một, Tỉnh Bình Dương",
            day(2026, 12, 24),
        );
        assert_eq!(n.address, "15 Lê Lợi, Phường 3, Thành phố Hồ Chí Minh");
        assert!(n.notes.iter().any(|x| x.contains("Thủ Dầu Một")));
        assert!(
            n.notes
                .iter()
                .any(|x| x.contains("now part of Thành phố Hồ Chí Minh"))
        );
        let before = normalize("15 Lê Lợi, Phường 3, Tỉnh Bình Dương", day(2025, 1, 1));
        assert_eq!(before.address, "15 Lê Lợi, Phường 3, Tỉnh Bình Dương");
    }
}
