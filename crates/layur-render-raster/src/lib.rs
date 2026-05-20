//! layur-render-raster — CPU rasterizer (tiny-skia → PNG).
//!
//! Phase 0 scaffold. Real raster output lands in Phase 1.

use layur_model::Document;

pub fn render_to_png(_doc: &Document) -> Result<Vec<u8>, RenderError> {
    Err(RenderError::NotImplemented)
}

#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    #[error("raster output not yet implemented (Phase 1)")]
    NotImplemented,
}
