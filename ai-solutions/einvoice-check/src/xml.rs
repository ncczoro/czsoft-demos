//! A small XML reader for UBL documents: elements, attributes, text, CDATA and entities.
//!
//! Namespace prefixes are dropped (`cbc:ID` becomes `ID`). A document type declaration is refused:
//! invoices never need one, and it is how "billion laughs" and external-file attacks get in.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Node {
    pub name: String,
    pub attributes: Vec<(String, String)>,
    pub text: String,
    pub children: Vec<Node>,
}

impl Node {
    /// The first child with this name.
    pub fn child(&self, name: &str) -> Option<&Node> {
        self.children.iter().find(|c| c.name == name)
    }

    pub fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Node> {
        self.children.iter().filter(move |c| c.name == name)
    }

    /// Follows `A/B/C` and returns that element's text, if it is there and not empty.
    pub fn at(&self, path: &str) -> Option<String> {
        let mut node = self;
        for part in path.split('/') {
            node = node.child(part)?;
        }
        let text = node.text.trim();
        (!text.is_empty()).then(|| text.to_string())
    }
}

pub fn parse(source: &str) -> Result<Node, String> {
    let mut rest = source.trim_start_matches('\u{feff}');
    let mut stack: Vec<Node> = vec![Node::default()];
    while !rest.is_empty() {
        let Some(open) = rest.find('<') else {
            push_text(&mut stack, rest)?;
            break;
        };
        push_text(&mut stack, &rest[..open])?;
        rest = &rest[open..];
        if let Some(after) = rest.strip_prefix("<!--") {
            rest = cut(after, "-->", "comment")?.1;
        } else if let Some(after) = rest.strip_prefix("<![CDATA[") {
            let (data, tail) = cut(after, "]]>", "CDATA section")?;
            stack.last_mut().expect("root").text.push_str(data);
            rest = tail;
        } else if let Some(after) = rest.strip_prefix("<?") {
            rest = cut(after, "?>", "processing instruction")?.1;
        } else if rest.starts_with("<!") {
            return Err("a document type declaration is not allowed in an invoice".into());
        } else if let Some(after) = rest.strip_prefix("</") {
            let (name, tail) = cut(after, ">", "end tag")?;
            let done = stack.pop().expect("root");
            if stack.is_empty() || done.name != local(name.trim()) {
                return Err(format!("unexpected end tag </{}>", name.trim()));
            }
            stack.last_mut().expect("root").children.push(done);
            rest = tail;
        } else {
            let (tag, tail) = cut(&rest[1..], ">", "tag")?;
            let (tag, closed) = match tag.strip_suffix('/') {
                Some(t) => (t, true),
                None => (tag, false),
            };
            let (name, attributes) = tag.split_once(char::is_whitespace).unwrap_or((tag, ""));
            let node = Node {
                name: local(name).to_string(),
                attributes: attributes_of(attributes)?,
                ..Node::default()
            };
            if closed {
                stack.last_mut().expect("root").children.push(node);
            } else {
                stack.push(node);
            }
            rest = tail;
        }
    }
    if stack.len() != 1 {
        return Err(format!("<{}> is never closed", stack[stack.len() - 1].name));
    }
    let mut document = stack.remove(0);
    if document.children.len() != 1 {
        return Err("expected exactly one root element".into());
    }
    Ok(document.children.remove(0))
}

fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

fn cut<'a>(s: &'a str, end: &str, what: &str) -> Result<(&'a str, &'a str), String> {
    let at = s
        .find(end)
        .ok_or_else(|| format!("{what} is never closed"))?;
    Ok((&s[..at], &s[at + end.len()..]))
}

fn push_text(stack: &mut [Node], text: &str) -> Result<(), String> {
    let decoded = decode(text)?;
    if stack.len() > 1 {
        stack[stack.len() - 1].text.push_str(&decoded);
    } else if !decoded.trim().is_empty() {
        return Err("text outside the root element".into());
    }
    Ok(())
}

fn attributes_of(mut s: &str) -> Result<Vec<(String, String)>, String> {
    let mut out = Vec::new();
    loop {
        s = s.trim_start();
        if s.is_empty() {
            return Ok(out);
        }
        let (name, after) = cut(s, "=", "attribute")?;
        let after = after.trim_start();
        let quote = after.chars().next().filter(|c| matches!(c, '"' | '\''));
        let quote = quote.ok_or("an attribute value needs quotes")?;
        let (value, tail) = cut(&after[1..], &quote.to_string(), "attribute value")?;
        out.push((local(name.trim()).to_string(), decode(value)?));
        s = tail;
    }
}

fn decode(s: &str) -> Result<String, String> {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let (entity, tail) = cut(&rest[at + 1..], ";", "entity")?;
        let c = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => entity
                .strip_prefix("#x")
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| entity.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        out.push(c.ok_or_else(|| format!("unknown entity &{entity};"))?);
        rest = tail;
    }
    out.push_str(rest);
    Ok(out)
}

/// Escapes text for writing it into XML.
pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_prefixes_attributes_entities_and_cdata() {
        let doc = parse("<?xml version=\"1.0\"?><!-- x --><i:Invoice xmlns:i='u'><cbc:ID a=\"1 &lt; 2\">A&amp;B &#x20AC;</cbc:ID><Note><![CDATA[<raw>]]></Note><Empty/></i:Invoice>").unwrap();
        assert_eq!(doc.name, "Invoice");
        assert_eq!(doc.at("ID").unwrap(), "A&B €");
        assert_eq!(doc.child("ID").unwrap().attributes[0].1, "1 < 2");
        assert_eq!(doc.at("Note").unwrap(), "<raw>");
        assert_eq!(doc.at("Empty"), None);
    }

    #[test]
    fn refuses_doctypes_and_broken_documents() {
        let bomb = "<!DOCTYPE x [<!ENTITY a \"aaaa\">]><Invoice>&a;</Invoice>";
        assert!(parse(bomb).unwrap_err().contains("not allowed"));
        assert!(parse("<a><b></a>").unwrap_err().contains("</a>"));
        assert!(parse("<a>").unwrap_err().contains("never closed"));
        assert!(parse("<a>&nope;</a>").is_err());
        assert!(parse("</a>").is_err());
    }
}
