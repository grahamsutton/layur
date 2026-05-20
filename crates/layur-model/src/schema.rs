//! JSON Schema generation for [`crate::Template`].
//!
//! The schema is regenerated and checked in to `schemas/template.schema.json`
//! by the `schema-export` integration test. Drift = failing CI = a deliberate
//! action to bump the schema version.

use crate::Template;

/// Produce the canonical JSON Schema document for [`Template`].
pub fn template_schema() -> serde_json::Value {
    let schema = schemars::schema_for!(Template);
    serde_json::to_value(schema).expect("schemars output is always serializable")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_includes_root_definition() {
        let schema = template_schema();
        let title = schema
            .pointer("/title")
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        assert_eq!(title, "Template");
    }

    #[test]
    fn schema_is_deterministic() {
        let a = serde_json::to_vec(&template_schema()).unwrap();
        let b = serde_json::to_vec(&template_schema()).unwrap();
        assert_eq!(a, b);
    }
}
