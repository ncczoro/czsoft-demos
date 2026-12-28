//! What every demo binary needs: flags, aligned tables, and a clear exit when no model is set up.

use crate::llm::{self, Error, Llm};

/// Command-line arguments: `--flag`, `--name value` and positional words.
pub struct Args {
    items: Vec<String>,
}

impl Args {
    pub fn parse() -> Self {
        Args {
            items: std::env::args().skip(1).collect(),
        }
    }

    pub fn from(items: &[&str]) -> Self {
        Args {
            items: items.iter().map(|s| s.to_string()).collect(),
        }
    }

    pub fn flag(&self, name: &str) -> bool {
        self.items.iter().any(|i| i == name)
    }

    pub fn value(&self, name: &str) -> Option<String> {
        self.items
            .iter()
            .position(|i| i == name)
            .and_then(|p| self.items.get(p + 1))
            .cloned()
    }

    /// Words that are not flags or flag values.
    pub fn positional(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut skip = false;
        for item in &self.items {
            if skip {
                skip = false;
                continue;
            }
            if item.starts_with("--") {
                skip = !matches!(item.as_str(), "--eval" | "--all" | "--json" | "--verbose");
                continue;
            }
            out.push(item.clone());
        }
        out
    }
}

/// A model from the environment, or a helpful message and exit code 2.
pub fn model_or_exit() -> Box<dyn Llm> {
    match llm::from_env() {
        Ok(model) => {
            eprintln!("Model: {}", model.label());
            model
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    }
}

/// Print an error from a model call and exit with code 1, or with 2 and the help if there is no model.
pub fn fail(e: Error) -> ! {
    if let Error::NoModel(help) = &e {
        eprintln!("{help}");
        std::process::exit(2);
    }
    eprintln!("Error: {e}");
    std::process::exit(1);
}

/// Text table with columns padded to the widest cell.
pub fn table(headers: &[&str], rows: &[Vec<String>]) -> String {
    let mut widths: Vec<usize> = headers.iter().map(|h| h.chars().count()).collect();
    for row in rows {
        for (i, cell) in row.iter().enumerate() {
            if i < widths.len() {
                widths[i] = widths[i].max(cell.chars().count());
            }
        }
    }
    let line = |cells: Vec<&str>| {
        cells
            .iter()
            .enumerate()
            .map(|(i, c)| {
                format!(
                    "{c}{}",
                    " ".repeat(widths[i].saturating_sub(c.chars().count()))
                )
            })
            .collect::<Vec<_>>()
            .join("  ")
            .trim_end()
            .to_string()
    };
    let mut out = vec![line(headers.to_vec())];
    out.push(
        widths
            .iter()
            .map(|w| "-".repeat(*w))
            .collect::<Vec<_>>()
            .join("  "),
    );
    for row in rows {
        out.push(line(row.iter().map(String::as_str).collect()));
    }
    out.join("\n")
}

pub fn percent(x: f64) -> String {
    format!("{:.1}%", x * 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_flags_and_values() {
        let args = Args::from(&["--eval", "--model", "x", "file.txt"]);
        assert!(args.flag("--eval"));
        assert_eq!(args.value("--model").as_deref(), Some("x"));
        assert_eq!(args.positional(), vec!["file.txt"]);
    }

    #[test]
    fn aligns_tables() {
        let t = table(&["a", "bb"], &[vec!["ccc".into(), "d".into()]]);
        assert_eq!(t, "a    bb\n---  --\nccc  d");
    }
}
