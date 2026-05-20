# layur

A modern, self-hostable, license-gated alternative to Adobe **InDesign Server +
PageFlex** — a headless Rust composition engine for Variable Data Publishing
(VDP) plus a visual template editor (Studio) delivered as both a web app and a
Tauri desktop shell.

> **Status**: Phase 0. Workspace skeleton + foundational crates (model,
> license, expr, data, cli) are in place; rendering, Studio, and AI
> features land in later phases. See the project plan for the full roadmap.

## What it does

- Author **declarative JSON templates** in a visual editor.
- Bind frames to data via a typed **CEL expression DSL** (statically
  analyzable — Studio knows which fields a template reads).
- Compose 1 template × N records → N personalized PDFs.
- Output **both print** (PDF/X-4, CMYK, spot, ICC — Phase 3) **and screen**
  (sRGB / Display P3 PNG + PDF).
- Run **container-native on Linux**, no Adobe runtime, no GUI host required.
- **Air-gap-compatible.** Zero outbound calls in the verification or render
  paths.
- **BYO model** for AI features — point at OpenAI, Anthropic, on-prem
  Ollama / vLLM / llama.cpp / LM Studio / LiteLLM, or run smart-crop via a
  bundled local ONNX model.

## How it differs from Adobe's stack

| | Adobe InDesign Server / PageFlex | layur |
| --- | --- | --- |
| OS | Windows / macOS only | Linux container-native (ARM + x86) |
| Threading per instance | Effectively single-threaded | Multi-threaded (Rayon) |
| API | SOAP + ExtendScript (2005-era) | REST + gRPC + typed CEL DSL |
| Template authoring | Roundtrip through desktop InDesign | Authored in Studio, same artifact |
| Renderer | Distinct desktop vs Server | Same engine in Studio (WASM), CLI, server |
| Template format | Opaque INDD/IDML | Canonical, stable-keyed JSON (git-diffable) |
| Output | PDF only | PDF, PNG, HTML email, social (Phase 7+) |
| Color | Adobe Color Engine | OKLab interpolation + ICC-aware CMYK/spot |
| Licensing | Per-CPU, online-checked | Per-host PASETO, offline, fully air-gappable |
| AI | Adobe Cloud-tied | BYO — OpenAI/Anthropic/Ollama/vLLM/local ONNX |

## Repository layout

```
layur/
├─ Cargo.toml                          # cargo workspace
├─ rust-toolchain.toml                 # pinned to stable
├─ crates/                             # Rust workspace members
│  ├─ layur-model                      # document AST + canonical schema
│  ├─ layur-expr                       # CEL-based data-binding DSL
│  ├─ layur-data                       # CSV + JSON record adapters
│  ├─ layur-text                       # shaping + paragraph layout (Phase 1)
│  ├─ layur-color                      # OKLab, ICC, CMYK, spot (Phase 3)
│  ├─ layur-image                      # decode + crop + scale (Phase 1)
│  ├─ layur-compose                    # composition engine (Phase 1)
│  ├─ layur-render-raster              # tiny-skia → PNG (Phase 1)
│  ├─ layur-render-pdf                 # pdf-writer → PDF / PDF/X-4 (Phase 1/3)
│  ├─ layur-render-gpu                 # Vello → WebGPU (Phase 2)
│  ├─ layur-ai                         # pluggable AI provider trait (Phase 6)
│  ├─ layur-license                    # PASETO license verification
│  ├─ layur-engine                     # public facade
│  ├─ layur-server                     # axum REST/gRPC server
│  ├─ layur-cli                        # batch render CLI
│  └─ layur-wasm                       # WASM bindings for Studio
├─ apps/                               # frontends
│  └─ studio/                          # React + Vite editor + Tauri 2 shell (Phase 2)
├─ schemas/                            # canonical JSON schemas (template, expr DSL)
├─ fixtures/                           # sample templates, data, fonts, ICC, golden outputs
├─ .github/workflows/                  # CI: build, test, clippy, fmt, air-gap
└─ docker/                             # Dockerfiles + Helm chart
```

## Building from source

Requirements:

- **Rust** ≥ 1.82 (`rust-toolchain.toml` pins channel = stable).
- **Node** ≥ 22 + **pnpm** via corepack (Studio).

```bash
# Build the whole workspace
cargo build --workspace

# Run all tests
cargo test --workspace

# Clippy + fmt (matches CI)
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
```

The CLI lives in `crates/layur-cli`:

```bash
cargo run -p layur-cli -- version
cargo run -p layur-cli -- license-status
cargo run -p layur-cli -- compile fixtures/templates/hello.json fixtures/data/hello.csv
```

## Licensing model (summary)

layur requires a valid, time-bounded license to operate. Licenses are
PASETO v4.public tokens signed by the vendor with Ed25519 keys; the
verification path runs **fully offline** (load file → verify signature →
check `not_before ≤ now < expires_at + grace`). See
`crates/layur-license/` for the full state machine.

For local development, build with `--features dev-unsigned-bypass` and set
`LAYUR_LICENSE_DEV_BYPASS=1` to skip license verification. This feature
must not be enabled in release builds.

## Plan

The full design is in [`/Users/graham/.claude/plans/create-a-mcp-json-in-mighty-sprout.md`](../.claude/plans/create-a-mcp-json-in-mighty-sprout.md)
(the file name is an auto-generated legacy artifact — content is the
layur plan).

## License

Apache-2.0. The vendor-side license-issuer tooling is intentionally
kept in a separate private repo, not in this monorepo.
