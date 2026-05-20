//! layur-compose — the composition engine.
//!
//! Phase 0 scaffold. Composes the document AST and a data record into a
//! laid-out scene graph (kurbo paths + peniko paints). Real composition
//! lands in Phase 1.

use layur_model::{Document, Template};

/// Bind a single data record to a compiled template, producing a laid-out
/// document ready for rendering.
///
/// Phase 1 will fully implement this. For now we return a stub `Document`
/// that mirrors the template's pages — enough to drive the API shape.
pub fn compose(template: &Template, _record: &serde_json::Value) -> Result<Document, ComposeError> {
    Ok(Document::from_template(template))
}

#[derive(Debug, thiserror::Error)]
pub enum ComposeError {
    #[error("expression evaluation failed: {0}")]
    ExprEval(String),

    #[error("frame layout overflow at frame `{frame_id}` on page {page_index}")]
    Overflow { frame_id: String, page_index: usize },
}
