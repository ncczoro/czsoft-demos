//! Shared core for the CZsoft AI solution demos.
//!
//! Every demo follows the same rule: **the model proposes, code decides**. This crate gives the
//! demos what they share:
//!
//! - [`llm`]: one small interface to Claude (Messages API over HTTP) and to a local model through
//!   Ollama, plus a scripted model so tests run offline;
//! - [`schema`]: checks that model output matches the JSON schema the demo asked for;
//! - [`agent`]: a tool-calling loop where code runs and checks every tool call;
//! - [`text`], [`search`], [`ml`], [`stats`], [`date`]: the classical pieces (Vietnamese text
//!   folding, BM25, TF-IDF, Naive Bayes, logistic regression, k-means, metrics) in plain Rust;
//! - [`cli`]: argument parsing and tables for the demo binaries.

pub mod agent;
pub mod cli;
pub mod date;
pub mod llm;
pub mod ml;
pub mod schema;
pub mod search;
pub mod stats;
pub mod text;

pub use llm::{Llm, Request};
