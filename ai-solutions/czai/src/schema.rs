//! A small JSON-schema check for model output.
//!
//! Claude's structured outputs already guarantee the shape; local models are less strict. Either
//! way the demos check again, because code must not act on an answer it has not read. Supported:
//! `type` (one or a list), `properties`, `required`, `additionalProperties: false`, `items`, `enum`,
//! `anyOf`.

use serde_json::Value;

pub fn validate(schema: &Value, value: &Value) -> Result<(), String> {
    check(schema, value, "$")
}

fn check(schema: &Value, value: &Value, path: &str) -> Result<(), String> {
    if let Some(options) = schema["anyOf"].as_array() {
        if options
            .iter()
            .any(|option| check(option, value, path).is_ok())
        {
            return Ok(());
        }
        return Err(format!("{path}: matches none of the allowed shapes"));
    }
    if let Some(types) = schema.get("type") {
        let allowed: Vec<&str> = match types {
            Value::String(t) => vec![t.as_str()],
            Value::Array(ts) => ts.iter().filter_map(Value::as_str).collect(),
            _ => vec![],
        };
        if !allowed.is_empty() && !allowed.iter().any(|t| type_matches(t, value)) {
            return Err(format!(
                "{path}: expected {}, got {}",
                allowed.join(" or "),
                kind(value)
            ));
        }
    }
    if let Some(options) = schema["enum"].as_array()
        && !options.contains(value)
    {
        return Err(format!(
            "{path}: {value} is not one of {}",
            Value::Array(options.clone())
        ));
    }
    if let Value::Object(map) = value {
        let properties = schema["properties"].as_object();
        for name in schema["required"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            if !map.contains_key(name) {
                return Err(format!("{path}: missing \"{name}\""));
            }
        }
        for (key, item) in map {
            match properties.and_then(|p| p.get(key)) {
                Some(sub) => check(sub, item, &format!("{path}.{key}"))?,
                None if schema["additionalProperties"] == Value::Bool(false) => {
                    return Err(format!("{path}: unexpected \"{key}\""));
                }
                None => {}
            }
        }
    }
    if let (Value::Array(items), Some(item_schema)) = (value, schema.get("items")) {
        for (i, item) in items.iter().enumerate() {
            check(item_schema, item, &format!("{path}[{i}]"))?;
        }
    }
    Ok(())
}

fn type_matches(t: &str, value: &Value) -> bool {
    match t {
        "object" => value.is_object(),
        "array" => value.is_array(),
        "string" => value.is_string(),
        "boolean" => value.is_boolean(),
        "null" => value.is_null(),
        "number" => value.is_number(),
        "integer" => {
            value.is_i64() || value.is_u64() || value.as_f64().is_some_and(|f| f.fract() == 0.0)
        }
        _ => false,
    }
}

fn kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn schema() -> Value {
        json!({
            "type": "object",
            "properties": {
                "lines": {"type": "array", "items": {
                    "type": "object",
                    "properties": {"sku": {"type": "string"}, "qty": {"type": "integer"}, "unit": {"enum": ["box", "bottle"]}},
                    "required": ["sku", "qty", "unit"],
                    "additionalProperties": false
                }},
                "note": {"type": ["string", "null"]}
            },
            "required": ["lines", "note"],
            "additionalProperties": false
        })
    }

    #[test]
    fn accepts_a_matching_value() {
        let value = json!({"lines": [{"sku": "A", "qty": 2, "unit": "box"}], "note": null});
        assert!(validate(&schema(), &value).is_ok());
    }

    #[test]
    fn names_the_path_of_the_problem() {
        let value = json!({"lines": [{"sku": "A", "qty": 2.5, "unit": "box"}], "note": null});
        assert_eq!(
            validate(&schema(), &value).unwrap_err(),
            "$.lines[0].qty: expected integer, got number"
        );
        let value = json!({"lines": [{"sku": "A", "qty": 2, "unit": "crate"}], "note": "x"});
        assert!(
            validate(&schema(), &value)
                .unwrap_err()
                .contains("not one of")
        );
        let value = json!({"lines": [], "note": "x", "extra": 1});
        assert_eq!(
            validate(&schema(), &value).unwrap_err(),
            "$: unexpected \"extra\""
        );
        let value = json!({"lines": []});
        assert_eq!(
            validate(&schema(), &value).unwrap_err(),
            "$: missing \"note\""
        );
    }
}
