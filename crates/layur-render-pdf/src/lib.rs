//! layur-render-pdf — PDF emitter (pdf-writer → PDF; PDF/X-4 in Phase 3).
//!
//! Phase 0 scaffold. Real PDF output lands in Phase 1; PDF/X-4 conformance
//! in Phase 3.

use layur_model::Document;

pub fn render_to_pdf(_doc: &Document) -> Result<Vec<u8>, RenderError> {
    Err(RenderError::NotImplemented)
}

#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    #[error("PDF output not yet implemented (Phase 1)")]
    NotImplemented,
}
