//! layur-model — document AST and canonical template schema.
//!
//! This crate has zero rendering dependencies. It defines the data shapes
//! that flow through the engine:
//!
//! - [`Template`] — the on-disk authoring artifact, with data bindings.
//! - [`Document`] — the resolved, data-bound, laid-out artifact ready for
//!   rendering. Conceptually `Document = Template + record + layout`.
//!
//! Both serialize to canonically-ordered JSON so two writes of the same
//! value produce byte-identical bytes — load-bearing for our determinism
//! guarantees and for git-friendly template diffs.

pub mod schema;
pub mod template;

pub use template::{
    AssetRef, ColorSpaceConfig, Component, Document, Frame, FrameContent, FrameId, Mm, PageSize,
    PageSpec, ParagraphStyle, Style, StyleId, Template, TemplateId,
};

/// The set of color spaces layur understands.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum ColorSpace {
    /// sRGB IEC 61966-2.1. The default screen working space.
    Srgb,
    /// Display P3 D65. Wide-gamut screen working space.
    DisplayP3,
    /// CMYK with FOGRA51 output intent (PSO Coated v3).
    #[serde(rename = "cmyk:fogra51")]
    CmykFogra51,
    /// CMYK with GRACoL 2013 output intent (US press).
    #[serde(rename = "cmyk:gracol")]
    CmykGracol,
}

#[derive(Debug, thiserror::Error)]
pub enum ModelError {
    #[error("template fails schema validation: {0}")]
    Schema(String),

    #[error("template references undefined style `{0}`")]
    UndefinedStyle(String),

    #[error("template references undefined component `{0}`")]
    UndefinedComponent(String),
}
