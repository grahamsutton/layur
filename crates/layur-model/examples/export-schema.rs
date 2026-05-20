//! Prints the canonical JSON Schema for [`layur_model::Template`] to stdout.
//!
//! Re-run after editing the model:
//!
//! ```sh
//! cargo run -p layur-model --example export-schema > schemas/template.schema.json
//! ```
//!
//! CI fails if the committed schema drifts from the current one — drift is a
//! deliberate action (bump the schema version).

fn main() {
    let schema = layur_model::schema::template_schema();
    let pretty =
        serde_json::to_string_pretty(&schema).expect("schemars output is always serializable");
    println!("{pretty}");
}
