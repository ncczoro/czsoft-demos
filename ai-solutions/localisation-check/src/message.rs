//! Reads interface texts: `{name}`, `%s`, `<b>…</b>` and ICU plurals such as
//! `{count, plural, one {# file} other {# files}}`.

#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    Text(String),
    /// `{name}`, `{{name}}`, `%s`, `%1$d`
    Slot(String),
    /// Name, `plural`, `selectordinal` or `select`, and the text for each case.
    Cases(String, String, Vec<(String, Vec<Part>)>),
}

/// None if brackets do not match.
pub fn read(s: &str) -> Option<Vec<Part>> {
    let chars: Vec<char> = s.chars().collect();
    let mut at = 0;
    let parts = parts(&chars, &mut at, false)?;
    (at == chars.len()).then_some(parts)
}

fn parts(c: &[char], at: &mut usize, inside: bool) -> Option<Vec<Part>> {
    let mut out = Vec::new();
    let mut text = String::new();
    while *at < c.len() {
        match c[*at] {
            '}' if inside => break,
            '}' => return None,
            '{' => {
                if !text.is_empty() {
                    out.push(Part::Text(std::mem::take(&mut text)));
                }
                out.push(slot(c, at)?);
            }
            // `'{'` is a bracket to be shown, `''` an apostrophe.
            '\'' if matches!(c.get(*at + 1), Some('{' | '}')) => {
                *at += 1;
                while *at < c.len() && c[*at] != '\'' {
                    text.push(c[*at]);
                    *at += 1;
                }
                *at += 1;
            }
            '%' if percent(&c[*at..]) > 0 => {
                if !text.is_empty() {
                    out.push(Part::Text(std::mem::take(&mut text)));
                }
                let n = percent(&c[*at..]);
                out.push(Part::Slot(c[*at..*at + n].iter().collect()));
                *at += n;
            }
            x => {
                text.push(x);
                *at += 1;
            }
        }
    }
    if !text.is_empty() {
        out.push(Part::Text(text));
    }
    Some(out)
}

/// Length of `%s`, `%d`, `%1$s`, `%.2f` at the start, or 0. "100% sure" has none.
fn percent(c: &[char]) -> usize {
    let digits = c[1..]
        .iter()
        .take_while(|x| x.is_ascii_digit() || matches!(x, '$' | '.'))
        .count();
    match c.get(1 + digits) {
        Some('s' | 'd' | 'f' | '@' | 'u')
            if !c.get(2 + digits).is_some_and(char::is_ascii_alphanumeric) =>
        {
            2 + digits
        }
        _ => 0,
    }
}

fn slot(c: &[char], at: &mut usize) -> Option<Part> {
    *at += 1;
    let double = c.get(*at) == Some(&'{');
    if double {
        *at += 1;
    }
    let mut head = String::new();
    while *at < c.len() && !matches!(c[*at], '}' | '{') {
        head.push(c[*at]);
        *at += 1;
    }
    if *at >= c.len() {
        return None;
    }
    if c[*at] == '}' {
        *at += if double { 2 } else { 1 };
        // A plural without its cases is a mistake, `{n, number}` is not.
        if head.contains("plural") || head.contains("select") {
            return None;
        }
        return (*at <= c.len()).then(|| {
            Part::Slot(
                head.split(',')
                    .next()
                    .unwrap_or_default()
                    .trim()
                    .to_string(),
            )
        });
    }
    // name, plural, one {…} other {…}
    let mut fields = head.splitn(3, ',').map(str::trim);
    let (name, kind) = (fields.next()?.to_string(), fields.next()?.to_string());
    let mut selector = fields.next()?.trim().to_string();
    let mut cases = Vec::new();
    loop {
        if c.get(*at) != Some(&'{') {
            return None;
        }
        *at += 1;
        let inner = parts(c, at, true)?;
        *at += 1;
        // `offset:1 one {…}` is rare; the offset is dropped here.
        cases.push((selector.split_whitespace().last()?.to_string(), inner));
        selector.clear();
        while *at < c.len() && !matches!(c[*at], '{' | '}') {
            selector.push(c[*at]);
            *at += 1;
        }
        if c.get(*at)? == &'}' {
            *at += 1;
            return Some(Part::Cases(name, kind, cases));
        }
    }
}

/// Names of all slots, each once, plurals included.
pub fn slots(parts: &[Part]) -> Vec<String> {
    let mut out = Vec::new();
    for p in parts {
        match p {
            Part::Text(_) => {}
            Part::Slot(s) => out.push(s.clone()),
            Part::Cases(name, _, cases) => {
                out.push(name.clone());
                // `#` and slots inside may be missing in one case ("one file"), but not in all.
                out.extend(cases.iter().flat_map(|(_, c)| slots(c)));
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// The visible words, the last case of a plural standing for all of them.
pub fn visible(parts: &[Part]) -> String {
    parts
        .iter()
        .map(|p| match p {
            Part::Text(t) => t.clone(),
            Part::Slot(_) => "…".into(),
            Part::Cases(_, _, cases) => cases.last().map(|(_, c)| visible(c)).unwrap_or_default(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_of_every_style_are_found() {
        let s = |t: &str| slots(&read(t).unwrap());
        assert_eq!(
            s("Hello {name}, {{count}} of %d, %1$s"),
            ["%1$s", "%d", "count", "name"]
        );
        assert_eq!(s("100% sure, 5 % less"), Vec::<String>::new());
        assert_eq!(
            s("{n, plural, one {# file of {user}} other {# files of {user}}}"),
            ["n", "user"]
        );
        assert_eq!(s("a '{'b'}' c"), Vec::<String>::new());
    }

    #[test]
    fn plurals_are_taken_apart() {
        let Some(Part::Cases(name, kind, cases)) =
            read("{n, plural, =0 {none} one {one} other {# files}}")
                .and_then(|p| p.into_iter().next())
        else {
            panic!("a plural")
        };
        assert_eq!((name.as_str(), kind.as_str()), ("n", "plural"));
        assert_eq!(
            cases.iter().map(|c| c.0.as_str()).collect::<Vec<_>>(),
            ["=0", "one", "other"]
        );
        for broken in ["{n", "a } b", "{n, plural, one {x}", "{n, plural, one x}"] {
            assert_eq!(read(broken), None, "{broken}");
        }
    }
}
