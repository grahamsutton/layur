//! layur-image — image decoding, crop, and scale.
//!
//! Phase 0 scaffold. Real decoder backends (image, zune-jpeg, jxl-oxide) and
//! content-addressed asset cache land in Phase 1.

#[derive(Debug, Default)]
pub struct ImageCache;

impl ImageCache {
    pub fn new() -> Self {
        Self
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ImageError {
    #[error("decoding image: {0}")]
    Decode(String),
}
