# OmniNeko

<!-- portfolio-context -->
**Research track — Applied research.** Experimental local-first human–computer interaction and desktop automation. [Research index](https://github.com/adityamourya-hub).
<!-- /portfolio-context -->


An agentic desktop companion. A transparent, always-on-top cat that follows your cursor across every application, watches your screen with your permission, remembers what you've seen, and can drive other apps on your behalf via local AI and the Model Context Protocol.

**Three doors, one product:**
- **`omnineko app`** — the Tauri 2 pet you run
- **`omnineko mcp`** — an MCP server for Claude Desktop, Cursor, Windsurf, Goose
- **`omnineko node`** — an OpenClaw skill+node for existing OpenClaw users

All three share the same `omnineko-core`: recall, Privacy Claws, eyes, brain, hands, treats, workflows. Different transports; identical logic.

> Status: **pre-alpha / planning**. No code yet. See `DESIGN.md`, `ROADMAP.md`, `COMPETITION.md`, `INVARIANTS.md`.

## Demo: the part that exists today

Most crates are still stubs, but **Privacy Claws**, the redaction layer every screen and clipboard read
has to pass through, is implemented (`crates/omnineko-core/src/claws.rs`, 138 unit tests).
`demo/claws-standalone` compiles that exact file on its own (the full workspace also pulls in
ONNX, sqlx and OS input hooks) and runs it on text with planted fake secrets. Captured 2026-12-12:

![Privacy Claws demo](docs/demo/privacy_claws.png)

All 138 tests pass, and 8 of the 9 planted secrets are redacted. **Gap found by this demo:** the
`export OPENAI_API_KEY=sk-test-…` line gets through. The `sk-` pattern does not allow the hyphens
in modern `sk-proj-…` keys, and `\bapi[_-]?key` never matches inside `OPENAI_API_KEY` (the `_`
before `API` blocks the word boundary).

```bash
cd demo/claws-standalone && cargo test && cargo run --example redact_demo
```

## What it is, in one paragraph

OmniNeko is a cross-platform ambient AI agent. The Tauri 2 shell is a transparent click-through window that hosts a sprite cat (port of `adryd325/oneko.js`) following your system cursor. The cat is wired to a local LLM (Ollama) and to Screenpipe for screen/audio context. It speaks only when it has something useful to say, summarises files dropped onto it, can recall anything you've seen via a local vector index, and can perform cross-app tasks through workflows. It runs on your machine; nothing leaves it unless you explicitly point a tool at the network.

## What it is not

- not a browser extension (that's Comet, Arc, etc.) — OmniNeko lives at the OS level
- not a cloud agent — no data leaves the device by default
- not a continuous screen recorder — Screenpipe is gated to on-demand bursts triggered by app-switch events

## Documents

- [`DESIGN.md`](./DESIGN.md) — architecture, tech stack, contracts, three-door distribution
- [`ROADMAP.md`](./ROADMAP.md) — 32-day phased build plan with acceptance criteria
- [`COMPETITION.md`](./COMPETITION.md) — head-to-head matrix: why OmniNeko wins
- [`INVARIANTS.md`](./INVARIANTS.md) — engineering invariants enforced by CI

## Target platforms (v1)

- macOS 13+ (Apple Silicon and Intel)
- Windows 10/11 (x64)
- Linux X11 (Wayland deferred to v2 — no portable global cursor hook)

## Hardware floor

- 16 GB RAM (8 GB usable for the LLM after OS + browser)
- Screenpipe in on-demand mode, not 24/7 capture
- Default ambient model: Gemma 3 4B Q4 (~3 GB resident); escalation model: Llama 3.1 8B Q4
- Core binary (`omnineko mcp`) runs without the Tauri shell — ~20 MB

## Install (when shipped)

| Surface | macOS | Windows | Linux |
|---|---|---|---|
| App | `brew install omnineko/tap/omnineko` | `winget install OmniNeko.OmniNeko` | AppImage |
| MCP | `npx @omnineko/mcp` | `npx @omnineko/mcp` | `npx @omnineko/mcp` |
| Node | `clawhub install whisker-memory` etc. | `clawhub install whisker-memory` | `clawhub install whisker-memory` |
| Source | `cargo install omnineko-cli` | `cargo install omnineko-cli` | `cargo install omnineko-cli` |

## Repository layout (planned)

```
cat-bot/
├── Cargo.toml                       # Rust workspace over crates/*
├── pnpm-workspace.yaml              # packages/* and crates/omnineko-app/ui
├── crates/
│   ├── omnineko-core/               # all logic, no UI, no transport
│   ├── omnineko-app/                # Tauri 2 + SolidJS shell
│   ├── omnineko-mcp/                # rmcp stdio + SSE server
│   ├── omnineko-claw-node/          # OpenClaw node WS client
│   └── omnineko-cli/                # doctor, approve, flow run, recall
├── packages/
│   ├── @omnineko/mcp/               # npm shim that fetches native binary
│   ├── @omnineko/cli/               # cross-platform npx wrapper
│   └── @omnineko/skill-sdk/         # helpers for SKILL.md authors
├── skills/                          # First-party ClawHub-publishable
│   ├── whisker-memory/SKILL.md
│   ├── privacy-claws/SKILL.md
│   ├── pet-canvas/SKILL.md
│   ├── cross-app-runner/SKILL.md
│   └── recipe-cat/SKILL.md
├── flows/                           # .omnineko-flow.yaml templates
│   ├── pdf-summarise.flow.yaml
│   ├── url-research.flow.yaml
│   ├── code-fix.flow.yaml
│   ├── slack-handoff.flow.yaml
│   └── meeting-notes.flow.yaml
├── resources/
│   ├── sprites/oneko-port/
│   ├── AGENTS.md  SOUL.md  TOOLS.md
│   └── SOUL.{ninja,wizard,scientist}.md
├── docs/                            # public docs site
├── DESIGN.md  ROADMAP.md  COMPETITION.md  INVARIANTS.md  README.md
```

## License

TBD — likely AGPL-3.0 for the app and binaries, MIT for the MCP servers and skill SDK, Apache-2.0 for the crates `omnineko-core` and `omnineko-cli`.
