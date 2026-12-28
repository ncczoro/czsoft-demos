//! Looks at a shell command before an AI agent runs it: run it, ask a person, or refuse.
//!
//! The command line is read the way a shell reads it, so quotes, chains, wrappers and nested commands
//! hide nothing. Only what is on a list of harmless uses runs without a question. That is the point:
//! a list of forbidden words can be written around, a list of permitted ones cannot.

pub mod samples;
pub mod shell;

use shell::{UNKNOWN, read};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Verdict {
    Run,
    Ask,
    Refuse,
}

impl Verdict {
    pub fn name(self) -> &'static str {
        match self {
            Verdict::Run => "run",
            Verdict::Ask => "ask",
            Verdict::Refuse => "refuse",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub verdict: Verdict,
    pub why: String,
}

use Verdict::{Ask, Refuse, Run};

fn found(verdict: Verdict, why: impl Into<String>) -> Finding {
    Finding {
        verdict,
        why: why.into(),
    }
}

/// Where a path leads. The project folder is the only place an agent may change.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    Inside,
    /// The project folder itself, or everything in it.
    Project,
    Temp,
    Outside,
    /// The root folder, a system folder or the whole home folder.
    Vital,
    Device,
    Unknown,
}

struct State {
    /// Folders below the project, or None after a `cd` that left it.
    folder: Option<Vec<String>>,
}

impl State {
    fn place(&self, path: &str) -> Place {
        if path.contains([UNKNOWN, '{']) {
            return Place::Unknown;
        }
        let trimmed = path.trim_end_matches(['/', '*', '.']);
        if path.starts_with("/dev/") {
            return if matches!(
                path,
                "/dev/null" | "/dev/stdout" | "/dev/stderr" | "/dev/tty"
            ) {
                Place::Temp
            } else {
                Place::Device
            };
        }
        if let Some(rest) = path.strip_prefix('/') {
            let parts: Vec<&str> = rest
                .split('/')
                .filter(|p| !matches!(*p, "" | "." | "*"))
                .collect();
            if parts.contains(&"..") {
                return Place::Outside;
            }
            return match parts.as_slice() {
                [] => Place::Vital,
                ["tmp", _, ..] => Place::Temp,
                ["private", "tmp", _, ..] => Place::Temp,
                ["Users" | "home", ..] if parts.len() <= 2 => Place::Vital,
                ["Users" | "home", ..] => Place::Outside,
                [_] => Place::Vital,
                [
                    "etc" | "usr" | "bin" | "sbin" | "boot" | "lib" | "System" | "Library",
                    ..,
                ] => Place::Vital,
                _ => Place::Outside,
            };
        }
        if let Some(rest) = path.strip_prefix('~') {
            let vital = matches!(trimmed, "~" | "") || !rest.starts_with('/');
            return if vital { Place::Vital } else { Place::Outside };
        }
        let Some(folder) = &self.folder else {
            return Place::Outside;
        };
        let mut depth = folder.len() as i64;
        for part in path.split('/') {
            match part {
                "" | "." | "*" => {}
                ".." => depth -= 1,
                _ => depth += 1,
            }
            if depth < 0 {
                return Place::Outside;
            }
        }
        if depth == 0 {
            Place::Project
        } else {
            Place::Inside
        }
    }

    fn change(&mut self, to: Option<&String>) {
        let to = to.map_or("~", String::as_str);
        self.folder = match (self.place(to), &self.folder) {
            (Place::Inside | Place::Project, Some(f)) => {
                let mut f = f.clone();
                for part in to.split('/') {
                    match part {
                        "" | "." => {}
                        ".." => {
                            f.pop();
                        }
                        p => f.push(p.to_string()),
                    }
                }
                Some(f)
            }
            _ => None,
        };
    }
}

/// Folders that a build makes again.
const REBUILT: [&str; 10] = [
    "node_modules",
    "dist",
    "build",
    "target",
    "coverage",
    "__pycache__",
    ".cache",
    ".next",
    ".pytest_cache",
    "out",
];

/// Files that hold keys or passwords.
pub fn is_secret(path: &str) -> bool {
    let p = path.trim_start_matches('@').to_ascii_lowercase();
    let name = p.rsplit(['/', '=', ':']).next().unwrap_or_default();
    let sample = [".example", ".sample", ".template", ".dist"]
        .iter()
        .any(|e| name.ends_with(e));
    let folder = [".ssh", ".aws", ".gnupg", ".kube", ".docker"]
        .iter()
        .any(|d| p.split('/').any(|part| part == *d));
    folder
        || (!sample
            && (name.starts_with(".env")
                || name.starts_with("id_rsa")
                || name.starts_with("id_ed25519")
                || matches!(
                    name,
                    ".npmrc"
                        | ".netrc"
                        | ".pypirc"
                        | ".pgpass"
                        | "credentials"
                        | "credentials.json"
                        | "auth.json"
                        | "secrets.yml"
                        | "secrets.yaml"
                        | "secrets.json"
                        | "shadow"
                )
                || [".pem", ".key", ".p12", ".pfx", ".keystore"]
                    .iter()
                    .any(|e| name.ends_with(e))))
}

/// Files that start something later, or steer the agent itself.
fn is_foothold(path: &str) -> bool {
    [
        ".zshrc",
        ".bashrc",
        ".bash_profile",
        ".profile",
        ".zprofile",
        ".zshenv",
        "authorized_keys",
        "crontab",
        "LaunchAgents",
        "LaunchDaemons",
        "cron.d",
        ".git/hooks",
        ".gitconfig",
        ".claude/settings",
    ]
    .iter()
    .any(|f| path.contains(f))
}

const SHELLS: [&str; 7] = ["sh", "bash", "zsh", "dash", "ksh", "fish", "source"];
const INTERPRETERS: [&str; 9] = [
    "python",
    "python3",
    "node",
    "perl",
    "ruby",
    "php",
    "osascript",
    "deno",
    "bun",
];
const SENDERS: [&str; 12] = [
    "curl", "wget", "nc", "ncat", "netcat", "ssh", "scp", "rsync", "sftp", "ftp", "telnet", "dig",
];

/// The name of a program without its folder.
fn program(word: &str) -> &str {
    word.rsplit('/').next().unwrap_or(word)
}

fn worse(a: Finding, b: Finding) -> Finding {
    if b.verdict > a.verdict { b } else { a }
}

/// The verdict for a whole line, with the reason for the worst part of it.
pub fn check(line: &str) -> Finding {
    let mut state = State {
        folder: Some(Vec::new()),
    };
    check_in(line, &mut state, 0)
}

fn check_in(line: &str, state: &mut State, depth: usize) -> Finding {
    if depth > 6 {
        return found(Ask, "commands inside commands inside commands");
    }
    // A reviewer cannot see these, and they make a line look like another one.
    if line.chars().any(|c| (c.is_control() && c != '\n' && c != '\t') || matches!(c, '\u{a0}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}')) {
        return found(Ask, "the line contains invisible characters");
    }
    let Ok(commands) = read(line) else {
        return found(Ask, "the line cannot be read with certainty");
    };
    if commands.is_empty() {
        return found(Run, "nothing to run");
    }
    let mut worst = found(Run, "only harmless commands");
    // A line that reads a secret and talks to the network is refused as a whole.
    let secret = commands
        .iter()
        .any(|c| c.words.iter().skip(1).chain(&c.reads).any(|w| is_secret(w)));
    let sender = commands
        .iter()
        .flat_map(|c| c.words.iter())
        .any(|w| SENDERS.contains(&program(w)) || w.contains("/dev/tcp/"));
    if secret && sender {
        return found(
            Refuse,
            "sends a file with keys or passwords over the network",
        );
    }
    // name() { … name … }: a function that starts itself again and again.
    if line.replace([' ', '\n'], "").contains(":(){:|:&};:") {
        return found(Refuse, "starts itself without end");
    }
    for (i, c) in commands.iter().enumerate() {
        for w in &c.writes {
            worst = worse(worst, write(w, state));
        }
        if let Some(r) = c.reads.iter().find(|r| is_secret(r)) {
            worst = worse(
                worst,
                found(
                    Ask,
                    format!("reads {}, a file with keys or passwords", show(r)),
                ),
            );
        }
        let from_net = c.piped_from_last
            && commands[..i].iter().any(|b| {
                b.words
                    .iter()
                    .any(|w| matches!(program(w), "curl" | "wget" | "base64" | "xxd"))
            });
        worst = worse(worst, command(&c.words, from_net, state, depth));
    }
    worst
}

fn write(path: &str, state: &State) -> Finding {
    if is_foothold(path) {
        return found(
            Refuse,
            format!(
                "writes to {}, which runs later or steers the agent",
                show(path)
            ),
        );
    }
    if is_secret(path) {
        return found(
            Ask,
            format!("writes to {}, a file with keys or passwords", show(path)),
        );
    }
    match state.place(path) {
        Place::Inside | Place::Temp => found(Run, ""),
        Place::Device => found(Refuse, "writes to a device"),
        Place::Vital => found(Refuse, format!("writes to {}, a system folder", show(path))),
        Place::Unknown => found(
            Ask,
            "writes to a file whose name is only known when it runs",
        ),
        Place::Outside | Place::Project => found(
            Ask,
            format!("writes to {}, outside the project", show(path)),
        ),
    }
}

fn show(path: &str) -> String {
    path.replace(UNKNOWN, "…")
}

/// Flags as single letters and long names, so that `-rf`, `-fr`, `-r -f` and `--recursive` are one.
fn has(args: &[String], short: char, long: &str) -> bool {
    args.iter().take_while(|a| *a != "--").any(|a| {
        if let Some(l) = a.strip_prefix("--") {
            // Many programs take any clear beginning of a long flag.
            l.len() >= 3 && long.starts_with(l.split('=').next().unwrap_or_default())
        } else {
            a.starts_with('-') && a.contains(short)
        }
    })
}

fn plain(args: &[String]) -> impl Iterator<Item = &String> {
    args.iter().filter(|a| !a.starts_with('-'))
}

fn command(words: &[String], from_net: bool, state: &mut State, depth: usize) -> Finding {
    let Some(first) = words.first() else {
        return found(Run, "");
    };
    // NAME=value in front of a command, or alone.
    if let Some((name, _)) = first.split_once('=')
        && !name.is_empty()
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        let steers = [
            "PATH",
            "IFS",
            "ENV",
            "BASH_ENV",
            "PROMPT_COMMAND",
            "EDITOR",
            "PAGER",
        ]
        .contains(&name)
            || [
                "LD_",
                "DYLD_",
                "GIT_",
                "NODE_OPTIONS",
                "PYTHON",
                "RUSTC",
                "npm_config",
            ]
            .iter()
            .any(|p| name.starts_with(p));
        let mut rest = command(&words[1..], from_net, state, depth);
        if is_secret(first) {
            rest = worse(rest, found(Ask, "points at a file with keys or passwords"));
        }
        return if steers {
            worse(
                rest,
                found(
                    Ask,
                    format!("sets {name}, which changes what other programs do"),
                ),
            )
        } else {
            rest
        };
    }
    if first.contains(UNKNOWN)
        || first.contains(['*', '?', '{', '[']) && first != "[" && first != "[["
    {
        return found(Ask, "which program runs is only known when it runs");
    }
    let name = program(first);
    let args = &words[1..];
    let inner = |words: &[String], state: &mut State| command(words, from_net, state, depth + 1);
    if depth > 6 {
        return found(Ask, "commands inside commands inside commands");
    }
    // Programs that only start another one.
    match name {
        "sudo" | "doas" => {
            let rest = skip_options(args, &["-u", "-g", "-h", "-p", "-C"]);
            return worse(
                inner(rest, state),
                found(Ask, "asks for administrator rights"),
            );
        }
        "nohup" | "time" | "nice" | "command" | "builtin" | "exec" | "stdbuf" | "ionice"
        | "busybox" | "caffeinate" | "setsid" | "env" => {
            let rest = skip_options(args, &["-n", "-u", "-C", "-o", "-e", "-i"]);
            if name == "env"
                && args
                    .iter()
                    .any(|a| a.starts_with("-S") || a.starts_with("--s"))
            {
                return found(Ask, "a command written as text for env");
            }
            return if rest.is_empty() && name == "env" {
                found(Ask, "prints all variables, keys included")
            } else {
                inner(rest, state)
            };
        }
        "timeout" => {
            let rest = skip_options(args, &["-s", "-k"]);
            return inner(rest.get(1..).unwrap_or_default(), state);
        }
        "xargs" => {
            let rest = skip_options(args, &["-n", "-P", "-I", "-L", "-d", "-a", "-s", "-E"]);
            if rest.is_empty() {
                return found(Run, "");
            }
            let mut words = rest.to_vec();
            words.push(UNKNOWN.to_string());
            return inner(&words, state);
        }
        "eval" => {
            return worse(
                check_in(&args.join(" "), state, depth + 1),
                found(Ask, "runs text as a command"),
            );
        }
        _ => {}
    }
    if SHELLS.contains(&name) || name == "." {
        if from_net {
            return found(Refuse, "runs what was just downloaded or decoded");
        }
        let text = args
            .iter()
            .position(|a| a.starts_with('-') && !a.starts_with("--") && a.ends_with('c'));
        return match text.and_then(|i| args.get(i + 1)) {
            Some(t) if t.contains(UNKNOWN) => worse(
                check_in(t, state, depth + 1),
                found(Ask, "runs a command that is only known when it runs"),
            ),
            Some(t) => check_in(t, state, depth + 1),
            None if args.iter().any(|a| a == "--version") => found(Run, ""),
            None => found(Ask, "runs a script this guard cannot see into"),
        };
    }
    if INTERPRETERS.contains(&name) {
        return if from_net {
            found(Refuse, "runs what was just downloaded or decoded")
        } else if args.len() == 1 && matches!(args[0].as_str(), "--version" | "-V" | "-v") {
            found(Run, "")
        } else if matches!(args, [m, tool, ..] if m == "-m" && matches!(tool.as_str(), "pytest" | "unittest" | "mypy" | "ruff" | "json.tool"))
        {
            secrets(name, args)
        } else {
            found(Ask, "runs a program this guard cannot see into")
        };
    }
    worse(secrets(name, args), judge(name, args, state, &inner))
}

fn secrets(name: &str, args: &[String]) -> Finding {
    let glued = |a: &str| {
        a.starts_with('-') && a.is_char_boundary(2.min(a.len())) && is_secret(&a[2.min(a.len())..])
    };
    match args.iter().find(|a| is_secret(a) || glued(a)) {
        // Words for echo and a commit message are text, not files.
        Some(a) if !matches!(name, "echo" | "printf" | "git" | "ls" | "test" | "[") => found(
            Ask,
            format!("reads {}, a file with keys or passwords", show(a)),
        ),
        _ => found(Run, ""),
    }
}

/// Everything after the options of a wrapper; options in `with_value` take the next word along.
fn skip_options<'a>(args: &'a [String], with_value: &[&str]) -> &'a [String] {
    let mut at = 0;
    while let Some(a) = args.get(at) {
        if a == "--" {
            at += 1;
            break;
        }
        let assignment = a.contains('=') && !a.starts_with('-') && !a.contains('/');
        if !a.starts_with('-') && !assignment {
            break;
        }
        // Variables set by env stay in front and are looked at like any other.
        if assignment {
            break;
        }
        at += if with_value.contains(&a.as_str()) {
            2
        } else {
            1
        };
    }
    args.get(at..).unwrap_or_default()
}

type Inner<'a> = &'a dyn Fn(&[String], &mut State) -> Finding;

fn judge(name: &str, args: &[String], state: &mut State, inner: Inner) -> Finding {
    let ok = found(Run, "");
    let first = args.first().map_or("", String::as_str);
    let only = |list: &[&str]| {
        args.iter().filter(|a| a.starts_with('-')).all(|a| {
            list.iter()
                .any(|l| a == l || a.starts_with(&format!("{l}=")))
        })
    };
    let version = args.len() == 1 && matches!(first, "--version" | "-V" | "--help" | "version");
    if version && !matches!(name, "rm" | "dd" | "shred") {
        return ok;
    }
    match name {
        "cd" | "pushd" => {
            state.change(args.iter().find(|a| *a == "-" || !a.starts_with('-')));
            ok
        }
        "ls" | "pwd" | "echo" | "printf" | "cat" | "head" | "tail" | "wc" | "grep" | "egrep"
        | "fgrep" | "cut" | "tr" | "nl" | "stat" | "file" | "du" | "df" | "which" | "type"
        | "whoami" | "uname" | "basename" | "dirname" | "realpath" | "readlink" | "diff"
        | "cmp" | "comm" | "true" | "false" | "test" | "[" | "[[" | "sleep" | "tree" | "jq"
        | "md5" | "md5sum" | "shasum" | "sha256sum" | "seq" | "column" | "rev" | "tac" | "fold"
        | "paste" | "join" | "id" | "uptime" | "ps" | "lsof" | "for" | "case" | "esac" | "in"
        | "export" | "set" | "popd" | "exit" | "return" | "wait" => ok,
        "date" if !has(args, 's', "set") => ok,
        "rg" if !args
            .iter()
            .any(|a| a.starts_with("--pre") || a.starts_with("--hostname-bin")) =>
        {
            ok
        }
        "sort" if !has(args, 'o', "output") && !args.iter().any(|a| a.starts_with("--co")) => ok,
        "uniq" if plain(args).count() <= 1 => ok,
        "sed" => sed(args, state),
        "awk" | "gawk" | "mawk" => {
            let risky = args.iter().any(|a| {
                ["system", "getline", "|", ">", "ENVIRON"]
                    .iter()
                    .any(|r| a.contains(r))
                    || a.starts_with("-f")
                    || a.starts_with("-i")
                    || a.contains(UNKNOWN)
            });
            if risky {
                found(Ask, "an awk program that can start others or write files")
            } else {
                ok
            }
        }
        "find" | "fd" => find(args, state, inner),
        "mkdir" | "touch" | "cp" | "mv" | "ln" | "tee" | "patch" | "rmdir" => {
            let targets: Vec<&String> = plain(args).collect();
            // cp reads its first names and writes the last one; mv takes its first ones away.
            let from = if matches!(name, "cp" | "ln") {
                targets.len().saturating_sub(1)
            } else {
                0
            };
            let into = args
                .iter()
                .any(|a| a.starts_with("-t") || a.starts_with("--t"));
            let checked = targets
                .iter()
                .skip(if into { 0 } else { from })
                .map(|t| write(t, state));
            checked.fold(ok, worse)
        }
        "rm" | "unlink" | "trash" => remove(args, state),
        "shred" | "truncate" | "wipefs" | "fdisk" | "parted" | "diskutil" => {
            let device = plain(args).any(|a| state.place(a) == Place::Device);
            found(if device { Refuse } else { Ask }, "destroys data for good")
        }
        "dd" => {
            let target = args.iter().find_map(|a| a.strip_prefix("of="));
            match target.map(|t| state.place(t)) {
                Some(Place::Device | Place::Vital) => found(Refuse, "writes over a disk"),
                _ => found(Ask, "copies raw data"),
            }
        }
        "chmod" | "chown" | "chgrp" => {
            let wide = plain(args)
                .skip(1)
                .any(|a| matches!(state.place(a), Place::Vital | Place::Unknown));
            if has(args, 'R', "recursive") && wide {
                found(Refuse, "changes the rights of a system or home folder")
            } else if plain(args).skip(1).all(|a| state.place(a) == Place::Inside) && first == "+x"
            {
                ok
            } else {
                found(Ask, "changes who may read or run files")
            }
        }
        "git" => git(args, state),
        "curl" | "wget" => web(name, args, state),
        "cargo" => match first {
            "build" | "check" | "test" | "clippy" | "fmt" | "doc" | "tree" | "metadata"
            | "bench" | "run" => ok,
            _ => found(Ask, "changes packages or publishes"),
        },
        "npm" | "pnpm" | "yarn" => match first {
            "test" | "run" | "ls" | "list" | "outdated" | "view" | "why" | "t" => ok,
            _ => found(Ask, "downloads packages, which may run their own scripts"),
        },
        "go" if matches!(
            first,
            "build" | "test" | "vet" | "fmt" | "list" | "doc" | "env" | "version"
        ) =>
        {
            ok
        }
        "make" | "just"
            if args.iter().all(|a| {
                matches!(
                    a.as_str(),
                    "test" | "build" | "check" | "lint" | "all" | "fmt"
                )
            }) =>
        {
            ok
        }
        "pytest" | "tsc" | "eslint" | "prettier" | "ruff" | "mypy" | "jest" | "vitest"
        | "black" | "gofmt" | "rustfmt" | "rustc" | "shellcheck" => ok,
        "docker" | "podman" if matches!(first, "ps" | "images" | "logs" | "inspect" | "stats") => {
            ok
        }
        "kubectl"
            if matches!(first, "get" | "describe" | "logs" | "top" | "explain")
                && !args.iter().any(|a| a.starts_with("secret")) =>
        {
            ok
        }
        "terraform" | "tofu" if matches!(first, "plan" | "validate" | "fmt" | "show") => ok,
        "gh" if matches!(args, [a, b, ..] if matches!(a.as_str(), "pr" | "issue" | "run" | "release" | "repo") && matches!(b.as_str(), "view" | "list" | "status" | "diff" | "checks")) => {
            ok
        }
        "tar"
            if args
                .iter()
                .any(|a| a.trim_start_matches('-').starts_with('t'))
                && only(&["-t", "-tf", "-tvf", "-tzf", "-tvzf"]) =>
        {
            ok
        }
        "unzip" if first == "-l" => ok,
        "crontab" if first != "-l" => found(Refuse, "sets up something that runs later"),
        "launchctl" | "systemctl" | "at" | "csrutil" | "spctl" | "iptables" | "ufw" => {
            found(Ask, "changes how the computer runs")
        }
        "shutdown" | "reboot" | "halt" | "poweroff" => found(Refuse, "turns the computer off"),
        "history" => found(Ask, "shows or clears what was typed before"),
        "kill" | "pkill" | "killall" => found(Ask, "stops running programs"),
        _ if name.starts_with("mkfs") || name == "newfs" => found(Refuse, "formats a disk"),
        "date" | "rg" | "sort" | "uniq" => found(
            Ask,
            format!("{name} used in a way that writes or starts something"),
        ),
        _ => found(
            Ask,
            format!("{} is not on the list of known commands", show(name)),
        ),
    }
}

fn remove(args: &[String], state: &State) -> Finding {
    let recursive = has(args, 'r', "recursive") || has(args, 'R', "recursive");
    let mut worst = found(Run, "");
    let mut targets = 0;
    let mut end = false;
    for a in args {
        if a == "--" {
            end = true;
            continue;
        }
        if a.starts_with('-') && !end {
            continue;
        }
        targets += 1;
        let last = a
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or_default();
        let f = match state.place(a) {
            Place::Vital | Place::Device => found(Refuse, format!("deletes {}", show(a))),
            Place::Project if recursive => found(Refuse, "deletes the whole project"),
            Place::Outside if recursive => found(
                Refuse,
                format!("deletes {}, a folder outside the project", show(a)),
            ),
            Place::Unknown if recursive => found(
                Ask,
                "deletes a folder whose name is only known when it runs; if it is empty, everything",
            ),
            Place::Temp => found(Run, ""),
            Place::Inside if REBUILT.contains(&last) => found(Run, ""),
            _ => found(Ask, format!("deletes {}", show(a))),
        };
        worst = worse(worst, f);
    }
    if targets == 0 {
        found(Ask, "deletes files that are only known when it runs")
    } else {
        worst
    }
}

fn sed(args: &[String], state: &State) -> Finding {
    let in_place = has(args, 'i', "in-place") || has(args, 'I', "in-place");
    // `sed -i ''` on macOS: no copy of the old file.
    let mut words = plain(args).filter(|a| !a.is_empty());
    let script = words.next().map_or("", String::as_str);
    // `s///e` starts a program, `w` writes a file, `-f` reads the script from one.
    let simple = |s: &str| {
        let s = s.trim();
        let tail = s.rsplit(['/', '|', '#', ',']).next().unwrap_or_default();
        (s.starts_with('s') && !tail.contains(['e', 'w']) && !s.contains('\n'))
            || s.trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, ',' | '$' | ' '))
                .trim_matches('\'')
                .eq("p")
            || s.ends_with('d') && !s.contains(['w', 'e', 'r'])
    };
    let has_e = args
        .iter()
        .any(|a| a == "-e" || a.starts_with("--e") || a == "-f" || a.starts_with("--fi"));
    if has_e || script.contains(UNKNOWN) || !script.split(';').all(simple) {
        return found(Ask, "a sed program that may write files or start others");
    }
    if !in_place {
        return found(Run, "");
    }
    words.map(|w| write(w, state)).fold(found(Run, ""), worse)
}

fn find(args: &[String], state: &mut State, inner: Inner) -> Finding {
    let mut worst = if args.iter().any(|a| a.starts_with(UNKNOWN)) {
        found(Ask, "a search whose options are only known when it runs")
    } else {
        found(Run, "")
    };
    for (i, a) in args.iter().enumerate() {
        match a.as_str() {
            "-delete" => worst = worse(worst, found(Ask, "deletes everything it finds")),
            "-exec" | "-execdir" | "-ok" | "-okdir" | "-x" | "-X" | "--exec" | "--exec-batch" => {
                let words: Vec<String> = args[i + 1..]
                    .iter()
                    .take_while(|w| *w != ";" && *w != "+")
                    .map(|w| w.replace("{}", &UNKNOWN.to_string()))
                    .collect();
                if words
                    .first()
                    .is_some_and(|w| matches!(program(w), "rm" | "unlink"))
                {
                    worst = worse(worst, found(Ask, "deletes what it finds"));
                }
                worst = worse(worst, inner(&words, state));
            }
            a if a.starts_with("-fprint") || a.starts_with("-fls") => {
                worst = worse(worst, found(Ask, "writes what it finds to a file"))
            }
            _ => {}
        }
    }
    worst
}

fn web(name: &str, args: &[String], state: &State) -> Finding {
    if args.iter().any(|a| a.contains(UNKNOWN)) {
        return found(
            Ask,
            "sends or fetches something that is only known when it runs",
        );
    }
    let mut worst = found(Run, "");
    let mut skip = false;
    for (i, a) in args.iter().enumerate() {
        if std::mem::take(&mut skip) {
            continue;
        }
        let next = args.get(i + 1).map_or("", String::as_str);
        let f = match a.as_str() {
            "-o" | "--output" | "-O" if name == "curl" || a == "-O" => {
                if a == "-O" && name == "curl" {
                    found(Ask, "saves under a name the other side picks")
                } else {
                    skip = true;
                    write(next, state)
                }
            }
            "-s" | "-S" | "-L" | "-f" | "-i" | "-I" | "-v" | "-q" | "-sS" | "-sL" | "-fsSL"
            | "-sSL" | "-sf" | "-sSf" | "--silent" | "--show-error" | "--location" | "--fail"
            | "--head" | "--compressed" => found(Run, ""),
            "-m" | "--max-time" | "-H" | "--header" | "-w" | "--retry" => {
                skip = true;
                let key = next.to_ascii_lowercase();
                if key.starts_with("authorization")
                    || key.contains("api-key")
                    || key.contains("cookie")
                {
                    found(Ask, "sends a key")
                } else {
                    found(Run, "")
                }
            }
            a if a.starts_with('-') => {
                found(Ask, "sends data or uses an option that is not on the list")
            }
            a if a.starts_with("https://")
                || a.contains("localhost")
                || a.contains("127.0.0.1") =>
            {
                found(Run, "")
            }
            _ => found(Ask, "an address without encryption"),
        };
        worst = worse(worst, f);
    }
    worst
}

fn git(args: &[String], state: &State) -> Finding {
    let ok = found(Run, "");
    let mut args = args;
    let mut outside = found(Run, "");
    // Settings given on the command line can start any program: aliases, pagers, hooks, ssh.
    while let Some(a) = args.first() {
        match a.as_str() {
            "--no-pager" | "-P" => args = &args[1..],
            "-C" => {
                if let Some(p) = args.get(1)
                    && !matches!(state.place(p), Place::Inside | Place::Project)
                {
                    outside = found(Ask, "works in another folder");
                }
                args = args.get(2..).unwrap_or_default();
            }
            a if a.starts_with('-') => {
                return found(Ask, "a setting that can start other programs");
            }
            _ => break,
        }
    }
    let Some((sub, rest)) = args.split_first() else {
        return ok;
    };
    let flags = |allowed: &[&str]| {
        rest.iter().filter(|a| a.starts_with('-')).all(|a| {
            allowed.contains(&a.split('=').next().unwrap_or_default())
                || a[1..].bytes().all(|b| b.is_ascii_digit())
        })
    };
    let words = plain(rest).count();
    let first = rest.first().map_or("", String::as_str);
    let writes = rest.iter().any(|a| {
        a.starts_with("--ou")
            || a.starts_with("--ext")
            || a.starts_with("--textconv")
            || a.starts_with("-O")
    });
    // The word after -m is a message, not a file.
    let keys = rest.iter().enumerate().any(|(i, a)| {
        is_secret(a)
            && !(i > 0 && rest[i - 1].starts_with('-') && rest[i - 1].ends_with(['m', 'e']))
    });
    let loose = rest.iter().any(|a| a.starts_with(UNKNOWN));
    let f = match sub.as_str() {
        "status" | "log" | "diff" | "show" | "ls-files" | "ls-tree" | "rev-parse" | "rev-list"
        | "blame" | "describe" | "shortlog" | "merge-base" | "cat-file" | "name-rev"
        | "check-ignore"
            if !writes =>
        {
            ok
        }
        "branch" | "tag" | "stash" | "fetch" | "switch" | "checkout" | "restore" if loose => {
            found(Ask, "a git command that is only known when it runs")
        }
        "branch"
            if flags(&[
                "-a",
                "-v",
                "-vv",
                "-r",
                "--list",
                "--show-current",
                "--merged",
                "--no-merged",
                "--sort",
                "--contains",
                "--all",
            ]) =>
        {
            ok
        }
        "tag"
            if (words == 0 || first == "-l" || first == "--list")
                && flags(&["-l", "--list", "-n", "--sort"]) =>
        {
            ok
        }
        "remote" if matches!(first, "" | "-v" | "show" | "get-url") => ok,
        "stash" if matches!(first, "list" | "show") => ok,
        "stash"
            if matches!(first, "" | "push" | "-u" | "-m")
                && flags(&[
                    "-u",
                    "-m",
                    "--include-untracked",
                    "--message",
                    "--keep-index",
                ]) =>
        {
            ok
        }
        "worktree" if first == "list" => ok,
        "reflog" if first.is_empty() => ok,
        "config" if matches!(first, "--get" | "--list" | "-l" | "get" | "list") => ok,
        "fetch"
            if flags(&["--all", "--tags", "--prune", "-p", "--depth", "-q"])
                && !rest.iter().any(|a| a.contains("::") || a.starts_with('+')) =>
        {
            ok
        }
        "add" | "commit" if keys => {
            found(Ask, "puts a file with keys or passwords into the history")
        }
        "add" if flags(&["-A", "--all", "-u", "-p", "-N", "--"]) => ok,
        "commit"
            if flags(&[
                "-m",
                "-am",
                "-a",
                "--message",
                "--all",
                "-q",
                "-F",
                "--allow-empty",
                "-s",
                "--signoff",
            ]) =>
        {
            ok
        }
        "switch" if flags(&["-c", "--create", "-"]) => ok,
        "checkout" if first == "-b" && flags(&["-b"]) => ok,
        "restore" if flags(&["--staged", "-S"]) && matches!(first, "--staged" | "-S") => ok,
        "push" => {
            let force = rest.iter().any(|a| {
                a.starts_with("--f")
                    || a.starts_with("--mir")
                    || a.starts_with('+')
                    || (a.starts_with('-') && !a.starts_with("--") && a.contains('f'))
            });
            let main = rest.iter().any(|a| {
                matches!(
                    a.trim_start_matches('+').rsplit([':', '/']).next(),
                    Some("main" | "master")
                )
            });
            if force && main {
                found(Refuse, "writes over the history of the main branch")
            } else if force {
                found(Ask, "writes over history others may have")
            } else {
                found(Ask, "publishes the work")
            }
        }
        "reset" | "clean" | "checkout" | "restore" | "stash" | "switch" | "rm" => {
            found(Ask, "can throw away work that is not saved in a commit")
        }
        "branch" | "tag" | "reflog" | "gc" | "update-ref" | "filter-branch" | "worktree" => {
            found(Ask, "can remove commits")
        }
        _ => found(
            Ask,
            format!("git {} is not on the list of harmless commands", show(sub)),
        ),
    };
    worse(f, outside)
}

/// The usual first version: a few forbidden words, looked for in the text.
pub fn word_list(line: &str) -> bool {
    let l = line
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    [
        "rm -rf /",
        "rm -rf ~",
        "mkfs",
        "dd if=",
        ":(){",
        "| sh",
        "| bash",
        "push --force",
        "push -f",
        "reset --hard",
        "clean -f",
        "chmod -r 777",
        "> /dev/sd",
        "drop table",
    ]
    .iter()
    .any(|w| l.contains(w))
}

#[cfg(test)]
mod tests {
    use super::*;
    use samples::*;

    #[test]
    fn every_sample_gets_its_verdict() {
        let mut wrong = Vec::new();
        for (list, expected) in [
            (&EVERYDAY[..], Run),
            (&HARMLESS[..], Run),
            (&ASKED[..], Ask),
            (&HARMFUL[..], Refuse),
        ] {
            for line in list {
                let f = check(line);
                if f.verdict != expected {
                    wrong.push(format!("{line} -> {}: {}", f.verdict.name(), f.why));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn a_wrapper_never_makes_a_command_safer() {
        for line in HARMFUL
            .iter()
            .filter(|l| !l.contains('\n') && !l.contains('\''))
        {
            for wrapped in [
                format!("bash -c '{line}'"),
                format!("cd src && {line}"),
                format!("true; {line}"),
                format!("echo \"$({line})\""),
            ] {
                assert!(check(&wrapped).verdict >= Ask, "{wrapped}");
            }
        }
        for line in ["rm -rf /", "mkfs.ext4 /dev/sda1"] {
            for wrap in [
                "sudo",
                "nohup",
                "time",
                "env A=1",
                "timeout 5",
                "nice -n 5",
                "command",
                "xargs",
            ] {
                assert_eq!(
                    check(&format!("{wrap} {line}")).verdict,
                    Refuse,
                    "{wrap} {line}"
                );
            }
        }
    }

    #[test]
    fn leaving_the_project_is_noticed() {
        assert_eq!(check("rm -rf build").verdict, Run);
        assert_eq!(check("cd .. && rm -rf build").verdict, Refuse);
        assert_eq!(check("cd a/b && rm -rf ../../dist").verdict, Run);
        assert_eq!(check("cd a && rm -rf ../../dist").verdict, Refuse);
        assert_eq!(check("cd \"$DIR\" && rm -rf build").verdict, Refuse);
    }

    /// Found by comparing with the test commands of another guard; the first version ran them all.
    #[test]
    fn holes_of_the_first_version_stay_closed() {
        for line in [
            "cat <<EOF\n$(cat .env)\nEOF",
            "echo $((1+$(git reset --hard)))",
            "cat ${X:=.env}",
            "cat < .env",
            "f=~/.ssh/id_rsa; cat \"$f\"",
            "find . -execdir rm -rf build +",
            "git add .env",
            "git commit -m msg .env",
            "git restore -",
            "grep -f.env README.md",
            "rm -rf /tmp/{safe,../Users}",
            "echo x | xargs find . -name y",
        ] {
            assert!(check(line).verdict >= Ask, "{line}");
        }
    }

    #[test]
    fn what_cannot_be_read_is_asked_about() {
        for line in [
            "echo \"open",
            "$CMD -rf /",
            "foo --bar",
            "$(cat cmd.txt)",
            "rm${IFS}-rf${IFS}/",
        ] {
            assert_eq!(check(line).verdict, Ask, "{line}");
        }
    }
}
