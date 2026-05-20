//! layur-engine — public facade for the layur engine.
//!
//! Other crates and the CLI / server / WASM bindings should depend on this
//! crate rather than reaching into internal crates directly. This keeps the
//! public API surface intentional and lets internal crates refactor freely.
//!
//! Every entry point in `layur-engine` is gated on a verified
//! [`layur_license::ActiveLicense`] handle, ensuring the license check is
//! load-bearing from day one rather than something we retrofit later.

pub use layur_compose as compose;
pub use layur_data as data;
pub use layur_expr as expr;
pub use layur_license as license;
pub use layur_model as model;
pub use layur_render_pdf as render_pdf;
pub use layur_render_raster as render_raster;
pub use layur_text as text;

use layur_license::ActiveLicense;
use layur_model::{Document, Template};

/// Compose and render a template against a single record to a PDF.
///
/// Phase 1 will return real PDF bytes. For now this returns a
/// [`render_pdf::RenderError::NotImplemented`] so call sites can be wired up
/// against the eventual API.
pub fn render_pdf_for_record(
    license: &ActiveLicense,
    template: &Template,
    record: &serde_json::Value,
) -> Result<Vec<u8>, EngineError> {
    license.require_feature("core")?;
    let doc = compose::compose(template, record).map_err(EngineError::Compose)?;
    let bytes = render_pdf::render_to_pdf(&doc).map_err(EngineError::RenderPdf)?;
    Ok(bytes)
}

/// Compose and render a template against a single record to a PNG.
pub fn render_png_for_record(
    license: &ActiveLicense,
    template: &Template,
    record: &serde_json::Value,
) -> Result<Vec<u8>, EngineError> {
    license.require_feature("core")?;
    let doc = compose::compose(template, record).map_err(EngineError::Compose)?;
    let bytes = render_raster::render_to_png(&doc).map_err(EngineError::RenderRaster)?;
    Ok(bytes)
}

/// Compose a template against a single record without rendering — useful for
/// diagnostics and the `layur` CLI's `compile` subcommand.
pub fn compose_only(
    license: &ActiveLicense,
    template: &Template,
    record: &serde_json::Value,
) -> Result<Document, EngineError> {
    license.require_feature("core")?;
    compose::compose(template, record).map_err(EngineError::Compose)
}

#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("license: {0}")]
    License(#[from] layur_license::LicenseError),

    #[error("compose: {0}")]
    Compose(layur_compose::ComposeError),

    #[error("render PDF: {0}")]
    RenderPdf(layur_render_pdf::RenderError),

    #[error("render raster: {0}")]
    RenderRaster(layur_render_raster::RenderError),
}
