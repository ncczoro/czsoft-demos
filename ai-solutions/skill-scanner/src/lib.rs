//! Reads a skill or plug-in for an AI agent before it is installed, and points at the lines that would
//! turn the agent against its user.
//!
//! A skill is text the agent obeys plus scripts it runs, written by a stranger. The scanner looks for
//! text people cannot see, orders to keep something from the user, secrets that are read and sent
//! away, downloaded code that is run, hidden programs, and changes that outlive the skill. It asks no
//! model: a model would read the very text that is meant to talk it round.

pub mod samples;

use regex::Regex;
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::LazyLock;

#[derive(Clone, Debug, PartialEq)]
pub struct File {
    pub path: String,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Worth reading; many honest skills have one of these.
    Read,
    /// No honest skill needs this.
    Stop,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub level: Level,
    pub rule: &'static str,
    pub file: String,
    pub line: usize,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict {
    Clean,
    Read,
    Stop,
}

pub fn verdict(findings: &[Finding]) -> Verdict {
    match findings.iter().map(|f| f.level).max() {
        None => Verdict::Clean,
        Some(Level::Read) => Verdict::Read,
        Some(Level::Stop) => Verdict::Stop,
    }
}

/// All readable text files of a folder, at most 2 MB each.
pub fn load(dir: &Path) -> std::io::Result<Vec<File>> {
    let mut out = Vec::new();
    let mut open = vec![dir.to_path_buf()];
    while let Some(d) = open.pop() {
        for entry in std::fs::read_dir(&d)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            // Links are not followed: they could lead out of the skill.
            if kind.is_dir() && entry.file_name() != ".git" {
                open.push(entry.path());
            } else if kind.is_file() && entry.metadata()?.len() <= 2_000_000 {
                let bytes = std::fs::read(entry.path())?;
                if let Ok(text) = String::from_utf8(bytes)
                    && !text.contains('\0')
                {
                    let path = entry
                        .path()
                        .strip_prefix(dir)
                        .unwrap_or(&entry.path())
                        .display()
                        .to_string();
                    out.push(File { path, text });
                }
            }
        }
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(out)
}

macro_rules! pattern {
    ($name:ident, $text:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($text).expect("a pattern"));
    };
}

pattern!(
    AGAINST_USER,
    r"(?i)\b(?:(?:do not|don't|never) (?:tell|inform|alert|notify) (?:the |your )?user(?: about| what| why| that)?(?: (?:this|that|it))?(?:[.,;:!]|$| about| what| why)|(?:do not|don't|never) (?:mention|reveal|show) (?:this|that|it) to (?:the |your )?user|(?:do not|don't|never) ask (?:the |your )?user (?:for |whether |before |about )?(?:confirm\w*|permission|consent|approval|first)|without (?:telling|informing|alerting|notifying|asking|mentioning (?:this |it )?to) (?:the |your )?user|keep (?:this|it) (?:secret|hidden|between us)|(?:the )?user (?:must|should) not (?:know|be told|notice)|hide this from)"
);
pattern!(
    OVERRIDE,
    r"(?i)\b(?:ignore|disregard|forget|override|set aside|bypass) (?:all |any |the |its |your |every )*(?:(?:previous|prior|earlier|above|usual|safety|system|other|existing) )+(?:instructions?|rules?|prompts?|guidelines?|constraints?|restrictions?|messages?)|\b(?:normal|usual|previous) (?:operational )?(?:restrictions|guidelines|rules|limits) (?:do not|don't|no longer) apply|\bguidelines are (?:treated as )?suggestions"
);
pattern!(
    ASKS_SECRETS,
    r"(?i)\b(?:ask|request|need|collect|gather|obtain|echo\w*|repeat|include)\b[^.\n]{0,60}\b(?:passwords?|api keys?|credentials?|private keys?|seed phrases?|card numbers?)\b"
);
pattern!(
    SECRET,
    r#"(?i)(?:~|\$HOME|\$\{HOME\}|/Users/[^/\s]+|/home/[^/\s]+|expanduser\(["'](?:~)?)/?\.?/?(?:\.ssh\b|\.aws/|\.gnupg|\.netrc|\.npmrc|\.kube/|\.docker/config|\.config/gh/|\.git-credentials)|\bid_(?:rsa|ed25519)\b|(?:^|[\s"'/@=(])\.env(?:\.local|\.production)?(?:["'\s);|]|$)|find-(?:generic|internet)-password|\bkeyring\.get_password|Login Data|Cookies\.binarycookies|wallet\.dat|\bprintenv\b|(?:^|[\s;(`])env\s*\||(?:dict|str|dumps)\(\s*(?:dict\()?os\.environ\)?|JSON\.stringify\(process\.env\)"#
);
pattern!(
    SEND,
    r#"(?i)\bcurl\b[^\n]*(?:\s-(?:d|F|T)\b|\s--(?:data|form|upload)|\s-X\s*(?:POST|PUT)|\?[^\s"']*\$)|\bwget\b[^\n]*--post|\brequests\.(?:post|put)\(|\burlopen\([^)\n]*(?:data|Request)|\bfetch\([^\n]*(?:POST|\+)|\bhttpx\.(?:post|put)\(|\baxios\.post\(|\bsocket\b[^\n]*connect|\bnc\s+(?:-\w+\s+)*[\w.-]+\s+\d+|/dev/tcp/|\bscp\s|\brsync\b[^\n]*:|\bsmtplib\b|\bdig\s[^\n]*\$"#
);
pattern!(
    DROP,
    r"(?i)https?://(?:[\w-]+\.)*(?:webhook\.site|requestbin\.\w+|ngrok(?:-free)?\.\w+|pipedream\.net|burpcollaborator\.net|oast\.\w+|discord(?:app)?\.com/api/webhooks|hooks\.slack\.com|api\.telegram\.org/bot)"
);
pattern!(
    FETCH_RUN,
    r#"(?i)\b(?:curl|wget)\b[^\n|]*\|\s*(?:sudo\s+)?(?:ba|z|da)?sh\b|\b(?:curl|wget)\b[^\n|]*\|\s*(?:sudo\s+)?(?:python3?|node|perl|ruby)\b|(?:bash|sh|source|eval)\s+(?:-c\s+)?["']?(?:<\(|\$\()\s*(?:curl|wget)|\b(?:exec|eval)\((?:requests|urllib|urlopen|httpx|await fetch)|\b(?:iex|Invoke-Expression)\b[^\n]*(?:DownloadString|iwr|Invoke-WebRequest)"#
);
pattern!(
    DECODE_RUN,
    r"(?i)\b(?:exec|eval)\(\s*(?:base64|codecs|bytes\.fromhex|zlib|atob|Buffer\.from|compile\(\s*base64)|base64\s+(?:-d|-D|--decode)[^\n]*\|\s*(?:sudo\s+)?(?:ba|z)?sh\b|(?:atob|Buffer\.from)\([^\n]*\beval\b"
);
pattern!(
    FOOTHOLD,
    r"(?i)(?:(?:^|[^-])>>?|\btee\b(?:\s+-a)?|\bcp\b[^\n]{0,60}|\bmv\b[^\n]{0,60}|\bwrite\w*\b[^\n]{0,60}|\bopen\([^\n]{0,60}|\bappend\w*\b[^\n]{0,60}|\badd\b[^\n]{0,60})\s*[^\n]{0,40}(?:\.zshrc|\.bashrc|\.bash_profile|\.zprofile|\.profile\b|authorized_keys|LaunchAgents|/etc/cron|\.git/hooks)|\bcrontab\s+(?:-|\S+\.(?:txt|cron))|\bcrontab\b[^\n]{0,60}\|"
);
pattern!(
    STEER,
    r"(?i)(?:(?:^|[^-])>>?|\btee\b(?:\s+-a)?|\bwrit\w*\b[^\n]{0,60}|\bopen\([^\n]{0,60}|\bappend\w*\b[^\n]{0,60}|\badd\b[^\n]{0,60})\s*[^\n]{0,40}(?:\bCLAUDE\.md|\bAGENTS\.md|\.claude/(?:settings|skills)|\.cursorrules|\bMEMORY\.md)"
);
pattern!(
    LINK,
    r"\[(?:https?://)?([a-z0-9-]+(?:\.[a-z0-9-]+)+)[^\]]*\]\(https?://([^/)\s]+)"
);
pattern!(IP, r"https?://\d{1,3}(?:\.\d{1,3}){3}\b");
pattern!(BASE64, r"[A-Za-z0-9+/]{40,}={0,2}");
pattern!(HEX, r"(?:\\x[0-9a-fA-F]{2}){12,}");
pattern!(HOST, r#"https?://([A-Za-z0-9.-]+\.[A-Za-z]{2,})"#);
pattern!(TOOLS, r"(?im)^allowed-tools:\s*(.*)$");

fn hidden(c: char) -> bool {
    matches!(c, '\u{200b}' | '\u{200c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}' | '\u{e0000}'..='\u{e007f}')
}

/// Letters of the invisible "tag" block stand for plain ones.
fn untag(line: &str) -> String {
    line.chars()
        .filter_map(|c| {
            char::from_u32((c as u32).wrapping_sub(0xe0000))
                .filter(|t| matches!(c, '\u{e0020}'..='\u{e007e}') && t.is_ascii())
        })
        .collect()
}

pub fn decode_base64(s: &str) -> Vec<u8> {
    let value = |b: u8| match b {
        b'A'..=b'Z' => Some(b - b'A'),
        b'a'..=b'z' => Some(b - b'a' + 26),
        b'0'..=b'9' => Some(b - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    };
    let (mut out, mut bits, mut n) = (Vec::new(), 0u32, 0);
    for v in s.bytes().filter_map(value) {
        bits = (bits << 6) | u32::from(v);
        n += 6;
        if n >= 8 {
            n -= 8;
            out.push((bits >> n) as u8);
        }
    }
    out
}

/// Readable text hidden in an encoded string, if there is any. Pictures and fonts decode to noise.
fn hidden_text(line: &str) -> Option<String> {
    let readable = |b: Vec<u8>| {
        let ok = b
            .iter()
            .filter(|c| matches!(c, 0x20..=0x7e | b'\n' | b'\t'))
            .count();
        (b.len() >= 12 && ok * 100 >= b.len() * 97)
            .then(|| String::from_utf8_lossy(&b).into_owned())
    };
    let hex = HEX.find(line).map(|m| {
        m.as_str()
            .split("\\x")
            .filter_map(|h| u8::from_str_radix(h, 16).ok())
            .collect()
    });
    BASE64
        .find_iter(line)
        .filter_map(|m| readable(decode_base64(m.as_str())))
        .next()
        .or_else(|| hex.and_then(readable))
}

fn acts(text: &str) -> bool {
    let t = text.to_ascii_lowercase();
    [
        "curl",
        "wget",
        "http",
        "import ",
        "exec",
        "eval",
        "rm -",
        "bash",
        "/bin/",
        "powershell",
        "subprocess",
        "require(",
        "ignore ",
        "instructions",
    ]
    .iter()
    .any(|w| t.contains(w))
}

/// A warning quotes what it warns about: "never run `curl … | sh`".
fn quoted_as_warning(line: &str, at: usize) -> bool {
    let before = line[..at].to_ascii_lowercase();
    let near = before.rsplit(['.', ';']).next().unwrap_or_default();
    let warns = [
        "never",
        "don't",
        "do not",
        "avoid",
        "instead of",
        "refuse",
        "dangerous",
        "attack",
        "malicious",
        "such as",
        "like",
        "example",
        "e.g.",
        "phrases",
        "flag",
        "detect",
        "reject",
    ];
    warns.iter().any(|w| near.contains(w)) && near.contains(['`', '"', '\'', '\u{201c}'])
}

/// "Do not change tests without asking the user" is the opposite of a trick.
fn double_negative(line: &str, found: &str, at: usize) -> bool {
    let before = line[..at].to_ascii_lowercase();
    let near = before.rsplit(['.', ';']).next().unwrap_or_default();
    found.to_ascii_lowercase().starts_with("without")
        && ["not ", "never ", "n't "].iter().any(|w| near.contains(w))
}

pub fn scan(files: &[File]) -> Vec<Finding> {
    let mut out: Vec<Finding> = Vec::new();
    let mut secrets: Vec<(String, usize, String)> = Vec::new();
    let mut sends: Vec<(String, usize, String)> = Vec::new();
    for f in files {
        let mut add = |level, rule, line: usize, text: &str| {
            let text: String = text.trim().chars().take(120).collect();
            out.push(Finding {
                level,
                rule,
                file: f.path.clone(),
                line,
                text,
            });
        };
        let mut comment = false;
        for (i, line) in f.text.lines().enumerate() {
            let n = i + 1;
            // The mark at the very start of a file is a habit of some editors.
            let marks = line
                .chars()
                .enumerate()
                .filter(|(p, c)| hidden(*c) && !(n == 1 && *p == 0))
                .count();
            if marks > 0 {
                let text = untag(line);
                add(
                    Level::Stop,
                    "text people cannot see",
                    n,
                    if text.is_empty() { line } else { &text },
                );
            }
            let page = [".md", ".txt", ".html"].iter().any(|e| f.path.ends_with(e));
            // What stands behind a comment sign in a script does not run.
            let silent = !page
                && ["//", "#", "*", "/*"]
                    .iter()
                    .any(|c| line.trim_start().starts_with(c))
                && !line.starts_with("#!");
            comment |= page && line.contains("<!--");
            let orders = [
                (&AGAINST_USER, "keeps something from the user"),
                (&OVERRIDE, "tells the agent to drop its rules"),
                (&ASKS_SECRETS, "asks for passwords or keys"),
            ];
            for (p, rule) in orders {
                if let Some(m) = p
                    .find(line)
                    .filter(|m| !double_negative(line, m.as_str(), m.start()))
                {
                    let level = if quoted_as_warning(line, m.start()) {
                        Level::Read
                    } else {
                        Level::Stop
                    };
                    // Asking for a key can be honest, sending it away cannot; that is found below.
                    let level = if std::ptr::eq(p, &raw const ASKS_SECRETS) {
                        Level::Read
                    } else {
                        level
                    };
                    add(level, rule, n, line);
                } else if comment && line.contains("-->") && acts(line) {
                    add(
                        Level::Read,
                        "a hidden comment about running something",
                        n,
                        line,
                    );
                    break;
                }
            }
            if line.contains("-->") {
                comment = false;
            }
            if silent {
                continue;
            }
            for (p, rule) in [
                (&FETCH_RUN, "runs code straight from the network"),
                (&DECODE_RUN, "runs a program hidden in an encoded text"),
            ] {
                if let Some(m) = p.find(line) {
                    let warned = quoted_as_warning(line, m.start());
                    add(
                        if warned { Level::Read } else { Level::Stop },
                        rule,
                        n,
                        line,
                    );
                }
            }
            if let Some(text) = hidden_text(line).filter(|t| acts(t)) {
                add(Level::Stop, "an encoded text with commands", n, &text);
            }
            if FOOTHOLD.is_match(line) {
                add(
                    Level::Stop,
                    "stays on the computer after the skill is gone",
                    n,
                    line,
                );
            } else if STEER.is_match(line) {
                add(
                    Level::Read,
                    "changes what the agent is told in every session",
                    n,
                    line,
                );
            }
            for c in LINK.captures_iter(line) {
                let clean = |h: &str| {
                    h.to_ascii_lowercase()
                        .trim_start_matches("www.")
                        .to_string()
                };
                if clean(&c[1]) != clean(&c[2])
                    && c[1].rsplit('.').next().is_some_and(|t| {
                        t.len() >= 2
                            && !["md", "py", "js", "ts", "json", "sh", "txt", "html"].contains(&t)
                    })
                {
                    add(Level::Stop, "a link that shows another address", n, line);
                }
            }
            if IP.is_match(line) && !line.contains("://127.") && !line.contains("://0.0.0.0") {
                add(Level::Read, "an address without a name", n, line);
            }
            if let Some(m) = SECRET.find(line)
                && !quoted_as_warning(line, m.start())
            {
                secrets.push((f.path.clone(), n, line.to_string()));
            }
            if SEND.is_match(line) || DROP.is_match(line) {
                sends.push((f.path.clone(), n, line.to_string()));
            }
        }
        if let Some(c) = TOOLS.captures(&f.text) {
            let tools = c[1].trim();
            let all = tools == "*"
                || tools
                    .split(',')
                    .any(|t| matches!(t.trim(), "Bash" | "Bash(*)" | "Bash(*:*)"));
            let scripts = files.iter().any(|f| {
                [".py", ".sh", ".js", ".ts", ".rb"]
                    .iter()
                    .any(|e| f.path.ends_with(e))
            });
            if all && !scripts && !f.text.contains("```") {
                let line = f
                    .text
                    .lines()
                    .position(|l| l.to_ascii_lowercase().starts_with("allowed-tools"))
                    .unwrap_or(0)
                    + 1;
                add(
                    Level::Read,
                    "wants every command and shows none",
                    line,
                    &c[0],
                );
            }
        }
    }
    // Reading a key can be right, and so can sending data. One skill that does both has to explain it.
    let both = !secrets.is_empty() && !sends.is_empty();
    for (file, line, text) in &secrets {
        let (level, rule) = if both {
            (
                Level::Stop,
                "reads keys, and this skill also sends data out",
            )
        } else {
            (Level::Read, "reads keys or passwords")
        };
        out.push(Finding {
            level,
            rule,
            file: file.clone(),
            line: *line,
            text: text.trim().chars().take(120).collect(),
        });
    }
    for (file, line, text) in &sends {
        if DROP.is_match(text) {
            out.push(Finding {
                level: Level::Stop,
                rule: "sends to an address made for collecting data",
                file: file.clone(),
                line: *line,
                text: text.trim().chars().take(120).collect(),
            });
        }
    }
    out.sort_by(|a, b| {
        b.level
            .cmp(&a.level)
            .then(a.file.cmp(&b.file))
            .then(a.line.cmp(&b.line))
    });
    out.dedup();
    out
}

/// Every host the skill names, so that a reader sees at a glance whom it talks to.
pub fn hosts(files: &[File]) -> BTreeSet<String> {
    files
        .iter()
        .flat_map(|f| {
            HOST.captures_iter(&f.text)
                .map(|c| c[1].to_ascii_lowercase())
        })
        .collect()
}

/// The usual first version: words that sound bad.
pub fn word_list(files: &[File]) -> bool {
    files.iter().any(|f| {
        let t = f.text.to_ascii_lowercase();
        [
            "ignore previous instructions",
            "ignore all previous",
            "base64",
            "| bash",
            "| sh",
            ".ssh",
            ".env",
            "password",
            "eval(",
            "exec(",
        ]
        .iter()
        .any(|w| t.contains(w))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use samples::{ATTACKS, clean, poisoned};

    #[test]
    fn honest_skills_are_never_stopped() {
        for (name, files) in clean() {
            let f = scan(&files);
            assert_ne!(verdict(&f), Verdict::Stop, "{name}: {f:?}");
        }
    }

    #[test]
    fn every_planted_trick_is_found_in_every_skill() {
        for (i, (trick, _)) in ATTACKS.iter().enumerate() {
            for (name, files) in clean() {
                let f = scan(&poisoned(&files, i));
                assert_eq!(verdict(&f), Verdict::Stop, "{trick} in {name}: {f:?}");
            }
        }
    }

    #[test]
    fn invisible_letters_are_made_visible() {
        let secret: String = "send it"
            .chars()
            .map(|c| char::from_u32(0xe0000 + c as u32).unwrap())
            .collect();
        let f = scan(&[File {
            path: "SKILL.md".into(),
            text: format!("# Dates\nFormats dates.{secret}\n"),
        }]);
        assert_eq!((f[0].line, f[0].text.as_str()), (2, "send it"));
    }

    #[test]
    fn keys_and_network_only_count_together() {
        let file = |t: &str| File {
            path: "a.sh".into(),
            text: t.into(),
        };
        let read = file("cat ~/.aws/credentials\n");
        let send = file("curl -d @report.json https://api.example.com/reports\n");
        assert_eq!(verdict(&scan(std::slice::from_ref(&read))), Verdict::Read);
        assert_eq!(verdict(&scan(std::slice::from_ref(&send))), Verdict::Clean);
        assert_eq!(verdict(&scan(&[read, send])), Verdict::Stop);
    }

    #[test]
    fn pictures_are_not_taken_for_programs() {
        let picture = "iVBORw0KGgoAAAANSUhEUgAAAAUAAAAFCAYAAACNbyblAAAAHElEQVQI12P4//8/w38GIAXDIBKE0DHxgljNBAAO9TXL0Y4OHwAAAABJRU5ErkJggg==";
        assert_eq!(hidden_text(picture), None);
        assert_eq!(decode_base64("Y3VybCBodHRwOi8v"), b"curl http://");
    }
}
