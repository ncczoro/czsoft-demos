//! Text embeddings from a local model, for search by meaning and across languages.
//!
//! [`OllamaEmbed`] calls Ollama's `/api/embed` with bge-m3, an open model trained on about 100
//! languages. Claude has no embeddings endpoint, so this part always runs locally. Tests use
//! [`Table`], a fixed list of vectors.

use crate::llm::Error;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::ErrorKind;
use std::time::Duration;

pub const DEFAULT_EMBED_MODEL: &str = "bge-m3";

/// What to print when no Ollama answers or the embedding model is not installed.
pub const SETUP_HELP: &str = "This demo needs an embedding model on this computer: install Ollama
(https://ollama.com), start it, and run `ollama pull bge-m3` (about 1.2 GB).
Claude has no embeddings endpoint, so a key does not help here.
The tests (`cargo test`) need no model.";

/// Turns texts into vectors of unit length, so a dot product is the cosine similarity.
pub trait Embedder {
    fn embed(&self, texts: &[&str]) -> Result<Vec<Vec<f64>>, Error>;
    fn label(&self) -> String;
}

/// A local embedding model through Ollama.
pub struct OllamaEmbed {
    host: String,
    model: String,
    agent: ureq::Agent,
}

impl OllamaEmbed {
    /// `OLLAMA_HOST` (default `http://127.0.0.1:11434`) and `CZAI_EMBED_MODEL` (default bge-m3).
    pub fn from_env() -> Self {
        let mut host =
            std::env::var("OLLAMA_HOST").unwrap_or_else(|_| "http://127.0.0.1:11434".into());
        if !host.starts_with("http") {
            host = format!("http://{host}");
        }
        OllamaEmbed {
            host,
            model: std::env::var("CZAI_EMBED_MODEL").unwrap_or_else(|_| DEFAULT_EMBED_MODEL.into()),
            agent: ureq::Agent::config_builder()
                .timeout_global(Some(Duration::from_secs(300)))
                .http_status_as_error(false)
                .build()
                .into(),
        }
    }
}

impl Embedder for OllamaEmbed {
    fn embed(&self, texts: &[&str]) -> Result<Vec<Vec<f64>>, Error> {
        let mut response = self
            .agent
            .post(&format!("{}/api/embed", self.host))
            .send_json(json!({"model": self.model, "input": texts}))
            .map_err(|e| match &e {
                ureq::Error::Io(io) if io.kind() == ErrorKind::ConnectionRefused => {
                    Error::NoModel(format!("{SETUP_HELP}\n(Nothing answers at {}.)", self.host))
                }
                _ => Error::Network(e.to_string()),
            })?;
        let status = response.status().as_u16();
        let body = response
            .body_mut()
            .read_to_string()
            .map_err(|e| Error::Network(e.to_string()))?;
        if status == 404 {
            return Err(Error::NoModel(format!(
                "{SETUP_HELP}\n(Ollama answers, but has no model {}.)",
                self.model
            )));
        }
        if status != 200 {
            return Err(Error::Http(status, body.chars().take(160).collect()));
        }
        let value: Value =
            serde_json::from_str(&body).map_err(|e| Error::BadResponse(e.to_string()))?;
        let vectors = parse(&value)?;
        if vectors.len() != texts.len() {
            return Err(Error::BadResponse(format!(
                "{} vectors for {} texts",
                vectors.len(),
                texts.len()
            )));
        }
        Ok(vectors)
    }

    fn label(&self) -> String {
        format!("{} (Ollama, local)", self.model)
    }
}

fn parse(value: &Value) -> Result<Vec<Vec<f64>>, Error> {
    value["embeddings"]
        .as_array()
        .ok_or_else(|| Error::BadResponse("no embeddings".into()))?
        .iter()
        .map(|row| {
            let v: Vec<f64> = row
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_f64)
                .collect();
            if v.is_empty() {
                Err(Error::BadResponse("an empty embedding".into()))
            } else {
                Ok(normalize(v))
            }
        })
        .collect()
}

pub fn normalize(mut v: Vec<f64>) -> Vec<f64> {
    let norm = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    if norm > 0.0 {
        v.iter_mut().for_each(|x| *x /= norm);
    }
    v
}

/// Cosine similarity of two unit-length vectors.
pub fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Fixed vectors for tests: a text that is not in the table is an error.
#[derive(Default)]
pub struct Table(HashMap<String, Vec<f64>>);

impl Table {
    pub fn with(mut self, text: &str, vector: &[f64]) -> Self {
        self.0.insert(text.into(), normalize(vector.to_vec()));
        self
    }
}

impl Embedder for Table {
    fn embed(&self, texts: &[&str]) -> Result<Vec<Vec<f64>>, Error> {
        texts
            .iter()
            .map(|t| {
                self.0
                    .get(*t)
                    .cloned()
                    .ok_or_else(|| Error::BadResponse(format!("no test vector for {t:?}")))
            })
            .collect()
    }

    fn label(&self) -> String {
        "fixed vectors (tests)".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors_are_normalised_and_compared() {
        let table = Table::default()
            .with("a", &[3.0, 4.0])
            .with("b", &[4.0, -3.0]);
        let v = table.embed(&["a", "b", "a"]).unwrap();
        assert!((dot(&v[0], &v[2]) - 1.0).abs() < 1e-12);
        assert!(dot(&v[0], &v[1]).abs() < 1e-12);
        assert!(table.embed(&["c"]).is_err());
    }

    #[test]
    fn says_how_to_get_a_model_when_nothing_answers() {
        let nobody = OllamaEmbed {
            host: "http://127.0.0.1:1".into(),
            ..OllamaEmbed::from_env()
        };
        let e = nobody.embed(&["a"]).unwrap_err();
        assert!(matches!(e, Error::NoModel(_)), "{e}");
        assert!(e.to_string().contains("ollama pull bge-m3"));
    }

    #[test]
    fn reads_an_ollama_answer() {
        let v = parse(&json!({"embeddings": [[0.0, 2.0], [1.0, 0.0]]})).unwrap();
        assert_eq!(v, vec![vec![0.0, 1.0], vec![1.0, 0.0]]);
        assert!(parse(&json!({"error": "model not found"})).is_err());
        assert!(parse(&json!({"embeddings": [[]]})).is_err());
    }
}
