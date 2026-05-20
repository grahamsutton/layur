//! layur-text — text shaping, paragraph layout, hyphenation, and BiDi.
//!
//! Phase 0 scaffold. Real text-shaping (swash) and paragraph layout
//! (cosmic-text + custom paragraph layer) land in Phase 1.

#![allow(clippy::missing_const_for_fn)]

use layur_model::Frame;

/// Placeholder for the future paragraph layouter.
///
/// Will encapsulate font cache, shaper, line breaker, hyphenator.
#[derive(Debug, Default)]
pub struct Layouter;

impl Layouter {
    pub fn new() -> Self {
        Self
    }

    /// Lay out the text content of a frame.
    ///
    /// Phase 1 will return a real laid-out paragraph. For now this is a stub
    /// to anchor the API shape for downstream crates.
    pub fn layout(&self, _frame: &Frame) -> LayoutResult {
        LayoutResult::default()
    }
}

#[derive(Debug, Default)]
pub struct LayoutResult {
    pub lines: Vec<Line>,
}

#[derive(Debug, Default)]
pub struct Line;
