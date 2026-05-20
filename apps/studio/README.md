# Studio

The layur template-authoring editor. **Phase 2+** — not implemented yet.

## Plan

- **React 19 + Vite + TypeScript** chrome (panels, inspectors, data view).
- **WebGPU canvas** via `layur-render-gpu` compiled to WASM (`crates/layur-wasm`).
- **One render path**: same WASM engine for live preview that the server uses
  for batch output. No "preview shortcut" code paths.
- **Tauri 2** shell wraps the same web build for desktop users.
- **Yjs** for real-time collaborative editing (Phase 5).

The directory is scaffolded now so the pnpm workspace resolves; real
implementation lands when Phase 1 rendering is in place to back it.
