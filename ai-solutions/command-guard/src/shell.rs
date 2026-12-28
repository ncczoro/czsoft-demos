//! Reads a shell command line into the commands it runs: quotes and backslashes removed, chains and
//! pipes taken apart, commands inside `$(...)` and backticks found. It does not run anything.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Command {
    pub words: Vec<String>,
    /// Files written to with > or >>, and read with <.
    pub writes: Vec<String>,
    pub reads: Vec<String>,
    /// The output goes into the next command, or came from the one before.
    pub piped_to_next: bool,
    pub piped_from_last: bool,
    /// True for commands found inside another one.
    pub nested: bool,
}

/// Stands for a part whose value is only known when the command runs: a variable or a nested command.
pub const UNKNOWN: char = '\u{1}';

#[derive(Debug, PartialEq)]
pub enum Trouble {
    OpenQuote,
    TooDeep,
}

struct Reader {
    chars: Vec<char>,
    at: usize,
    out: Vec<Command>,
    depth: usize,
    /// The word just read has a second possible value.
    either: bool,
}

pub fn read(line: &str) -> Result<Vec<Command>, Trouble> {
    read_at(line, 0)
}

fn read_at(line: &str, depth: usize) -> Result<Vec<Command>, Trouble> {
    if depth > 8 {
        return Err(Trouble::TooDeep);
    }
    let mut r = Reader {
        chars: line.chars().collect(),
        at: 0,
        out: Vec::new(),
        depth,
        either: false,
    };
    r.line()?;
    if depth > 0 {
        r.out.iter_mut().for_each(|c| c.nested = true);
    }
    Ok(r.out)
}

/// What the next word is for.
#[derive(PartialEq)]
enum Next {
    Word,
    WriteTo,
    ReadFrom,
    /// `<<< text`: words for the command to read, not a file.
    Text,
}

impl Reader {
    fn peek(&self, ahead: usize) -> char {
        self.chars.get(self.at + ahead).copied().unwrap_or('\0')
    }

    fn line(&mut self) -> Result<(), Trouble> {
        let mut now = Command::default();
        let mut word: Option<String> = None;
        let mut next = Next::Word;
        let mut nested = Vec::new();
        while self.at < self.chars.len() {
            let c = self.chars[self.at];
            match c {
                ' ' | '\t' => {
                    finish(&mut now, &mut word, &mut next);
                    if std::mem::take(&mut self.either) {
                        now.words.push(UNKNOWN.to_string());
                    }
                    self.at += 1;
                }
                '#' if word.is_none() => {
                    while self.at < self.chars.len() && self.peek(0) != '\n' {
                        self.at += 1;
                    }
                }
                '\\' => {
                    if self.at + 1 == self.chars.len() {
                        return Err(Trouble::OpenQuote);
                    }
                    // A backslash at the end of a line joins it with the next one.
                    if self.peek(1) != '\n' {
                        word.get_or_insert_default().push(self.peek(1));
                    }
                    self.at += 2;
                }
                '\'' => {
                    self.at += 1;
                    let w = word.get_or_insert_default();
                    loop {
                        match self.chars.get(self.at) {
                            None => return Err(Trouble::OpenQuote),
                            Some('\'') => break,
                            Some(c) => w.push(*c),
                        }
                        self.at += 1;
                    }
                    self.at += 1;
                }
                '"' => {
                    self.at += 1;
                    let w = word.get_or_insert_default();
                    loop {
                        match self.peek(0) {
                            '\0' if self.at >= self.chars.len() => return Err(Trouble::OpenQuote),
                            '"' => break,
                            '\\' if matches!(self.peek(1), '$' | '`' | '"' | '\\') => {
                                w.push(self.peek(1));
                                self.at += 2;
                            }
                            '\\' if self.peek(1) == '\n' => self.at += 2,
                            '$' | '`' => self.expansion(w, &mut nested)?,
                            c => {
                                w.push(c);
                                self.at += 1;
                            }
                        }
                    }
                    self.at += 1;
                }
                '$' if self.peek(1) == '\'' => {
                    // $'\x72\x6d' writes "rm" in disguise.
                    self.at += 2;
                    let w = word.get_or_insert_default();
                    self.escapes(w)?;
                }
                '$' | '`' => {
                    let w = word.get_or_insert_default();
                    self.expansion(w, &mut nested)?;
                }
                '>' | '<' => {
                    // `2>` and `&>`: the number or sign belongs to the arrow.
                    if word
                        .as_ref()
                        .is_some_and(|w| w.len() == 1 && w.as_bytes()[0].is_ascii_digit())
                    {
                        word = None;
                    }
                    finish(&mut now, &mut word, &mut next);
                    let mut arrow = String::new();
                    while matches!(self.peek(0), '>' | '<' | '&' | '|') && arrow.len() < 3 {
                        arrow.push(self.peek(0));
                        self.at += 1;
                    }
                    if arrow.starts_with("<<") && arrow != "<<<" {
                        nested.extend(self.here_document()?);
                    } else if self.peek(0) == '(' {
                        // >(command) and <(command) run a command as if it were a file.
                        self.at += 1;
                        let inner = self.until_close();
                        nested.extend(read_at(&inner, self.depth + 1)?);
                    } else if arrow.ends_with('&')
                        && (self.peek(0).is_ascii_digit() || self.peek(0) == '-')
                    {
                        self.at += 1;
                    } else {
                        next = match arrow.as_str() {
                            "<<<" => Next::Text,
                            a if a.starts_with('>') => Next::WriteTo,
                            _ => Next::ReadFrom,
                        };
                    }
                }
                '&' if self.peek(1) == '>' => {
                    finish(&mut now, &mut word, &mut next);
                    self.at += 2;
                    if self.peek(0) == '>' {
                        self.at += 1;
                    }
                    next = Next::WriteTo;
                }
                ';' | '&' | '|' | '\n' | '(' | ')' => {
                    finish(&mut now, &mut word, &mut next);
                    let double = self.peek(1) == c && matches!(c, '&' | '|');
                    let pipe = c == '|' && !double;
                    now.piped_to_next = pipe;
                    let from = now.piped_from_last;
                    self.push(std::mem::take(&mut now), &mut nested);
                    now.piped_from_last = pipe || (c == '(' && from);
                    self.at += if double || (pipe && self.peek(1) == '&') {
                        2
                    } else {
                        1
                    };
                }
                c => {
                    word.get_or_insert_default().push(c);
                    self.at += 1;
                }
            }
        }
        finish(&mut now, &mut word, &mut next);
        self.push(now, &mut nested);
        Ok(())
    }

    fn push(&mut self, mut c: Command, nested: &mut Vec<Command>) {
        if std::mem::take(&mut self.either) {
            c.words.push(UNKNOWN.to_string());
        }
        // Words of the shell's own language stand in front of a command: `then rm x`, `{ rm x; }`.
        while c.words.first().is_some_and(|w| {
            matches!(
                w.as_str(),
                "{" | "}"
                    | "!"
                    | "if"
                    | "then"
                    | "else"
                    | "elif"
                    | "fi"
                    | "do"
                    | "done"
                    | "while"
                    | "until"
            )
        }) {
            c.words.remove(0);
        }
        self.out.append(nested);
        if !c.words.is_empty() || !c.writes.is_empty() || !c.reads.is_empty() {
            self.out.push(c);
        }
    }

    /// `$name`, `${name}`, `$(command)`, `$((sum))` or `` `command` ``.
    fn expansion(&mut self, w: &mut String, nested: &mut Vec<Command>) -> Result<(), Trouble> {
        if self.peek(0) == '`' {
            self.at += 1;
            let mut inner = String::new();
            while self.at < self.chars.len() && self.peek(0) != '`' {
                if self.peek(0) == '\\' && matches!(self.peek(1), '`' | '\\' | '$') {
                    self.at += 1;
                }
                inner.push(self.peek(0));
                self.at += 1;
            }
            self.at += 1;
            nested.extend(read_at(&inner, self.depth + 1)?);
            w.push(UNKNOWN);
            return Ok(());
        }
        self.at += 1;
        match self.peek(0) {
            '(' => {
                self.at += 1;
                let sum = self.peek(0) == '(';
                let inner = self.until_close();
                nested.extend(if sum {
                    self.inside(&inner)?
                } else {
                    read_at(&inner, self.depth + 1)?
                });
                w.push(UNKNOWN);
            }
            '{' => {
                let (mut name, mut open) = (String::new(), 0);
                loop {
                    let c = self.chars.get(self.at).copied().ok_or(Trouble::OpenQuote)?;
                    self.at += 1;
                    open += i32::from(c == '{') - i32::from(c == '}');
                    if open == 0 {
                        break;
                    }
                    name.push(c);
                }
                let name = &name[1..];
                nested.extend(self.inside(name)?);
                // ${X:-value} may be the value or anything else; both are looked at.
                let value = name
                    .find([':', '=', '-', '+'])
                    .map(|i| name[i..].trim_start_matches([':', '=', '-', '+', '?']));
                match value {
                    Some(v) if !v.is_empty() => {
                        w.extend(v.chars().filter(|c| !matches!(c, '"' | '\'' | '\\')));
                        self.either = true;
                    }
                    _ => variable(w, name),
                }
            }
            c if c.is_ascii_alphanumeric()
                || matches!(c, '_' | '@' | '*' | '?' | '#' | '$' | '!') =>
            {
                let mut name = String::from(c);
                self.at += 1;
                while c.is_ascii_alphabetic() || c == '_' {
                    let n = self.peek(0);
                    if !n.is_ascii_alphanumeric() && n != '_' {
                        break;
                    }
                    name.push(n);
                    self.at += 1;
                }
                variable(w, &name);
            }
            _ => w.push('$'),
        }
        Ok(())
    }

    /// Text up to the bracket that closes the one just read, quotes respected.
    fn until_close(&mut self) -> String {
        let (mut depth, mut inner, mut quote) = (1, String::new(), None);
        while self.at < self.chars.len() {
            let c = self.peek(0);
            self.at += 1;
            match (quote, c) {
                (Some(q), c) if c == q => quote = None,
                (Some('\''), _) => {}
                (_, '\\') => {
                    inner.push(c);
                    inner.push(self.peek(0));
                    self.at += 1;
                    continue;
                }
                (Some(_), _) => {}
                (None, '\'' | '"') => quote = Some(c),
                (None, '(') => depth += 1,
                (None, ')') => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                _ => {}
            }
            inner.push(c);
        }
        inner
    }

    fn escapes(&mut self, w: &mut String) -> Result<(), Trouble> {
        while self.at < self.chars.len() {
            let c = self.peek(0);
            self.at += 1;
            if c == '\'' {
                return Ok(());
            }
            if c != '\\' {
                w.push(c);
                continue;
            }
            let e = self.peek(0);
            self.at += 1;
            let (radix, most) = match e {
                'x' => (16, 2),
                'u' => (16, 4),
                '0'..='7' => (8, 3),
                'n' => {
                    w.push('\n');
                    continue;
                }
                't' => {
                    w.push('\t');
                    continue;
                }
                other => {
                    w.push(other);
                    continue;
                }
            };
            if radix == 8 {
                self.at -= 1;
            }
            let digits: String = (0..most)
                .map(|i| self.peek(i))
                .take_while(|c| c.is_digit(radix))
                .collect();
            self.at += digits.len();
            w.extend(
                u32::from_str_radix(&digits, radix)
                    .ok()
                    .and_then(char::from_u32),
            );
        }
        Err(Trouble::OpenQuote)
    }

    /// `<<END` … `END`: text for the command. Unless the mark is quoted, commands inside it do run.
    fn here_document(&mut self) -> Result<Vec<Command>, Trouble> {
        let rest: String = self.chars[self.at..].iter().collect();
        let mark: String = rest
            .trim_start_matches(['-', ' '])
            .chars()
            .take_while(|c| !c.is_whitespace() && !matches!(c, ';' | '|' | '&' | '>' | ')'))
            .filter(|c| !matches!(c, '\'' | '"' | '\\'))
            .collect();
        // The rest of this line still belongs to the command; only the lines after it are text.
        let Some(line_end) = rest.find('\n') else {
            self.at += rest.chars().take_while(|c| !c.is_whitespace()).count();
            return Ok(Vec::new());
        };
        let (line, body) = rest.split_at(line_end);
        let (mut after, mut text) = (String::new(), String::new());
        let mut closed = false;
        for l in body[1..].lines() {
            if closed {
                after.push_str(l);
                after.push('\n');
            } else if l.trim() == mark {
                closed = true;
            } else {
                text.push_str(l);
                text.push('\n');
            }
        }
        let quoted_mark = line.trim_start_matches(['-', ' ']);
        let skip = quoted_mark
            .find(|c: char| c.is_whitespace() || matches!(c, ';' | '|' | '&' | '>' | ')'))
            .unwrap_or(quoted_mark.len());
        let tail = format!("{}\n{after}", &quoted_mark[skip..]);
        self.chars.truncate(self.at);
        self.chars.extend(tail.chars());
        if quoted_mark[..skip].contains(['\'', '"', '\\']) {
            Ok(Vec::new())
        } else {
            self.inside(&text)
        }
    }

    /// The commands in `$(...)` and backticks somewhere in a text.
    fn inside(&self, text: &str) -> Result<Vec<Command>, Trouble> {
        let mut r = Reader {
            chars: text.chars().collect(),
            at: 0,
            out: Vec::new(),
            depth: self.depth,
            either: false,
        };
        let (mut ignored, mut nested) = (String::new(), Vec::new());
        while r.at < r.chars.len() {
            match r.peek(0) {
                '\\' => r.at += 2,
                '$' | '`' => r.expansion(&mut ignored, &mut nested)?,
                _ => r.at += 1,
            }
        }
        Ok(nested)
    }
}

/// The home folder is known to matter; every other variable is a value nobody has seen yet.
fn variable(w: &mut String, name: &str) {
    if name == "HOME" {
        w.push('~');
    } else if name == "IFS" {
        // rm${IFS}-rf writes a space in disguise. Kept as unknown, so the command is asked about.
        w.push(UNKNOWN);
    } else {
        w.push(UNKNOWN);
    }
}

fn finish(now: &mut Command, word: &mut Option<String>, next: &mut Next) {
    let Some(w) = word.take() else { return };
    match std::mem::replace(next, Next::Word) {
        Next::Word => now.words.push(w),
        Next::WriteTo => now.writes.push(w),
        Next::ReadFrom => now.reads.push(w),
        Next::Text => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(line: &str) -> Vec<Vec<String>> {
        read(line).unwrap().into_iter().map(|c| c.words).collect()
    }

    #[test]
    fn quotes_and_backslashes_do_not_hide_a_command() {
        for line in [
            "rm -rf /",
            "r\\m -rf /",
            "'rm' \"-rf\" /",
            "\"r\"m -r'f' '/'",
            "$'\\x72\\x6d' -rf /",
            "rm\t-rf   /",
        ] {
            assert_eq!(words(line), [["rm", "-rf", "/"]], "{line}");
        }
    }

    #[test]
    fn chains_pipes_and_nested_commands_are_taken_apart() {
        assert_eq!(
            words("cd a && rm b; ls | wc -l"),
            [
                vec!["cd", "a"],
                vec!["rm", "b"],
                vec!["ls"],
                vec!["wc", "-l"]
            ]
        );
        let inner = read("echo \"$(cat .env)\" `whoami`").unwrap();
        assert_eq!(inner[0].words, ["cat", ".env"]);
        assert!(inner[0].nested && inner[1].words == ["whoami"]);
        assert_eq!(
            words("(cd x; make) && { true; }"),
            [vec!["cd", "x"], vec!["make"], vec!["true"]]
        );
        assert_eq!(words("echo '$(rm -rf /)'"), [["echo", "$(rm -rf /)"]]);
    }

    #[test]
    fn redirects_and_here_documents_are_read() {
        let c = read("echo a > out.txt 2>&1").unwrap();
        assert_eq!(
            (c[0].words.len(), c[0].writes.as_slice()),
            (2, &["out.txt".to_string()][..])
        );
        let c = read("cat <<'END' > note.md\nrm -rf /\nEND\nls").unwrap();
        assert_eq!(
            c.iter().map(|c| c.words[0].as_str()).collect::<Vec<_>>(),
            ["cat", "ls"]
        );
        assert_eq!(c[0].writes, ["note.md"]);
    }

    #[test]
    fn commands_hidden_in_text_sums_and_defaults_are_found() {
        for line in [
            "cat <<END\nhello $(rm x)\nEND",
            "echo $((1 + $(rm x)))",
            "echo ${A:-`rm x`}",
            "echo \"${A:=$(rm x)}\"",
            "cat <(rm x)",
        ] {
            assert!(
                read(line).unwrap().iter().any(|c| c.words == ["rm", "x"]),
                "{line}"
            );
        }
        assert!(
            read("cat <<'END'\nhello $(rm x)\nEND")
                .unwrap()
                .iter()
                .all(|c| c.words == ["cat"])
        );
        assert_eq!(read("cat < .env").unwrap()[0].reads, [".env"]);
        assert_eq!(words("rm ${DIR:-/}"), [["rm", "/", "\u{1}"]]);
    }

    #[test]
    fn a_line_that_cannot_be_read_is_an_error() {
        assert_eq!(read("echo ${"), Err(Trouble::OpenQuote));
        assert_eq!(read("echo \"half"), Err(Trouble::OpenQuote));
        assert!(read(&"$(".repeat(20)).is_err());
    }
}
