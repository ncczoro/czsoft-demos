//! A tool-calling loop where code stays in charge.
//!
//! The model chooses a tool and its input. Before anything runs, the input is checked against the
//! tool's schema; then the demo's handler decides whether the call is allowed and what it returns.
//! Every call, allowed or not, is kept in [`Step`]s for the audit log.

use crate::llm::{Effort, Error, Llm, Request, Tool};
use crate::schema;
use serde_json::{Value, json};

/// What a tool call returned to the model.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    pub content: String,
    pub is_error: bool,
}

impl Outcome {
    pub fn ok(content: impl Into<String>) -> Self {
        Outcome {
            content: content.into(),
            is_error: false,
        }
    }

    pub fn error(content: impl Into<String>) -> Self {
        Outcome {
            content: content.into(),
            is_error: true,
        }
    }
}

/// One tool call and what happened to it.
#[derive(Clone, Debug)]
pub struct Step {
    pub tool: String,
    pub input: Value,
    pub outcome: Outcome,
}

/// How a turn ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// The model answered in text.
    Answered,
    /// The step limit was reached before the model finished.
    StepLimit,
}

#[derive(Clone, Debug)]
pub struct Turn {
    pub reply: String,
    pub steps: Vec<Step>,
    pub end: End,
}

/// A conversation with tools. Keep it to send several user messages in a row.
pub struct Agent {
    pub system: String,
    pub tools: Vec<Tool>,
    pub messages: Vec<Value>,
    pub max_steps: usize,
    pub effort: Effort,
}

impl Agent {
    pub fn new(system: impl Into<String>, tools: Vec<Tool>) -> Self {
        Agent {
            system: system.into(),
            tools,
            messages: Vec::new(),
            max_steps: 8,
            effort: Effort::Medium,
        }
    }

    /// Send one user message and run tools until the model answers in text.
    pub fn send(
        &mut self,
        llm: &dyn Llm,
        user: &str,
        handler: &mut dyn FnMut(&str, &Value) -> Outcome,
    ) -> Result<Turn, Error> {
        self.messages
            .push(json!({"role": "user", "content": [{"type": "text", "text": user}]}));
        let mut steps = Vec::new();
        loop {
            let request = Request {
                system: self.system.clone(),
                messages: self.messages.clone(),
                tools: self.tools.clone(),
                schema: None,
                effort: self.effort,
                max_tokens: 16_000,
            };
            let response = llm.complete(&request)?;
            self.messages
                .push(json!({"role": "assistant", "content": response.raw_content}));
            let calls = response.tool_calls();
            if calls.is_empty() {
                return Ok(Turn {
                    reply: response.text().trim().to_string(),
                    steps,
                    end: End::Answered,
                });
            }
            if steps.len() >= self.max_steps {
                // Close the open tool calls so the conversation stays valid, then stop.
                let results: Vec<Value> = calls
                    .iter()
                    .map(|(id, _, _)| json!({"type": "tool_result", "tool_use_id": id, "content": "Step limit reached.", "is_error": true}))
                    .collect();
                self.messages
                    .push(json!({"role": "user", "content": results}));
                return Ok(Turn {
                    reply: String::new(),
                    steps,
                    end: End::StepLimit,
                });
            }
            let mut results = Vec::new();
            for (id, name, input) in calls {
                let outcome = match self.tools.iter().find(|t| t.name == name) {
                    None => Outcome::error(format!("There is no tool called {name}.")),
                    Some(tool) => match schema::validate(&tool.input_schema, &input) {
                        Err(problem) => Outcome::error(format!("Invalid input: {problem}")),
                        Ok(()) => handler(&name, &input),
                    },
                };
                results.push(json!({"type": "tool_result", "tool_use_id": id, "content": outcome.content, "is_error": outcome.is_error}));
                steps.push(Step {
                    tool: name,
                    input,
                    outcome,
                });
            }
            self.messages
                .push(json!({"role": "user", "content": results}));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::Scripted;

    fn tools() -> Vec<Tool> {
        vec![Tool::new(
            "stock",
            "Units in stock for a SKU",
            json!({"type": "object", "properties": {"sku": {"type": "string"}}, "required": ["sku"], "additionalProperties": false}),
        )]
    }

    #[test]
    fn runs_tools_until_the_model_answers() {
        let llm = Scripted::new()
            .tool("stock", json!({"sku": "A1"}))
            .text("There are 12.");
        let mut agent = Agent::new("sys", tools());
        let turn = agent
            .send(&llm, "How many A1?", &mut |_, input| {
                Outcome::ok(format!("{} has 12", input["sku"]))
            })
            .unwrap();
        assert_eq!(turn.reply, "There are 12.");
        assert_eq!(turn.steps.len(), 1);
        assert!(llm.requests()[1].user_text().contains("has 12"));
    }

    #[test]
    fn bad_input_and_unknown_tools_never_reach_the_handler() {
        let llm = Scripted::new()
            .tool("stock", json!({"sku": 5}))
            .tool("delete_all", json!({}))
            .text("Sorry.");
        let mut agent = Agent::new("sys", tools());
        let mut calls = 0;
        let turn = agent
            .send(&llm, "go", &mut |_, _| {
                calls += 1;
                Outcome::ok("ran")
            })
            .unwrap();
        assert_eq!(calls, 0);
        assert!(turn.steps.iter().all(|s| s.outcome.is_error));
    }

    #[test]
    fn stops_at_the_step_limit() {
        let mut llm = Scripted::new();
        for _ in 0..5 {
            llm = llm.tool("stock", json!({"sku": "A"}));
        }
        let mut agent = Agent::new("sys", tools());
        agent.max_steps = 3;
        let turn = agent
            .send(&llm, "loop", &mut |_, _| Outcome::ok("1"))
            .unwrap();
        assert_eq!(turn.end, End::StepLimit);
        assert_eq!(turn.steps.len(), 3);
    }
}
