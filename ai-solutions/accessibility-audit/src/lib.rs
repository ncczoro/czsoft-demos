//! Finds accessibility barriers in a web page that a program can decide for certain.
//!
//! A small HTML reader and eighteen checks taken from WCAG 2.2: pictures without a text, fields
//! without a name, jumps in headings, colours too close to each other, keyboard traps. Each finding
//! says who is shut out, where, and how to repair it. What needs judgement, such as whether a text
//! fits its picture, is listed for a person instead of being passed or failed.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default)]
pub struct Element {
    pub tag: String,
    pub attributes: BTreeMap<String, String>,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    /// Text directly inside this element.
    pub text: String,
    pub line: usize,
}

impl Element {
    pub fn get(&self, name: &str) -> Option<&str> {
        self.attributes.get(name).map(String::as_str)
    }
}

const VOID: [&str; 14] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

/// The elements of a page in order. Forgiving, like a browser: closing tags without a partner are
/// skipped and open ones are closed at the end.
pub fn parse(html: &str) -> Vec<Element> {
    let bytes = html.as_bytes();
    let mut all: Vec<Element> = vec![Element {
        tag: "#page".into(),
        line: 1,
        ..Element::default()
    }];
    let mut open = vec![0usize];
    let (mut at, mut line) = (0, 1);
    while at < html.len() {
        let rest = &html[at..];
        let step = if rest.starts_with("<!--") {
            rest.find("-->").map_or(rest.len(), |e| e + 3)
        } else if rest.starts_with("</") {
            let end = rest.find('>').map_or(rest.len(), |e| e + 1);
            let name = rest[2..end].trim_end_matches('>').trim().to_lowercase();
            if let Some(level) = open
                .iter()
                .rposition(|i| all[*i].tag == name)
                .filter(|l| *l > 0)
            {
                open.truncate(level);
            }
            end
        } else if rest.starts_with('<') && bytes.get(at + 1).is_some_and(u8::is_ascii_alphabetic) {
            let end = tag_end(rest);
            let (tag, attributes) = tag(&rest[1..end]);
            let index = all.len();
            let parent = *open.last().expect("the page");
            all[parent].children.push(index);
            let closed = VOID.contains(&tag.as_str()) || rest[..end].ends_with("/>");
            let raw = matches!(tag.as_str(), "script" | "style");
            let name = tag.clone();
            all.push(Element {
                tag,
                attributes,
                parent: Some(parent),
                line,
                ..Element::default()
            });
            if raw {
                // The content is code, not markup.
                let close = format!("</{name}");
                let body = rest[end..]
                    .to_lowercase()
                    .find(&close)
                    .unwrap_or(rest.len() - end);
                all[index].text = rest[end..end + body].to_string();
                end + body
            } else {
                if !closed {
                    open.push(index);
                }
                end
            }
        } else if rest.starts_with('<') {
            rest.find('>').map_or(rest.len(), |e| e + 1)
        } else {
            let end = rest.find('<').unwrap_or(rest.len());
            all[*open.last().expect("the page")]
                .text
                .push_str(&decode(&rest[..end]));
            end
        };
        line += rest[..step].matches('\n').count();
        at += step;
    }
    all
}

/// The end of a tag; a ">" inside quotes does not count.
fn tag_end(s: &str) -> usize {
    let mut quote = None;
    for (i, c) in s.char_indices() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), _) if q == c => quote = None,
            (None, '>') => return i + 1,
            _ => {}
        }
    }
    s.len()
}

fn tag(s: &str) -> (String, BTreeMap<String, String>) {
    let s = s.trim_end_matches('>').trim_end_matches('/');
    let end = s.find(char::is_whitespace).unwrap_or(s.len());
    let name = s[..end].to_lowercase();
    let mut attributes = BTreeMap::new();
    let mut rest = s[end..].trim_start();
    while !rest.is_empty() {
        let stop = rest
            .find(|c: char| c == '=' || c.is_whitespace())
            .unwrap_or(rest.len());
        let key = rest[..stop].to_lowercase();
        rest = rest[stop..].trim_start();
        let mut value = String::new();
        if let Some(after) = rest.strip_prefix('=') {
            let after = after.trim_start();
            let (v, r) = match after.chars().next() {
                Some(q @ ('"' | '\'')) => {
                    let body = &after[1..];
                    let e = body.find(q).unwrap_or(body.len());
                    (&body[..e], body.get(e + 1..).unwrap_or(""))
                }
                _ => {
                    let e = after.find(char::is_whitespace).unwrap_or(after.len());
                    (&after[..e], &after[e..])
                }
            };
            value = decode(v);
            rest = r.trim_start();
        }
        if key.is_empty() {
            break;
        }
        attributes.entry(key).or_insert(value);
    }
    (name, attributes)
}

fn decode(s: &str) -> String {
    s.replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

/// Relative luminance and contrast as WCAG defines them.
pub fn contrast(a: [u8; 3], b: [u8; 3]) -> f64 {
    let light = |c: [u8; 3]| {
        let part = |v: u8| {
            let x = f64::from(v) / 255.0;
            if x <= 0.04045 {
                x / 12.92
            } else {
                ((x + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * part(c[0]) + 0.7152 * part(c[1]) + 0.0722 * part(c[2])
    };
    let (x, y) = (light(a), light(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// "#abc", "#aabbcc", "rgb(1, 2, 3)", "rgba(1, 2, 3, .5)" and a few names, with how opaque it is.
pub fn colour(s: &str) -> Option<([u8; 3], f64)> {
    let s = s
        .trim()
        .trim_end_matches("!important")
        .trim()
        .to_lowercase();
    if let Some(hex) = s.strip_prefix('#') {
        let long: String = if hex.len() <= 4 {
            hex.chars().flat_map(|c| [c, c]).collect()
        } else {
            hex.into()
        };
        let part = |i: usize| u8::from_str_radix(long.get(i..i + 2)?, 16).ok();
        let alpha = if long.len() == 8 {
            f64::from(part(6)?) / 255.0
        } else {
            1.0
        };
        return matches!(long.len(), 6 | 8)
            .then(|| Some(([part(0)?, part(2)?, part(4)?], alpha)))
            .flatten();
    }
    if let Some(body) = s
        .strip_prefix("rgba(")
        .or(s.strip_prefix("rgb("))
        .and_then(|b| b.strip_suffix(')'))
    {
        let parts: Vec<f64> = body
            .split([',', ' ', '/'])
            .filter(|p| !p.is_empty())
            .map(str::parse)
            .collect::<Result<_, _>>()
            .ok()?;
        let [r, g, b, ..] = parts[..] else {
            return None;
        };
        return (parts.len() <= 4).then(|| {
            (
                [r as u8, g as u8, b as u8],
                parts.get(3).copied().unwrap_or(1.0),
            )
        });
    }
    let known = match s.as_str() {
        "white" => [255; 3],
        "black" => [0; 3],
        "red" => [255, 0, 0],
        "gray" | "grey" => [128; 3],
        "silver" => [192; 3],
        "yellow" => [255, 255, 0],
        "blue" => [0, 0, 255],
        "green" => [0, 128, 0],
        "orange" => [255, 165, 0],
        _ => return None,
    };
    Some((known, 1.0))
}

/// The colour seen when `top` lies over `ground`.
fn blend(top: [u8; 3], alpha: f64, ground: [u8; 3]) -> [u8; 3] {
    std::array::from_fn(|i| {
        (f64::from(top[i]) * alpha + f64::from(ground[i]) * (1.0 - alpha)).round() as u8
    })
}

/// "18pt", "24px" and "1.5rem" in pixels.
fn pixels(s: &str) -> Option<f64> {
    let s = s.trim();
    let unit = s.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
    let n: f64 = s[..s.len() - unit.len()].parse().ok()?;
    match unit {
        "px" => Some(n),
        "pt" => Some(n * 4.0 / 3.0),
        "rem" => Some(n * 16.0),
        _ => None,
    }
}

/// The declarations of an inline style and of simple class, id and tag rules in the page's own sheets.
struct Styles(Vec<(String, BTreeMap<String, String>)>);

impl Styles {
    fn read(all: &[Element]) -> Self {
        let css: String = all
            .iter()
            .filter(|e| e.tag == "style")
            .map(|e| e.text.as_str())
            .collect();
        let mut out = Vec::new();
        for block in css.split('}') {
            let Some((selectors, body)) = block.split_once('{') else {
                continue;
            };
            for s in selectors.split(',') {
                let s = s.trim();
                // Only what is certain without a browser: one simple selector.
                if !s.is_empty()
                    && s.trim_start_matches(['.', '#'])
                        .chars()
                        .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
                {
                    out.push((s.to_lowercase(), declarations(body)));
                }
            }
        }
        Self(out)
    }

    fn of(&self, e: &Element, property: &str) -> Option<String> {
        if let Some(v) = e
            .get("style")
            .and_then(|s| declarations(s).remove(property))
        {
            return Some(v);
        }
        let classes: Vec<String> = e
            .get("class")
            .unwrap_or("")
            .split_whitespace()
            .map(|c| format!(".{}", c.to_lowercase()))
            .collect();
        let id = e.get("id").map(|i| format!("#{}", i.to_lowercase()));
        // Later and more exact rules win: tag, then class, then id.
        let level = |s: &str| {
            if Some(s) == id.as_deref() {
                3
            } else if classes.iter().any(|c| c == s) {
                2
            } else {
                i32::from(s == e.tag)
            }
        };
        self.0
            .iter()
            .filter(|(s, d)| level(s) > 0 && d.contains_key(property))
            .max_by_key(|(s, _)| level(s))
            .map(|(_, d)| d[property].clone())
    }
}

fn declarations(s: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (k, v) in s.split(';').filter_map(|d| d.split_once(':')) {
        let (k, v) = (k.trim().to_lowercase(), v.trim().to_string());
        if k == "background" && colour(&v).is_some() {
            out.insert("background-color".into(), v);
        } else {
            out.insert(k, v);
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub rule: &'static str,
    /// The success criterion of WCAG 2.2.
    pub criterion: &'static str,
    pub line: usize,
    pub message: String,
    pub fix: &'static str,
}

pub struct Report {
    pub findings: Vec<Finding>,
    /// What a person has to look at, because a program cannot know.
    pub to_judge: Vec<String>,
}

struct Page<'a> {
    all: &'a [Element],
}

impl Page<'_> {
    fn ancestors(&self, i: usize) -> impl Iterator<Item = &Element> {
        std::iter::successors(self.all[i].parent, |p| self.all[*p].parent).map(|p| &self.all[p])
    }

    /// Not shown to anyone, or hidden from screen readers.
    fn hidden(&self, i: usize) -> bool {
        let gone = |e: &Element| {
            let style = declarations(e.get("style").unwrap_or(""));
            e.tag == "template"
                || e.attributes.contains_key("hidden")
                || e.get("aria-hidden") == Some("true")
                || style.get("display").is_some_and(|d| d == "none")
                || style.get("visibility").is_some_and(|v| v == "hidden")
        };
        gone(&self.all[i]) || self.ancestors(i).any(gone)
    }

    /// Switched off, by itself or by the group around it.
    fn disabled(&self, i: usize) -> bool {
        let off = |e: &Element| {
            let control = matches!(
                e.tag.as_str(),
                "button" | "input" | "select" | "textarea" | "fieldset"
            );
            (control && e.attributes.contains_key("disabled"))
                || e.get("aria-disabled") == Some("true")
        };
        off(&self.all[i]) || self.ancestors(i).any(off)
    }

    /// Text that names a control which is switched off may be pale.
    fn labels_disabled(&self, i: usize) -> bool {
        std::iter::once(&self.all[i])
            .chain(self.ancestors(i))
            .any(|label| {
                self.all.iter().enumerate().any(|(j, control)| {
                    let is_label = label.tag == "label";
                    let inside = is_label && self.ancestors(j).any(|a| std::ptr::eq(a, label));
                    let target = is_label
                        && label.get("for").is_some()
                        && label.get("for") == control.get("id");
                    let points = label.get("id").is_some_and(|id| {
                        control
                            .get("aria-labelledby")
                            .is_some_and(|ids| ids.split_whitespace().any(|x| x == id))
                    });
                    (inside || points || target) && self.disabled(j)
                })
            })
    }

    /// What an element is to a screen reader: its role, or what its tag stands for. "none" takes the
    /// meaning away, unless the keyboard can still reach the element.
    fn kind(&self, i: usize) -> &str {
        let e = &self.all[i];
        let role = e
            .get("role")
            .into_iter()
            .flat_map(str::split_whitespace)
            .find(|r| ROLES.contains(r));
        let native = matches!(e.tag.as_str(), "button" | "input" | "select" | "textarea");
        let link = matches!(e.tag.as_str(), "a" | "area") && e.get("href").is_some();
        // Naming an element and taking its meaning away at once cancel each other out.
        let labelled = ["aria-label", "aria-labelledby", "aria-describedby"]
            .iter()
            .any(|a| e.attributes.contains_key(*a));
        let reachable =
            e.get("tabindex").is_some() || link || labelled || (native && !self.disabled(i));
        match role {
            Some("none" | "presentation") if !reachable => return "none",
            Some("none" | "presentation") | None => {}
            Some("doc-backlink" | "doc-biblioref" | "doc-glossref" | "doc-noteref") => {
                return "link";
            }
            Some(role) => return role,
        }
        match e.tag.as_str() {
            "img" => "img",
            "button" | "summary" => "button",
            "a" | "area" if e.get("href").is_some() => "link",
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => "heading",
            "textarea" => "textbox",
            "select" => "listbox",
            "input" => match e.get("type").unwrap_or("text") {
                "hidden" => "none",
                // The browser writes "Submit" and "Reset" on these.
                "submit" | "reset" => "",
                "button" | "image" => "button",
                "checkbox" => "checkbox",
                "radio" => "radio",
                _ => "textbox",
            },
            _ => "",
        }
    }

    /// The name given on purpose: labelledby, label, alt, the text on a button, a drawing's title.
    fn given(&self, i: usize) -> String {
        let e = &self.all[i];
        if let Some(ids) = e.get("aria-labelledby") {
            let place = |id: &str| self.all.iter().position(|x| x.get("id") == Some(id));
            let said: Vec<String> = ids
                .split_whitespace()
                .filter_map(place)
                .map(|j| self.text(j))
                .collect();
            let said = said.join(" ");
            if !said.trim().is_empty() {
                return said.trim().into();
            }
        }
        // The value of a button is its text; that of a field is what someone typed.
        let button =
            e.tag == "input" && matches!(e.get("type"), Some("button" | "submit" | "reset"));
        let value = button.then_some("value");
        for a in ["aria-label", "alt"].into_iter().chain(value) {
            if let Some(v) = e.get(a).filter(|v| !v.trim().is_empty()) {
                return v.trim().into();
            }
        }
        let title = e
            .children
            .iter()
            .find(|c| e.tag != "head" && self.all[**c].tag == "title");
        title.map(|c| self.text(*c)).unwrap_or_default()
    }

    /// What a screen reader says for this element.
    fn name(&self, i: usize) -> String {
        let name = Some(self.given(i))
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| self.text(i));
        if name.is_empty() {
            self.tooltip(i)
        } else {
            name
        }
    }

    fn tooltip(&self, i: usize) -> String {
        self.all[i].get("title").unwrap_or("").trim().into()
    }

    /// Whether a <label> belongs to this field.
    fn label(&self, i: usize) -> bool {
        let e = &self.all[i];
        let points = |(j, l): (usize, &Element)| {
            l.tag == "label"
                && l.get("for").is_some()
                && l.get("for") == e.get("id")
                && !self.text(j).is_empty()
        };
        let native = matches!(e.tag.as_str(), "input" | "select" | "textarea");
        native
            && (self.all.iter().enumerate().any(points)
                || self.ancestors(i).any(|a| a.tag == "label"))
    }

    fn text(&self, i: usize) -> String {
        let e = &self.all[i];
        let mut out = e.text.clone();
        for c in &e.children {
            let child = &self.all[*c];
            if self.hidden(*c)
                || matches!(child.tag.as_str(), "style" | "script")
                || (child.tag == "img" && self.kind(*c) == "none")
            {
                continue;
            }
            out += " ";
            let given = self.given(*c);
            out += &match (given.is_empty(), child.tag == "img") {
                (false, _) => given,
                (true, true) => self.tooltip(*c),
                (true, false) => self.text(*c),
            };
        }
        out.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

/// Whether the page may be enlarged to twice its size, read the way browsers read it.
fn zooms(viewport: &str) -> bool {
    let mut ok = true;
    for (k, v) in viewport.split([',', ';']).filter_map(|p| p.split_once('=')) {
        let number = match v.trim().to_lowercase().as_str() {
            "yes" => 1.0,
            "device-width" | "device-height" => 10.0,
            // Anything that is not a number counts as zero.
            v => v.parse::<f64>().unwrap_or(0.0),
        };
        match k.trim().to_lowercase().as_str() {
            "user-scalable" => ok &= number.abs() >= 1.0,
            "maximum-scale" => ok &= !(0.0..2.0).contains(&number),
            _ => {}
        }
    }
    ok
}

const VAGUE: [&str; 8] = [
    "here",
    "click here",
    "more",
    "read more",
    "link",
    "this",
    "learn more",
    "details",
];
/// The roles of WAI-ARIA 1.2, its graphics module and digital publishing.
const ROLES: [&str; 130] = [
    "alert",
    "alertdialog",
    "application",
    "article",
    "banner",
    "blockquote",
    "button",
    "caption",
    "cell",
    "checkbox",
    "code",
    "columnheader",
    "combobox",
    "comment",
    "complementary",
    "contentinfo",
    "definition",
    "deletion",
    "dialog",
    "directory",
    "document",
    "emphasis",
    "feed",
    "figure",
    "form",
    "generic",
    "grid",
    "gridcell",
    "group",
    "heading",
    "image",
    "img",
    "insertion",
    "link",
    "list",
    "listbox",
    "listitem",
    "log",
    "main",
    "mark",
    "marquee",
    "math",
    "menu",
    "menubar",
    "menuitem",
    "menuitemcheckbox",
    "menuitemradio",
    "meter",
    "navigation",
    "none",
    "note",
    "option",
    "paragraph",
    "presentation",
    "progressbar",
    "radio",
    "radiogroup",
    "region",
    "row",
    "rowgroup",
    "rowheader",
    "scrollbar",
    "search",
    "searchbox",
    "separator",
    "slider",
    "spinbutton",
    "status",
    "strong",
    "subscript",
    "suggestion",
    "superscript",
    "switch",
    "tab",
    "table",
    "tablist",
    "tabpanel",
    "term",
    "textbox",
    "time",
    "timer",
    "toolbar",
    "tooltip",
    "tree",
    "treegrid",
    "treeitem",
    "graphics-document",
    "graphics-object",
    "graphics-symbol",
    "doc-abstract",
    "doc-acknowledgments",
    "doc-afterword",
    "doc-appendix",
    "doc-backlink",
    "doc-biblioentry",
    "doc-bibliography",
    "doc-biblioref",
    "doc-chapter",
    "doc-colophon",
    "doc-conclusion",
    "doc-cover",
    "doc-credit",
    "doc-credits",
    "doc-dedication",
    "doc-endnote",
    "doc-endnotes",
    "doc-epigraph",
    "doc-epilogue",
    "doc-errata",
    "doc-example",
    "doc-footnote",
    "doc-foreword",
    "doc-glossary",
    "doc-glossref",
    "doc-index",
    "doc-introduction",
    "doc-noteref",
    "doc-notice",
    "doc-pagebreak",
    "doc-pagefooter",
    "doc-pageheader",
    "doc-pagelist",
    "doc-part",
    "doc-preface",
    "doc-prologue",
    "doc-pullquote",
    "doc-qna",
    "doc-subtitle",
    "doc-tip",
    "doc-toc",
];
/// Fields that need a name.
const FIELDS: [&str; 10] = [
    "checkbox",
    "combobox",
    "listbox",
    "menuitemcheckbox",
    "radio",
    "searchbox",
    "slider",
    "spinbutton",
    "switch",
    "textbox",
];

pub fn audit(html: &str) -> Report {
    let all = parse(html);
    let page = Page { all: &all };
    let mut r = Report {
        findings: Vec::new(),
        to_judge: Vec::new(),
    };
    whole_page(&page, &mut r);
    let styles = Styles::read(&all);
    let mut ids: BTreeSet<&str> = BTreeSet::new();
    let mut level = 0;
    for (i, e) in all.iter().enumerate() {
        if let Some(id) = e.get("id")
            && !ids.insert(id)
        {
            r.add(
                "double-id",
                "4.1.2",
                e.line,
                format!("the id \"{id}\" is used twice, so labels may point at the wrong element"),
                "give each element its own id",
            );
        }
        if e.tag == "meta"
            && e.get("name") == Some("viewport")
            && !zooms(e.get("content").unwrap_or(""))
        {
            r.add(
                "no-zoom",
                "1.4.4",
                e.line,
                "zooming is switched off or limited for people who need larger text".into(),
                "remove user-scalable and maximum-scale",
            );
        }
        if !page.hidden(i) {
            names(&page, i, &mut level, &mut r);
            keyboard(e, &mut r);
            readable(&page, &styles, i, &mut r);
        }
    }
    r
}

impl Report {
    fn add(
        &mut self,
        rule: &'static str,
        criterion: &'static str,
        line: usize,
        message: String,
        fix: &'static str,
    ) {
        self.findings.push(Finding {
            rule,
            criterion,
            line,
            message,
            fix,
        });
    }
}

/// Language, title and main region.
fn whole_page(page: &Page, r: &mut Report) {
    let all = page.all;
    let Some(html) = all.iter().find(|e| e.tag == "html") else {
        return;
    };
    if html.get("lang").is_none_or(|l| l.trim().is_empty()) {
        r.add("page-language", "3.1.1", html.line, "the page does not say its language, so a screen reader may read it with the wrong voice".into(), "add lang=\"en\" (or the right code) to <html>");
    }
    // Browsers take the first title; one inside a drawing or a template is another thing.
    let of_page = |i: &usize| {
        all[*i].tag == "title"
            && !page
                .ancestors(*i)
                .any(|a| matches!(a.tag.as_str(), "svg" | "template"))
    };
    if (0..all.len())
        .find(of_page)
        .is_none_or(|i| page.text(i).is_empty())
    {
        r.add(
            "page-title",
            "2.4.2",
            html.line,
            "the page has no title".into(),
            "add a <title> that names the page",
        );
    }
    if !all
        .iter()
        .any(|e| e.tag == "main" || e.get("role") == Some("main"))
    {
        r.add(
            "main-region",
            "1.3.1",
            html.line,
            "there is no main region to jump to".into(),
            "wrap the content in <main>",
        );
    }
}

/// Pictures, fields, buttons, links, headings and embedded pages need a name that can be read aloud.
fn names(page: &Page, i: usize, level: &mut usize, r: &mut Report) {
    let (e, kind, name) = (&page.all[i], page.kind(i), page.name(i));
    let line = e.line;
    match kind {
        "img" | "image" | "graphics-symbol" | "graphics-document" => {
            let given = Some(page.given(i))
                .filter(|g| !g.is_empty())
                .unwrap_or_else(|| page.tooltip(i));
            // An empty alt says "only decoration"; a blank one says nothing.
            let decoration = e.tag == "img" && e.get("alt") == Some("");
            if given.is_empty() && !decoration {
                let which = e.get("src").map(|s| format!(" {s}")).unwrap_or_default();
                r.add(
                    "image-text",
                    "1.1.1",
                    line,
                    format!("the picture{which} has no text for people who cannot see it"),
                    "add alt=\"what it shows\", or alt=\"\" if it only decorates",
                );
            } else if [".jpg", ".png", ".webp", ".svg"]
                .iter()
                .any(|x| given.to_lowercase().ends_with(x))
            {
                r.add(
                    "image-text",
                    "1.1.1",
                    line,
                    format!("the text for the picture is a file name: \"{given}\""),
                    "describe what the picture shows",
                );
            } else if !given.is_empty() {
                r.to_judge.push(format!(
                    "line {line}: does \"{given}\" say what the picture shows?"
                ));
            }
        }
        // Text inside names a box to tick, but in a text field it is the content.
        "checkbox" | "menuitemcheckbox" | "radio" | "switch"
            if e.tag != "input" && !name.is_empty() => {}
        k if FIELDS.contains(&k)
            && page.given(i).is_empty()
            && page.tooltip(i).is_empty()
            && !page.label(i) =>
        {
            let fix = "add <label for=\"…\"> with the field's id";
            if e.get("placeholder").is_some_and(|p| !p.trim().is_empty()) {
                r.add(
                    "placeholder-only",
                    "3.3.2",
                    line,
                    "a field has only a placeholder, which vanishes when typing starts".into(),
                    fix,
                );
            } else {
                r.add(
                    "field-name",
                    "4.1.2",
                    line,
                    "a field has no label".into(),
                    fix,
                );
            }
        }
        "button" if name.is_empty() => r.add(
            "button-name",
            "4.1.2",
            line,
            "a button has no name; a screen reader says only \"button\"".into(),
            "put text inside, or an aria-label",
        ),
        "link" if name.is_empty() => r.add(
            "link-name",
            "2.4.4",
            line,
            "a link has no text".into(),
            "put text inside, or an alt text on its picture",
        ),
        "link" if VAGUE.contains(&name.to_lowercase().trim_end_matches(['.', '…', '!'])) => {
            r.add(
                "vague-link",
                "2.4.4",
                line,
                format!("the link \"{name}\" says nothing when read on its own"),
                "name where the link goes",
            );
        }
        "heading" => {
            let tag = e
                .tag
                .strip_prefix('h')
                .and_then(|n| n.parse::<usize>().ok());
            let now = tag
                .or_else(|| e.get("aria-level")?.parse().ok())
                .unwrap_or(2);
            if *level > 0 && now > *level + 1 {
                r.add(
                    "heading-order",
                    "1.3.1",
                    line,
                    format!("the headings jump from level {level} to {now}"),
                    "use the next level; change the size with CSS",
                );
            }
            if name.is_empty() {
                r.add(
                    "empty-heading",
                    "1.3.1",
                    line,
                    "an empty heading".into(),
                    "remove it or give it text",
                );
            }
            *level = now;
        }
        _ => {}
    }
    let named = !page.given(i).is_empty() || !page.tooltip(i).is_empty();
    if e.tag == "iframe" && kind != "none" && e.get("tabindex") != Some("-1") && !named {
        r.add(
            "frame-title",
            "4.1.2",
            line,
            "an embedded page has no title".into(),
            "add title=\"what it is\"",
        );
    }
    if e.tag == "video" && !e.children.iter().any(|c| page.all[*c].tag == "track") {
        r.to_judge
            .push(format!("line {line}: does the video have captions?"));
    }
    if let Some(role) = e.get("role").filter(|x| {
        !x.trim().is_empty()
            && !x
                .split_whitespace()
                .any(|w| ROLES.contains(&w.to_lowercase().as_str()))
    }) {
        r.add(
            "unknown-role",
            "4.1.2",
            line,
            format!("\"{role}\" is not a role that screen readers know"),
            "remove it or use a known role",
        );
    }
}

fn keyboard(e: &Element, r: &mut Report) {
    let native = matches!(
        e.tag.as_str(),
        "a" | "button" | "input" | "select" | "textarea" | "label" | "summary"
    );
    if e.attributes.contains_key("onclick")
        && !native
        && !(e.get("tabindex").is_some() && e.get("role").is_some())
    {
        r.add(
            "keyboard",
            "2.1.1",
            e.line,
            format!(
                "a <{}> reacts to clicks but cannot be reached with the keyboard",
                e.tag
            ),
            "use a <button>",
        );
    }
    if e.get("tabindex")
        .and_then(|t| t.parse::<i32>().ok())
        .is_some_and(|t| t > 0)
    {
        r.add(
            "tab-order",
            "2.4.3",
            e.line,
            "a tabindex above 0 breaks the order of the Tab key".into(),
            "use tabindex=\"0\" and put the element where it belongs",
        );
    }
}

/// Contrast, where the page itself fixes both colours. Pictures and shadows behind text go to a person.
fn readable(page: &Page, styles: &Styles, i: usize, r: &mut Report) {
    let e = &page.all[i];
    let words = e.text.trim();
    // A lone "X" with another name is a drawn sign, and a row of dashes is no text.
    let sign = words.chars().count() == 1 && e.get("aria-label").is_some();
    let speaks = words.chars().any(char::is_alphanumeric)
        && !sign
        && !matches!(e.tag.as_str(), "style" | "script" | "title");
    if !speaks || page.disabled(i) || page.labels_disabled(i) {
        return;
    }
    let chain: Vec<&Element> = std::iter::once(e).chain(page.ancestors(i)).collect();
    let first = |p: &str| chain.iter().find_map(|x| styles.of(x, p));
    let paints = |x: &&Element, list: &[&str]| list.iter().any(|p| styles.of(x, p).is_some());
    let Some((text, alpha)) = first("color").and_then(|v| colour(&v)) else {
        return;
    };
    let Some(ground) = chain
        .iter()
        .position(|x| paints(x, &["background-color", "background", "background-image"]))
    else {
        return;
    };
    let short: String = words.chars().take(30).collect();
    let picture = paints(&chain[ground], &["background", "background-image"]);
    if picture || first("text-shadow").is_some_and(|s| s != "none") {
        r.to_judge.push(format!(
            "line {}: can \"{short}\" be read on its background?",
            e.line
        ));
        return;
    }
    let Some((below, 1.0)) = styles
        .of(chain[ground], "background-color")
        .and_then(|v| colour(&v))
    else {
        return;
    };
    let faded: f64 = chain[..ground]
        .iter()
        .filter_map(|x| styles.of(x, "opacity")?.parse::<f64>().ok())
        .product();
    let heading = page.kind(i) == "heading";
    let size = first("font-size")
        .and_then(|v| pixels(&v))
        .unwrap_or(if e.tag == "h1" { 32.0 } else { 16.0 });
    let bold = first("font-weight").map_or(heading || e.tag == "strong", |w| {
        w == "bold" || w.parse::<u32>().is_ok_and(|n| n >= 700)
    });
    let need = if size >= 23.9 || (bold && size >= 18.6) {
        3.0
    } else {
        4.5
    };
    let ratio = contrast(blend(text, alpha * faded, below), below);
    if ratio < need {
        r.add(
            "contrast",
            "1.4.3",
            e.line,
            format!("the contrast of \"{short}\" is {ratio:.1}, at least {need} is needed"),
            "darken the text or lighten the background",
        );
    }
}

pub fn rules(r: &Report) -> BTreeSet<&'static str> {
    r.findings.iter().map(|f| f.rule).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(html: &str) -> Vec<&'static str> {
        audit(html).findings.iter().map(|f| f.rule).collect()
    }

    #[test]
    fn each_barrier_is_found_and_its_repair_is_accepted() {
        let pairs = [
            (
                "image-text",
                "<img src=\"a.png\">",
                "<img src=\"a.png\" alt=\"A red bicycle\">",
            ),
            (
                "image-text",
                "<img src=\"a.png\" alt=\"a.png\">",
                "<img src=\"a.png\" alt=\"\">",
            ),
            (
                "placeholder-only",
                "<input id=\"m\" placeholder=\"Mail\">",
                "<label for=\"m\">Mail</label><input id=\"m\">",
            ),
            (
                "field-name",
                "<select></select>",
                "<label>Country <select></select></label>",
            ),
            (
                "button-name",
                "<button><svg></svg></button>",
                "<button aria-label=\"Close\"><svg></svg></button>",
            ),
            (
                "vague-link",
                "<a href=\"/p\">Read more</a>",
                "<a href=\"/p\">Read more about prices</a>",
            ),
            (
                "link-name",
                "<a href=\"/\"><img src=\"l.svg\" alt=\"\"></a>",
                "<a href=\"/\"><img src=\"l.svg\" alt=\"Home\"></a>",
            ),
            (
                "heading-order",
                "<h1>A</h1><h3>B</h3>",
                "<h1>A</h1><h2>B</h2><h3>C</h3><h2>D</h2>",
            ),
            (
                "keyboard",
                "<div onclick=\"go()\">Go</div>",
                "<button onclick=\"go()\">Go</button>",
            ),
            (
                "tab-order",
                "<a href=\"/\" tabindex=\"3\">Home</a>",
                "<a href=\"/\" tabindex=\"0\">Home</a>",
            ),
            (
                "double-id",
                "<p id=\"a\"></p><p id=\"a\"></p>",
                "<p id=\"a\"></p><p id=\"b\"></p>",
            ),
            (
                "frame-title",
                "<iframe src=\"/map\"></iframe>",
                "<iframe src=\"/map\" title=\"Map\"></iframe>",
            ),
            (
                "unknown-role",
                "<div role=\"buton\">x</div>",
                "<div role=\"button\">x</div>",
            ),
            (
                "no-zoom",
                "<meta name=\"viewport\" content=\"width=device-width, user-scalable=no\">",
                "<meta name=\"viewport\" content=\"width=device-width\">",
            ),
            (
                "contrast",
                "<p style=\"color:#999;background:#fff\">Hello</p>",
                "<p style=\"color:#595959;background:#fff\">Hello</p>",
            ),
            (
                "page-language",
                "<html><title>A</title><main></main></html>",
                "<html lang=\"en\"><title>A</title><main></main></html>",
            ),
            (
                "page-title",
                "<html lang=\"en\"><main></main></html>",
                "<html lang=\"en\"><title>A</title><main></main></html>",
            ),
            (
                "main-region",
                "<html lang=\"en\"><title>A</title></html>",
                "<html lang=\"en\"><title>A</title><main></main></html>",
            ),
        ];
        for (rule, bad, good) in pairs {
            assert_eq!(found(bad), [rule], "{bad}");
            assert!(found(good).is_empty(), "{good}: {:?}", found(good));
        }
    }

    #[test]
    fn contrast_matches_known_values() {
        assert!((contrast([0; 3], [255; 3]) - 21.0).abs() < 1e-9);
        assert!((contrast([0x76; 3], [255; 3]) - 4.54).abs() < 0.01);
        assert_eq!(colour("#0f8"), Some(([0, 255, 136], 1.0)));
        assert_eq!(colour("rgba(0,0,0,.5)"), Some(([0, 0, 0], 0.5)));
        assert_eq!(blend([0; 3], 0.5, [255; 3]), [128; 3]);
        assert_eq!(
            (pixels("18pt"), pixels("1.5rem"), pixels("large")),
            (Some(24.0), Some(24.0), None)
        );
        assert_eq!(colour("var(--x)"), None);
    }

    #[test]
    fn colours_are_inherited_and_classes_count() {
        let css = "<style>.card{background:#222} .low{color:#444}</style>";
        assert_eq!(
            found(&format!(
                "{css}<div class=\"card\"><p class=\"low\">Text</p></div>"
            )),
            ["contrast"]
        );
        assert!(
            found("<p style=\"color:#999\">Text</p>").is_empty(),
            "the background is not known"
        );
    }

    #[test]
    fn hidden_and_broken_markup() {
        assert!(found("<div hidden><img src=\"a.png\"></div>").is_empty());
        assert!(
            found("<!-- <img src=a.png> --><script>let a = '<img src=x>';</script>").is_empty()
        );
        assert_eq!(
            found("</p><img src='a.png' data-x=\"1 > 2\">"),
            ["image-text"]
        );
        assert_eq!(parse("<p>a<br>b</p><p>c").len(), 5 - 1);
        for broken in [
            "<",
            "<a",
            "<a href=",
            "<a href=\"",
            "<!--",
            "</",
            "<é>",
            "<a =>",
        ] {
            parse(broken);
        }
    }

    #[test]
    fn findings_carry_the_line() {
        assert_eq!(
            audit("<p>\n\n<img src=\"a.png\">\n</p>").findings[0].line,
            3
        );
    }
}
