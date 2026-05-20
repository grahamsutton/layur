//! layur-expr — the data-binding expression DSL.
//!
//! We use **CEL** ([Common Expression Language]) under the hood via
//! [`cel-interpreter`]. CEL is a real spec — typed, sandboxed, statically
//! analyzable — designed for short pure expressions exactly like our
//! binding language needs. Adopting it instead of inventing one gives us:
//!
//! - A well-known mental model for users.
//! - Cheap field-reference analysis (we can determine which record fields
//!   a template reads, which powers Studio autocomplete and offline
//!   schema validation).
//! - No Turing-completeness — perfect for VDP bindings.
//!
//! [Common Expression Language]: https://github.com/google/cel-spec
//! [`cel-interpreter`]: https://crates.io/crates/cel-interpreter

use std::collections::HashMap;

use cel_interpreter::{Context, Program, Value};
use serde::Serialize;
use thiserror::Error;

/// A compiled expression. Cheap to clone (uses `Arc` internally); safe to
/// evaluate many times against different records.
#[derive(Debug, Clone)]
pub struct CompiledExpr {
    program: std::sync::Arc<Program>,
    expr: String,
}

impl CompiledExpr {
    /// Compile a source string into a reusable expression.
    pub fn compile(source: impl Into<String>) -> Result<Self, ExprError> {
        let expr = source.into();
        let program = Program::compile(&expr).map_err(|e| ExprError::Parse {
            expr: expr.clone(),
            message: e.to_string(),
        })?;
        Ok(Self {
            program: std::sync::Arc::new(program),
            expr,
        })
    }

    /// Evaluate the expression against a record, returning its result.
    pub fn evaluate(&self, record: &serde_json::Value) -> Result<Value, ExprError> {
        let mut ctx = Context::default();
        ctx.add_variable("record", record_to_cel(record))
            .map_err(|e| ExprError::Eval {
                expr: self.expr.clone(),
                message: e.to_string(),
            })?;
        self.program.execute(&ctx).map_err(|e| ExprError::Eval {
            expr: self.expr.clone(),
            message: e.to_string(),
        })
    }

    /// Evaluate and coerce the result to a string. Useful for text bindings.
    pub fn evaluate_string(&self, record: &serde_json::Value) -> Result<String, ExprError> {
        let v = self.evaluate(record)?;
        Ok(cel_value_to_string(&v))
    }

    pub fn source(&self) -> &str {
        &self.expr
    }
}

/// An evaluation environment for a batch of records — for downstream crates
/// to hold onto a single context with shared variables (currently just the
/// record itself; Phase 1 expands this with `job` metadata, locale, etc.).
#[derive(Debug, Default, Serialize)]
pub struct Environment {
    pub vars: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Error)]
pub enum ExprError {
    #[error("failed to parse expression `{expr}`: {message}")]
    Parse { expr: String, message: String },

    #[error("failed to evaluate expression `{expr}`: {message}")]
    Eval { expr: String, message: String },
}

fn record_to_cel(value: &serde_json::Value) -> Value {
    match value {
        serde_json::Value::Null => Value::Null,
        serde_json::Value::Bool(b) => Value::Bool(*b),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Value::Int(i)
            } else if let Some(u) = n.as_u64() {
                Value::UInt(u)
            } else {
                Value::Float(n.as_f64().unwrap_or_default())
            }
        }
        serde_json::Value::String(s) => Value::String(s.clone().into()),
        serde_json::Value::Array(arr) => {
            Value::List(arr.iter().map(record_to_cel).collect::<Vec<_>>().into())
        }
        serde_json::Value::Object(obj) => {
            let map: HashMap<cel_interpreter::objects::Key, Value> = obj
                .iter()
                .map(|(k, v)| (k.clone().into(), record_to_cel(v)))
                .collect();
            Value::Map(map.into())
        }
    }
}

fn cel_value_to_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.as_str().to_string(),
        Value::Null => String::new(),
        Value::Bool(b) => b.to_string(),
        Value::Int(n) => n.to_string(),
        Value::UInt(n) => n.to_string(),
        Value::Float(n) => n.to_string(),
        other => format!("{other:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn evaluates_string_field() {
        let expr = CompiledExpr::compile("record.first_name").unwrap();
        let out = expr
            .evaluate_string(&json!({ "first_name": "Ada" }))
            .unwrap();
        assert_eq!(out, "Ada");
    }

    #[test]
    fn evaluates_conditional() {
        let expr = CompiledExpr::compile("record.eligible ? 'PRIORITY' : 'STANDARD'").unwrap();
        assert_eq!(
            expr.evaluate_string(&json!({ "eligible": true })).unwrap(),
            "PRIORITY"
        );
        assert_eq!(
            expr.evaluate_string(&json!({ "eligible": false })).unwrap(),
            "STANDARD"
        );
    }

    #[test]
    fn parse_error_is_reported_with_source() {
        let err = CompiledExpr::compile("???").unwrap_err();
        assert!(matches!(err, ExprError::Parse { .. }));
    }

    #[test]
    fn missing_field_is_an_eval_error() {
        let expr = CompiledExpr::compile("record.missing_field").unwrap();
        let err = expr.evaluate(&json!({})).unwrap_err();
        assert!(matches!(err, ExprError::Eval { .. }));
    }
}
