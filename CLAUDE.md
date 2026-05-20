# layur — guide for Claude Code

This is the **layur** repository — a Rust composition engine + visual
template editor positioned as a modern, self-hostable alternative to
Adobe InDesign Server + PageFlex. The full architectural plan lives at
`/Users/graham/.claude/plans/create-a-mcp-json-in-mighty-sprout.md`
(legacy filename — content is the layur plan).

## Project shape

- **Rust workspace** rooted at the repo. ~16 crates under `crates/`; see
  `Cargo.toml` for the full list.
- **Frontend** (Studio) under `apps/studio/` — Phase 2+, not present yet.
- **Schemas** under `schemas/` — canonical JSON Schema for templates, EBNF
  for the expression DSL.

## Crate roles at a glance

- `layur-model` — document AST + canonical template JSON Schema. **Zero
  rendering dependencies.** Source of truth for the on-disk format. Stable
  serialization (BTreeMap + serde_json preserve_order) is load-bearing for
  our determinism guarantees.
- `layur-expr` — CEL-based data-binding DSL.
- `layur-data` — pluggable record sources (CSV, JSON, JSONL).
- `layur-license` — offline PASETO v4.public verification + lifecycle state
  machine. **Every server / CLI entry point gates startup through this.**
  The state machine (`Lifecycle::evaluate_from_claims`) is split from token
  parsing so tests don't need real PASETO tokens.
- `layur-compose` — Phase 1+ — template + data → laid-out scene graph.
- `layur-text` / `layur-color` / `layur-image` / `layur-render-*` —
  rendering pipeline crates. Stubbed in Phase 0.
- `layur-ai` — pluggable AI provider trait + adapters. **No other crate
  should import an AI SDK directly.** All such use goes through this crate.
- `layur-engine` — public facade. Re-exports the API surface and gates
  every entry point on a verified `ActiveLicense`.
- `layur-server` / `layur-cli` / `layur-wasm` — three deployment surfaces
  for the same engine. `layur-wasm` powers Studio's live preview.

## Non-negotiables

These are baked into the architecture and changes that violate them should
be rejected:

1. **Self-hostable, air-gap-compatible.** No required outbound calls in the
   verification or render paths. The CI air-gap job (Phase 1+) is the
   guard. Any `reqwest`/`hyper` use outside `layur-ai` and `layur-server`
   needs justification.
2. **License-gated entry points.** Every public API entry that does real
   work takes `&ActiveLicense`. The license must be acquired by going
   through the lifecycle state machine. No bypass paths in release builds.
3. **Deterministic output.** Same `(template, record)` must produce
   byte-identical PDFs. `BTreeMap` for maps, stable key ordering, no
   `HashMap` in the model crate, no timestamps embedded in PDF metadata
   unless they're part of the input.
4. **One engine across preview and production.** Studio's live preview and
   the server's batch render call the same compose + render code paths,
   compiled to WASM and to a native binary respectively. No "preview
   shortcut" code paths.
5. **No AI dependency leaks.** Only `layur-ai` imports AI SDKs / HTTP
   clients-for-LLMs. Other crates take `dyn LlmProvider` / `dyn
   VisionProvider`.
6. **BYO model.** Every AI-using feature must work with at least:
   OpenAI-compatible endpoints (cloud), on-prem Ollama/vLLM, and (for
   vision) bundled local ONNX. Features must disable gracefully if no
   provider is configured — the core engine never depends on an LLM.

## Workflow conventions

- **Edit existing crates before creating new ones.** The 16-crate skeleton
  in `Cargo.toml` is intentional — feature additions should land in the
  appropriate existing crate rather than spawning a new one.
- **Workspace dependencies.** Pin shared dependency versions in the
  `[workspace.dependencies]` block of the root `Cargo.toml`. Per-crate
  `Cargo.toml`s use `serde = { workspace = true }` etc.
- **Lints.** Workspace lints in `[workspace.lints]` apply to every crate.
  `unsafe_code = "forbid"` is the rule; per-crate opt-out requires
  explicit justification.
- **Testing.**
  - Unit + doc tests via `cargo test --workspace`.
  - Snapshot tests via `insta` (Phase 1+).
  - Property tests for layout invariants via `proptest`.
  - Print conformance via veraPDF (Phase 3+).
  - Air-gap conformance via a `--network=none` CI job (Phase 1+).
- **Branding.** layur is the product name; Studio is the editor; both are
  lowercase in prose.

## Common commands

```bash
# Build + test
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check

# CLI
cargo run -p layur-cli -- version
cargo run -p layur-cli -- license-status
cargo run -p layur-cli -- compile <template.json> <data.csv>

# Server
LAYUR_LICENSE_FILE=path/to/license.paseto cargo run -p layur-server
```

## Out of scope (deliberate)

- We are **not** rebuilding desktop InDesign. layur is a headless engine +
  template authoring tool, modeled after InDesign **Server** + PageFlex.
- Long-document interactive layout features (TOC, indexes, threaded text
  frames spanning hundreds of pages, magazine-style editorial workflows)
  are deferred to Phase 7+ and only for VDP-relevant use cases (catalogs,
  statements).
- IDML import is deferred indefinitely. If a customer needs to bring an
  InDesign design over, they re-author it in Studio.
