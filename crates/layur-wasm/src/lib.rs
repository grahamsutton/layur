//! layur-wasm — WASM bindings for the layur engine.
//!
//! Phase 0 scaffold. The real WASM surface (template compile + single-record
//! render to a `<canvas>`) lands in Phase 2. Until then this crate just
//! provides a sanity-check `init()` so we can verify `wasm-pack build`
//! passes in CI.

#[cfg(target_arch = "wasm32")]
mod wasm {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(start)]
    pub fn init() {
        console_error_panic_hook::set_once();
    }

    #[wasm_bindgen]
    pub fn engine_version() -> String {
        env!("CARGO_PKG_VERSION").to_string()
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn engine_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
