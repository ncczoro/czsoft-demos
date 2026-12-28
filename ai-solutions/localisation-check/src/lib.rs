//! Compares translated interface texts with the original and finds what breaks the product: lost
//! placeholders and tags, missing plural forms, wrong numbers, texts that do not fit the button.
//!
//! No model takes part. Whether a sentence sounds good is for a native speaker; whether `{name}` is
//! still in it is for a program, in every language, on every build.

pub mod message;
pub mod plural;

use message::{Part, read, slots, visible};
use serde_json::Value;
use std::collections::BTreeMap;

pub type Texts = BTreeMap<String, String>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Something shows wrongly or crashes.
    Error,
    /// A person should have a look.
    Look,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub level: Level,
    pub key: String,
    pub rule: &'static str,
    pub note: String,
}

/// `{"menu": {"save": "Save"}}` becomes `menu.save`.
pub fn flatten(v: &Value) -> Texts {
    fn walk(v: &Value, path: &str, out: &mut Texts) {
        match v {
            Value::Object(m) => {
                for (k, v) in m {
                    walk(
                        v,
                        &if path.is_empty() {
                            k.clone()
                        } else {
                            format!("{path}.{k}")
                        },
                        out,
                    );
                }
            }
            Value::String(s) => {
                out.insert(path.into(), s.clone());
            }
            _ => {}
        }
    }
    let mut out = Texts::new();
    walk(v, "", &mut out);
    out
}

fn tags(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(i) = rest.find('<') {
        rest = &rest[i + 1..];
        let Some(end) = rest.find('>') else { break };
        let name: String = rest[..end]
            .trim_end_matches('/')
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .to_string();
        let plain = name.trim_start_matches('/');
        // "a < b > c" has no tag: a name follows the bracket at once.
        let tight = !rest.starts_with(char::is_whitespace);
        if tight && !plain.is_empty() && plain.chars().all(|c| c.is_ascii_alphanumeric()) {
            out.push(name);
        }
        rest = &rest[end + 1..];
    }
    out
}

/// Every opened tag is closed, in the right order.
fn nested(tags: &[String]) -> bool {
    let mut open: Vec<&str> = Vec::new();
    for t in tags {
        if let Some(name) = t.strip_prefix('/') {
            if open.pop() != Some(name) {
                return false;
            }
        } else if !matches!(t.as_str(), "br" | "hr" | "img") {
            open.push(t);
        }
    }
    open.is_empty()
}

/// Numbers in a text without their separators, so that 1,000 and 1.000 are the same.
fn numbers(s: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut now = String::new();
    let chars: Vec<char> = s.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        // Arabic, Persian and Hindi digits count as well.
        let digit = c.to_digit(10).or_else(|| {
            let u = *c as u32;
            [0x660, 0x6f0, 0x966]
                .iter()
                .find_map(|z| (*z..*z + 10).contains(&u).then(|| u - z))
        });
        if let Some(d) = digit {
            now.push(char::from_digit(d, 10).unwrap_or('0'));
        } else if !now.is_empty()
            && !(matches!(c, '.' | ',' | '\u{a0}' | '\u{202f}')
                && chars.get(i + 1).is_some_and(|n| n.is_numeric()))
        {
            out.push(std::mem::take(&mut now));
        }
    }
    if !now.is_empty() {
        out.push(now);
    }
    out.sort();
    out
}

fn script(c: char) -> &'static str {
    match c as u32 {
        0x41..=0x24f | 0x1e00..=0x1eff => "Latin",
        0x370..=0x3ff | 0x1f00..=0x1fff => "Greek",
        0x400..=0x52f => "Cyrillic",
        0x590..=0x5ff => "Hebrew",
        0x600..=0x6ff | 0x750..=0x77f => "Arabic",
        0x900..=0x97f => "Devanagari",
        0xe00..=0xe7f => "Thai",
        0x3040..=0x30ff | 0x3400..=0x9fff => "Han or Kana",
        0xac00..=0xd7af | 0x1100..=0x11ff => "Hangul",
        _ => "other",
    }
}

fn own_script(language: &str) -> Option<&'static str> {
    Some(match language {
        "ru" | "uk" | "bg" | "be" | "sr" => "Cyrillic",
        "el" => "Greek",
        "he" => "Hebrew",
        "ar" | "fa" => "Arabic",
        "hi" => "Devanagari",
        "th" => "Thai",
        "ja" | "zh" => "Han or Kana",
        "ko" => "Hangul",
        _ => return None,
    })
}

/// A word with letters of two alphabets, such as a Latin "a" in a Russian word: search and screen
/// readers stumble over it, and no eye sees it.
fn mixed_word(s: &str) -> Option<&str> {
    s.split(|c: char| !c.is_alphabetic()).find(|w| {
        let mut kinds: Vec<&str> = w
            .chars()
            .map(script)
            .filter(|k| matches!(*k, "Latin" | "Greek" | "Cyrillic"))
            .collect();
        kinds.sort_unstable();
        kinds.dedup();
        kinds.len() > 1
    })
}

fn ending(s: &str) -> Option<char> {
    let c = s.trim_end().chars().last()?;
    Some(match c {
        '：' => ':',
        '？' | '؟' | ';' | '\u{37e}' => '?',
        '！' => '!',
        c if matches!(c, ':' | '?' | '!') => c,
        _ => return None,
    })
}

const SUFFIXES: [&str; 6] = ["_zero", "_one", "_two", "_few", "_many", "_other"];

/// The key without a plural suffix: `files_few` belongs to `files`, if the original has `files_one` and
/// `files_other`. A key that only happens to end in "_other" is none.
fn family<'a>(key: &'a str, source: &Texts) -> Option<&'a str> {
    SUFFIXES
        .iter()
        .find_map(|s| key.strip_suffix(s))
        .filter(|f| {
            ["one", "other"]
                .iter()
                .all(|s| source.contains_key(&format!("{f}_{s}")))
        })
}

/// Numbers a reader can try, for a form that is missing.
fn sample_numbers(language: &str, form: &str) -> String {
    let fits: Vec<String> = (0..1_000)
        .map(|n| n.to_string())
        .filter(|n| plural::Number::read(n).and_then(|x| plural::form(language, x)) == Some(form))
        .take(3)
        .collect();
    fits.join(", ")
}

/// Forms this language cannot do without. For French, Spanish, Italian and Portuguese CLDR has a form
/// for whole millions that hardly anyone uses. Vietnamese has had a form for 0 and 1 since CLDR 49,
/// although its nouns do not change.
fn needed(language: &str) -> Vec<&'static str> {
    plural::forms(language)
        .iter()
        .copied()
        .filter(|f| *f != "other" && language != "vi")
        .collect()
}

pub fn check(
    language: &str,
    source: &Texts,
    target: &Texts,
    limits: &BTreeMap<String, usize>,
) -> Vec<Finding> {
    let base = language.split(['-', '_']).next().unwrap_or(language);
    let known = plural::LANGUAGES.contains(&base) || matches!(base, "zh" | "th");
    let mut out = Vec::new();
    let mut add = |level, key: &str, rule, note: String| {
        out.push(Finding {
            level,
            key: key.into(),
            rule,
            note,
        })
    };
    for (key, text) in source {
        // Keys like files_one and files_other: the other language may need more or fewer of them.
        if let Some(f) = family(key, source) {
            if key.ends_with("_other") && known {
                for form in needed(base).into_iter().chain(["other"]) {
                    if !target.contains_key(&format!("{f}_{form}")) {
                        let note = format!(
                            "the form \"{form}\" is missing, used for {}",
                            sample_numbers(base, form)
                        );
                        add(Level::Error, f, "plural form missing", note);
                    }
                }
            }
            if !target.contains_key(key) {
                continue;
            }
        }
        let Some(other) = target.get(key) else {
            add(Level::Error, key, "missing", text.clone());
            continue;
        };
        if other.trim().is_empty() && !text.trim().is_empty() {
            add(Level::Error, key, "empty", text.clone());
            continue;
        }
        let Some(from) = read(text) else { continue };
        let Some(to) = read(other) else {
            add(Level::Error, key, "brackets do not match", other.clone());
            continue;
        };
        let (a, b) = (slots(&from), slots(&to));
        for lost in a.iter().filter(|s| !b.contains(s)) {
            add(Level::Error, key, "placeholder lost", lost.clone());
        }
        for new in b.iter().filter(|s| !a.contains(s)) {
            add(Level::Error, key, "placeholder unknown", new.clone());
        }
        let plurals = |parts: &[Part]| {
            parts
                .iter()
                .filter(|p| matches!(p, Part::Cases(_, k, _) if k == "plural"))
                .count()
        };
        for p in &to {
            let Part::Cases(name, kind, cases) = p else {
                continue;
            };
            let has = |f: &str| cases.iter().any(|(c, _)| c == f);
            if !has("other") {
                add(
                    Level::Error,
                    key,
                    "plural form missing",
                    format!("{name}: \"other\" is always needed"),
                );
            }
            if kind == "plural" && known {
                for form in needed(base) {
                    // `=1` does the work of "one" where only 1 takes that form.
                    let exact = match form {
                        "zero" => has("=0"),
                        "one" => {
                            has("=1") && !matches!(base, "ru" | "uk" | "hr" | "lt" | "lv" | "sl")
                        }
                        "two" => has("=2") && base != "sl",
                        _ => false,
                    };
                    if !has(form) && !exact {
                        add(
                            Level::Error,
                            key,
                            "plural form missing",
                            format!(
                                "{name}: \"{form}\", used for {}",
                                sample_numbers(base, form)
                            ),
                        );
                    }
                }
            }
        }
        if plurals(&from) > 0 && plurals(&to) == 0 && known && plural::forms(base).len() > 1 {
            add(
                Level::Error,
                key,
                "plural form missing",
                "one text for all numbers".into(),
            );
        }
        let (x, y) = (tags(text), tags(other));
        let count = |t: &[String]| {
            let mut t = t.to_vec();
            t.sort();
            t
        };
        // Each case of a plural has its own copy of a tag, so only texts without plurals are counted.
        if (plurals(&from) == 0 && count(&x) != count(&y)) || (nested(&x) && !nested(&y)) {
            add(
                Level::Error,
                key,
                "tags differ",
                format!("{} / {}", x.join(" "), y.join(" ")),
            );
        }
        if let Some(limit) = limits.get(key) {
            let n = visible(&to).chars().count();
            if n > *limit {
                add(
                    Level::Error,
                    key,
                    "too long",
                    format!("{n} letters, {limit} fit: {other}"),
                );
            }
        }
        let (seen, orig) = (visible(&to), visible(&from));
        if plurals(&from) == 0 && numbers(&orig) != numbers(&seen) {
            add(
                Level::Look,
                key,
                "numbers differ",
                format!("{orig} / {seen}"),
            );
        }
        let words = orig
            .split(|c: char| !c.is_alphabetic())
            .filter(|w| w.len() > 3)
            .count();
        let foreign = own_script(base).is_some_and(|s| {
            words > 0
                && orig.split_whitespace().count() > 1
                && !seen.chars().any(|c| script(c) == s)
        });
        if (seen == orig && words > 1) || foreign {
            add(Level::Look, key, "not translated", seen.clone());
        }
        if let Some(w) = mixed_word(&seen) {
            add(
                Level::Look,
                key,
                "letters of two alphabets in a word",
                w.into(),
            );
        }
        let edge = |s: &str| {
            (
                s.starts_with(char::is_whitespace),
                s.ends_with(char::is_whitespace),
            )
        };
        if edge(text) != edge(other) {
            add(
                Level::Look,
                key,
                "blank at the edge",
                format!("\"{other}\""),
            );
        }
        if ending(text) != ending(other) {
            add(
                Level::Look,
                key,
                "other mark at the end",
                format!("{orig} / {seen}"),
            );
        }
    }
    for key in target.keys().filter(|k| !source.contains_key(*k)) {
        if family(key, source).is_none() {
            add(Level::Look, key, "not in the original", target[key].clone());
        }
    }
    out.sort_by(|a, b| a.level.cmp(&b.level).then(a.key.cmp(&b.key)));
    out
}

pub const SOURCE: [(&str, &str); 10] = [
    ("greeting", "Hello {name}"),
    ("files", "{n, plural, one {# file} other {# files}}"),
    ("price", "From {price} a month"),
    ("trial", "Try it free for 30 days"),
    ("save", "Save"),
    (
        "terms",
        "I accept the <a>terms</a> and the <b>privacy notice</b>",
    ),
    ("error", "Something went wrong. Try again."),
    ("delete", "Delete {file}?"),
    ("photos", "Up to %d photos, 25 MB each"),
    ("search", "Search:"),
];

pub const TARGETS: [(&str, [&str; 10]); 8] = [
    (
        "de",
        [
            "Hallo {name}",
            "{n, plural, one {# Datei} other {# Dateien}}",
            "Ab {price} im Monat",
            "30 Tage kostenlos testen",
            "Speichern",
            "Ich akzeptiere die <a>Bedingungen</a> und den <b>Datenschutzhinweis</b>",
            "Etwas ist schiefgelaufen. Versuchen Sie es noch einmal.",
            "{file} löschen?",
            "Bis zu %d Fotos, je 25 MB",
            "Suche:",
        ],
    ),
    (
        "fr",
        [
            "Bonjour {name}",
            "{n, plural, one {# fichier} many {# de fichiers} other {# fichiers}}",
            "À partir de {price} par mois",
            "Essai gratuit pendant 30 jours",
            "Enregistrer",
            "J’accepte les <a>conditions</a> et l’<b>avis de confidentialité</b>",
            "Une erreur est survenue. Réessayez.",
            "Supprimer {file}\u{202f}?",
            "Jusqu’à %d photos de 25 Mo",
            "Recherche\u{a0}:",
        ],
    ),
    (
        "es",
        [
            "Hola, {name}",
            "{n, plural, one {# archivo} many {# de archivos} other {# archivos}}",
            "Desde {price} al mes",
            "Pruébalo gratis durante 30 días",
            "Guardar",
            "Acepto las <a>condiciones</a> y el <b>aviso de privacidad</b>",
            "Algo ha salido mal. Inténtalo de nuevo.",
            "¿Eliminar {file}?",
            "Hasta %d fotos de 25 MB cada una",
            "Buscar:",
        ],
    ),
    (
        "pl",
        [
            "Cześć, {name}",
            "{n, plural, one {# plik} few {# pliki} many {# plików} other {# pliku}}",
            "Od {price} miesięcznie",
            "Wypróbuj za darmo przez 30 dni",
            "Zapisz",
            "Akceptuję <a>regulamin</a> i <b>informację o prywatności</b>",
            "Coś poszło nie tak. Spróbuj ponownie.",
            "Usunąć {file}?",
            "Do %d zdjęć po 25 MB",
            "Szukaj:",
        ],
    ),
    (
        "ru",
        [
            "Здравствуйте, {name}",
            "{n, plural, one {# файл} few {# файла} many {# файлов} other {# файла}}",
            "От {price} в месяц",
            "Попробуйте бесплатно в течение 30 дней",
            "Сохранить",
            "Я принимаю <a>условия</a> и <b>уведомление о конфиденциальности</b>",
            "Что-то пошло не так. Попробуйте ещё раз.",
            "Удалить {file}?",
            "До %d фотографий по 25 МБ",
            "Поиск:",
        ],
    ),
    (
        "ar",
        [
            "مرحبًا {name}",
            "{n, plural, zero {لا ملفات} one {ملف واحد} two {ملفان} few {# ملفات} many {# ملفًا} other {# ملف}}",
            "ابتداءً من {price} شهريًا",
            "جرّبه مجانًا لمدة 30 يومًا",
            "حفظ",
            "أوافق على <a>الشروط</a> و<b>إشعار الخصوصية</b>",
            "حدث خطأ ما. حاول مرة أخرى.",
            "حذف {file}؟",
            "حتى %d صورة، 25 ميغابايت لكل منها",
            "بحث:",
        ],
    ),
    (
        "ja",
        [
            "{name}さん、こんにちは",
            "{n, plural, other {#個のファイル}}",
            "月額{price}から",
            "30日間無料でお試しください",
            "保存",
            "<a>利用規約</a>と<b>プライバシー通知</b>に同意します",
            "問題が発生しました。もう一度お試しください。",
            "{file}を削除しますか？",
            "写真は%d枚まで、各25 MB",
            "検索：",
        ],
    ),
    (
        "vi",
        [
            "Xin chào {name}",
            "{n, plural, other {# tệp}}",
            "Từ {price} một tháng",
            "Dùng thử miễn phí 30 ngày",
            "Lưu",
            "Tôi đồng ý với <a>điều khoản</a> và <b>thông báo quyền riêng tư</b>",
            "Đã có lỗi. Hãy thử lại.",
            "Xóa {file}?",
            "Tối đa %d ảnh, mỗi ảnh 25 MB",
            "Tìm kiếm:",
        ],
    ),
];

pub fn texts(list: &[&str; 10]) -> Texts {
    SOURCE
        .iter()
        .zip(list)
        .map(|((k, _), t)| (k.to_string(), t.to_string()))
        .collect()
}

pub fn source() -> Texts {
    SOURCE
        .iter()
        .map(|(k, t)| (k.to_string(), t.to_string()))
        .collect()
}

pub fn limits() -> BTreeMap<String, usize> {
    BTreeMap::from([("save".to_string(), 14)])
}

/// Mistakes that happen in real projects. Each changes one text, or returns None where it cannot occur.
pub type Fault = (&'static str, fn(&str, &str) -> Option<String>);

pub const FAULTS: [Fault; 11] = [
    ("text deleted", |_, _| Some(String::new())),
    ("placeholder translated", |_, t| {
        let new = t
            .replace("{name}", "{nombre}")
            .replace("{price}", "{prix}")
            .replace("{file}", "{datei}");
        (new != t).then_some(new)
    }),
    ("placeholder lost", |_, t| {
        let new = t
            .replace("{name}", "")
            .replace("{price}", "")
            .replace("%d", "");
        (new != t).then_some(new)
    }),
    ("bracket lost", |_, t| {
        t.contains('{').then(|| t.replacen('}', "", 1))
    }),
    ("tag not closed", |_, t| {
        t.contains("</b>").then(|| t.replace("</b>", ""))
    }),
    ("tags swapped", |_, t| {
        t.contains("</a>").then(|| {
            t.replace("</a>", "</x>")
                .replace("</b>", "</a>")
                .replace("</x>", "</b>")
        })
    }),
    ("plural form lost", |l, t| {
        let form = needed(l)
            .into_iter()
            .rfind(|f| *f != "many" || matches!(l, "pl" | "ru" | "ar"))?;
        let at = t.find(&format!("{form} {{"))?;
        let end = at + t[at..].find('}')? + 1;
        Some(format!("{}{}", &t[..at], t[end..].trim_start()))
    }),
    ("number changed", |_, t| {
        let new = t.replace("30", "14").replace("25", "10");
        (new != t).then_some(new)
    }),
    ("left in English", |_, t| {
        t.contains('.')
            .then(|| "Something went wrong. Try again.".to_string())
    }),
    ("too long for the button", |_, t| {
        (t.chars().count() < 12 && !t.contains([':', '：', '{']))
            .then(|| format!("{t} {t} {t} {t} {t} {t}"))
    }),
    ("blank added", |_, t| Some(format!("{t} "))),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn correct_translations_raise_nothing() {
        for (language, list) in &TARGETS {
            let f = check(language, &source(), &texts(list), &limits());
            assert!(f.is_empty(), "{language}: {f:?}");
        }
    }

    #[test]
    fn every_planted_fault_is_found_at_its_key() {
        for (language, list) in &TARGETS {
            for (i, (key, _)) in SOURCE.iter().enumerate() {
                for (name, fault) in FAULTS {
                    let Some(text) = fault(language, list[i]) else {
                        continue;
                    };
                    let mut t = texts(list);
                    t.insert(key.to_string(), text.clone());
                    let f = check(language, &source(), &t, &limits());
                    assert!(
                        !f.is_empty() && f.iter().all(|f| f.key == *key),
                        "{language} {key} {name}: {text} {f:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn keys_with_plural_suffixes_are_understood() {
        let t = |l: &[(&str, &str)]| {
            l.iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect::<Texts>()
        };
        let en = t(&[("files_one", "{{n}} file"), ("files_other", "{{n}} files")]);
        let none = BTreeMap::new();
        assert!(check("ja", &en, &t(&[("files_other", "{{n}}個")]), &none).is_empty());
        let pl = t(&[
            ("files_one", "{{n}} plik"),
            ("files_few", "{{n}} pliki"),
            ("files_other", "{{n}} pliku"),
        ]);
        let f = check("pl", &en, &pl, &none);
        assert_eq!((f.len(), f[0].rule), (1, "plural form missing"));
        assert!(f[0].note.contains("0, 5, 6"), "{}", f[0].note);
    }

    #[test]
    fn small_things_are_seen() {
        assert_eq!(numbers("1,000 or 25 %"), numbers("1.000 oder ٢٥ %"));
        assert_eq!(mixed_word("привет, мiр и мaма"), Some("мiр"));
        assert!(nested(&tags("<a>x<br/></a>")) && !nested(&tags("<a><b>x</a></b>")));
        assert_eq!(tags("<a>{x} < {y} > z</a>"), ["a", "/a"]);
        assert_eq!(ending("検索："), ending("Search:"));
        assert_eq!(flatten(&serde_json::json!({"a": {"b": "x"}}))["a.b"], "x");
    }
}
