//! layur-color — color management for layur.
//!
//! Phase 0 scaffold. ICC pipeline, OKLab interpolation, and CMYK/spot color
//! support land in Phase 3 (Print-grade output).

use layur_model::ColorSpace;

#[derive(Debug, Default)]
pub struct ColorPipeline;

impl ColorPipeline {
    pub fn new() -> Self {
        Self
    }

    /// Returns the appropriate working space for a target output.
    ///
    /// Phase 3 will replace this with a real ICC-aware pipeline that
    /// resolves customer-supplied profiles.
    pub const fn working_space(target: ColorTarget) -> ColorSpace {
        match target {
            ColorTarget::Screen => ColorSpace::Srgb,
            ColorTarget::Print => ColorSpace::CmykFogra51,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum ColorTarget {
    Screen,
    Print,
}
