//! Canonical [`Template`] and [`Document`] data shapes.
//!
//! Field ordering matters: serde_json with `preserve_order` plus
//! `BTreeMap`-backed maps means two serializations of the same value are
//! byte-identical. Internal IDs use [`ulid::Ulid`] so templates are
//! stable-keyed and diff cleanly.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ulid::Ulid;

use crate::{ColorSpace, ModelError};

// ---------------------------------------------------------------------------
// Newtype IDs
// ---------------------------------------------------------------------------

/// Identifier for a template. Stable across edits within a logical
/// template — used as the artifact key in storage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct TemplateId(#[schemars(with = "String")] pub Ulid);

impl TemplateId {
    pub fn new() -> Self {
        Self(Ulid::new())
    }
}

impl Default for TemplateId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for TemplateId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/// Identifier for a frame within a template.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, Ord, PartialOrd, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct FrameId(pub String);

/// Identifier for a named style within a template.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, Ord, PartialOrd, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct StyleId(pub String);

// ---------------------------------------------------------------------------
// Units
// ---------------------------------------------------------------------------

/// Millimeters. The internal unit for all layout coordinates — print and
/// screen alike, with pixel densities applied at render time.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct Mm(pub f64);

impl Mm {
    pub const ZERO: Self = Self(0.0);

    pub const fn new(v: f64) -> Self {
        Self(v)
    }
}

// ---------------------------------------------------------------------------
// Template
// ---------------------------------------------------------------------------

/// A layur template — the on-disk authoring artifact.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Template {
    pub id: TemplateId,
    pub version: String,

    /// JSON Schema for the input record. Used by Studio for autocomplete and
    /// at composition time for data validation.
    #[serde(default)]
    pub data_schema: serde_json::Value,

    pub color_space: ColorSpaceConfig,

    pub pages: Vec<PageSpec>,

    /// Reusable components — nested templates with typed prop contracts.
    #[serde(default)]
    pub components: BTreeMap<String, Component>,

    /// Named styles referenced by frames via [`Frame::style_ref`].
    #[serde(default)]
    pub styles: BTreeMap<StyleId, Style>,

    /// Content-addressed asset references (fonts, images, ICC profiles).
    #[serde(default)]
    pub assets: BTreeMap<String, AssetRef>,
}

impl Template {
    /// Minimal valid template — a single A4 page with no frames.
    /// Useful for tests and Studio's "new template" command.
    pub fn empty_a4() -> Self {
        Self {
            id: TemplateId::new(),
            version: "1.0.0".to_string(),
            data_schema: serde_json::json!({ "type": "object" }),
            color_space: ColorSpaceConfig::default(),
            pages: vec![PageSpec::a4()],
            components: BTreeMap::new(),
            styles: BTreeMap::new(),
            assets: BTreeMap::new(),
        }
    }

    /// Validate cross-references: every style_ref and component ref must
    /// resolve. Doesn't validate against `data_schema` — that's done at
    /// composition time once a record is in hand.
    pub fn validate(&self) -> Result<(), ModelError> {
        for page in &self.pages {
            for frame in &page.frames {
                if let Some(style_id) = &frame.style_ref {
                    if !self.styles.contains_key(style_id) {
                        return Err(ModelError::UndefinedStyle(style_id.0.clone()));
                    }
                }
                if let FrameContent::Component { ref_id, .. } = &frame.content {
                    if !self.components.contains_key(ref_id) {
                        return Err(ModelError::UndefinedComponent(ref_id.clone()));
                    }
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ColorSpaceConfig {
    pub screen: ColorSpace,
    pub print: ColorSpace,
}

impl Default for ColorSpaceConfig {
    fn default() -> Self {
        Self {
            screen: ColorSpace::Srgb,
            print: ColorSpace::CmykFogra51,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageSpec {
    pub size: PageSize,
    #[serde(default)]
    pub bleed_mm: f64,
    pub frames: Vec<Frame>,
}

impl PageSpec {
    pub fn a4() -> Self {
        Self {
            size: PageSize {
                w_mm: Mm(210.0),
                h_mm: Mm(297.0),
            },
            bleed_mm: 0.0,
            frames: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PageSize {
    pub w_mm: Mm,
    pub h_mm: Mm,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Frame {
    pub id: FrameId,
    pub x: Mm,
    pub y: Mm,
    pub w: Mm,
    pub h: Mm,
    #[serde(default)]
    pub style_ref: Option<StyleId>,
    #[serde(flatten)]
    pub content: FrameContent,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum FrameContent {
    /// Static or data-bound text. `bind` is a layur-expr expression that
    /// evaluates to a string at composition time.
    Text { bind: String },
    /// Data-bound image. `bind` evaluates to an asset URL or asset ref.
    Image {
        bind: String,
        #[serde(default)]
        fit: ImageFit,
        #[serde(default)]
        crop: CropMode,
    },
    /// Vector shape. The exact shape lives in `shape` (Phase 1 will expand).
    Shape { shape: ShapeKind },
    /// Reference to a [`Component`] by name, with `props` bound to data.
    Component {
        #[serde(rename = "ref")]
        ref_id: String,
        #[serde(default)]
        props: serde_json::Map<String, serde_json::Value>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ImageFit {
    /// Fill the frame, possibly cropping (default).
    #[default]
    Cover,
    /// Fit entirely inside the frame, possibly letterboxing.
    Contain,
    /// Stretch to fill exactly.
    Fill,
    /// Render at native pixel size, anchored at top-left.
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum CropMode {
    /// Center-crop (default).
    #[default]
    Center,
    /// Phase 6 — defer to a [`layur_ai::VisionProvider`] for subject-aware crop.
    SubjectAware,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum ShapeKind {
    Rect,
    Ellipse,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Component {
    /// JSON Schema describing the typed props the component accepts.
    pub props_schema: serde_json::Value,
    pub frames: Vec<Frame>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Style {
    #[serde(default)]
    pub paragraph: Option<ParagraphStyle>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ParagraphStyle {
    pub font_family: String,
    pub font_size_pt: f64,
    #[serde(default)]
    pub line_height: Option<f64>,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub align: TextAlign,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum TextAlign {
    #[default]
    Start,
    End,
    Center,
    Justify,
}

/// A content-addressed reference to an asset.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AssetRef {
    /// e.g. `sha256:...` or `local:fonts/Inter-Regular.ttf` or `s3://bucket/key`.
    pub uri: String,
    pub kind: AssetKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum AssetKind {
    Font,
    Image,
    IccProfile,
    Svg,
}

// ---------------------------------------------------------------------------
// Document
// ---------------------------------------------------------------------------

/// A resolved, data-bound document ready for rendering.
///
/// Phase 1 will populate this with full layout information. For Phase 0 it
/// carries enough structure to validate the API.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Document {
    pub template_id: TemplateId,
    pub pages: Vec<PageSpec>,
}

impl Document {
    /// Build a stub Document directly from a template — used by Phase 0's
    /// placeholder compositor.
    pub fn from_template(template: &Template) -> Self {
        Self {
            template_id: template.id,
            pages: template.pages.clone(),
        }
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_a4_round_trips_through_json() {
        let original = Template::empty_a4();
        let json = serde_json::to_string(&original).unwrap();
        let parsed: Template = serde_json::from_str(&json).unwrap();
        assert_eq!(original, parsed);
    }

    #[test]
    fn validate_catches_undefined_style_ref() {
        let mut t = Template::empty_a4();
        t.pages[0].frames.push(Frame {
            id: FrameId("title".into()),
            x: Mm(0.0),
            y: Mm(0.0),
            w: Mm(100.0),
            h: Mm(20.0),
            style_ref: Some(StyleId("does-not-exist".into())),
            content: FrameContent::Text {
                bind: "'hello'".into(),
            },
        });
        let err = t.validate().unwrap_err();
        assert!(matches!(err, ModelError::UndefinedStyle(_)));
    }

    #[test]
    fn validate_catches_undefined_component_ref() {
        let mut t = Template::empty_a4();
        t.pages[0].frames.push(Frame {
            id: FrameId("grid".into()),
            x: Mm(0.0),
            y: Mm(0.0),
            w: Mm(100.0),
            h: Mm(100.0),
            style_ref: None,
            content: FrameContent::Component {
                ref_id: "missing".into(),
                props: Default::default(),
            },
        });
        let err = t.validate().unwrap_err();
        assert!(matches!(err, ModelError::UndefinedComponent(_)));
    }

    /// Determinism is load-bearing: two serializations of the same template
    /// must produce identical bytes.
    #[test]
    fn serialization_is_deterministic() {
        let t = Template::empty_a4();
        let a = serde_json::to_vec(&t).unwrap();
        let b = serde_json::to_vec(&t).unwrap();
        assert_eq!(a, b);
    }
}
