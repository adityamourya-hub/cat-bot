# OmniNeko — Design Document

This document describes the architecture, tech-stack choices, key contracts, and known risks for OmniNeko. It is the canonical reference for the project; if a decision contradicts this file, update this file.

## 1. Goals and non-goals

### Goals

- A 90s-style desktop pet that genuinely lives at the OS level, not inside a single app
- Local-first: LLM, OCR, ASR, embeddings, and storage all on-device
- Useful by default: the cat speaks only when context warrants it (it must not feel like Clippy)
- Extensible via Model Context Protocol so capabilities grow without shipping a new binary
- Trust-first: visible privacy guard, treat-gated permissions, deterministic redaction of sensitive content

### Non-goals (v1)

- No cloud sync, no account system, no telemetry
- No continuous 24/7 screen recording
- No Wayland support (X11 only on Linux)
- No mobile
- No multi-tenant / shared-cat features (v2: "Whisker Network")

## 2. Architecture overview

OmniNeko is a single Tauri 2 binary that hosts:

- a Rust core that owns the global cursor hook, input synthesis, the SQLite event log, the LanceDB embedding index, the MCP host, and the IPC bus
- three webviews — `sprite` (transparent click-through), `bubble` (focusable speech/drag target), `palette` (hotkey-summoned chat and command runner)
- four sidecar processes — Screenpipe (vision/ASR), Ollama (LLM), `whisper.cpp` (push-to-talk STT), and a variable set of MCP server processes

```
┌─────────────────────────────────────────────────────────────────┐
│                       Tauri 2.0 Shell (Rust)                    │
│  ┌───────────────┐    ┌──────────────────┐    ┌─────────────┐   │
│  │ Sprite Window │    │ Speech Bubble    │    │ Tray + Cmd  │   │
│  │ transparent,  │    │ Window (focusable│    │ Palette     │   │
│  │ click-through │    │ on demand)       │    │ Window      │   │
│  └───────┬───────┘    └────────┬─────────┘    └──────┬──────┘   │
│          │                     │                     │          │
│  ┌───────┴─────────────────────┴─────────────────────┴───────┐  │
│  │           Rust Core (tokio runtime, IPC bus)              │  │
│  │  • global cursor hook (rdev)                              │  │
│  │  • input synthesis (enigo)                                │  │
│  │  • drag/drop adapter (tao window events)                  │  │
│  │  • SQLite event log + LanceDB embeddings                  │  │
│  │  • MCP host (rmcp)                                        │  │
│  │  • mood/energy state machine                              │  │
│  └─────┬───────────────┬───────────────┬───────────────┬─────┘  │
└────────┼───────────────┼───────────────┼───────────────┼────────┘
         │               │               │               │
   ┌─────▼────┐    ┌─────▼─────┐   ┌─────▼─────┐   ┌─────▼─────┐
   │Screenpipe│    │  Ollama   │   │ MCP Hub   │   │ Whisper   │
   │  daemon  │    │  daemon   │   │ N tools   │   │  .cpp     │
   │ OCR/ASR  │    │  LLM      │   │ FS, OS,   │   │ push-to-  │
   │          │    │           │   │ Slack...  │   │ talk      │
   └──────────┘    └───────────┘   └───────────┘   └───────────┘
```

### Why three windows, not one

A single transparent window cannot be both globally click-through (so the cat can sit on top of VS Code without stealing input) and a drag-and-drop target. Splitting concerns:

- **`sprite`**: borderless, transparent, always-on-top, `skip_taskbar=true`, `set_ignore_cursor_events(true)` by default. Toggled to `false` only when the cursor is inside the sprite's alpha-mask bounding box, or when the OS reports a drag-enter.
- **`bubble`**: hidden until the cat needs to speak or accept input. Focusable, with a click-outside dismiss handler. Renders Markdown.
- **`palette`**: summoned by a global hotkey (default `Cmd/Ctrl+Shift+Space`). Hosts the full chat, command runner, and recall search.

## 3. Tech stack — locked decisions

| Concern | Choice | Rationale |
|---|---|---|
| Shell | Tauri 2.x | Mature transparent windows, native multi-window in 2.0, smallest production footprint |
| UI | SolidJS + TypeScript + Tailwind | Smaller runtime than React; sprite render is hot-path |
| Cursor hook | `rdev` 0.5+ | Cross-platform, read-only mode requires only Input Monitoring on macOS (no full Accessibility prompt) |
| Input synth | `enigo` 0.2+ | Cross-platform keystroke and mouse synthesis |
| LLM runtime | Ollama (HTTP `:11434`) | Swappable models, model registry, already required by Screenpipe; users can already have it installed |
| Default ambient model | Gemma 3 4B Q4 (~3 GB) | Best ratio of capability to RAM for "always-warm" use |
| Escalation model | Llama 3.1 8B Q4 (~5 GB) | Loaded on demand for tool-calling tasks |
| Embeddings | `bge-small-en-v1.5` via `fastembed-rs` | 33 MB, no extra process |
| Vector store | LanceDB (Rust crate, embedded) | No daemon, columnar, fast nearest-neighbour |
| Event log | SQLite via `sqlx` | Shared schema with Screenpipe |
| Screen context | Screenpipe in **on-demand mode** | Burst capture per app-switch; not a 5s polling loop |
| Speech in | `whisper.cpp` + `tiny.en` | Push-to-talk only, no always-on mic |
| Speech out | OS native (`AVSpeechSynthesizer` / SAPI) | Zero deps, instant, language-aware |
| MCP host | `rmcp` (Rust SDK) | Spec-compliant, stdio + SSE transports |
| Browser control | Playwright behind an MCP server, not `browser-pilot` | Battle-tested; `browser-pilot` is too thin for OS-level reliability |
| Bundling | Tauri bundler → `.dmg`, `.msi`, AppImage | Signed for macOS notarization; not Mac App Store (rejects global hooks) |

### Explicitly rejected

- **Gemini Nano** — only available inside Chrome/Pixel; not reachable from a Tauri shell without bundling Chromium.
- **Continuous Screenpipe capture** — battery and memory impact unacceptable on laptops.
- **Electron** — RAM ceiling and bundle size make a transparent overlay feel heavy.
- **Single window with hit-testing tricks** — proven fragile for drag-and-drop on macOS.

## 4. Cross-cutting contracts

### 4.1 Global event bus

All Rust → JS and JS → Rust traffic flows through a single tagged-enum bus over `tauri::Manager::emit_to`. One sender, many subscribers, no string-typed events scattered through the codebase.

```rust
// src-tauri/src/events.rs (planned shape)
#[derive(Serialize, Clone, Tag = "type")]
pub enum Event {
    CursorMoved { x: i32, y: i32, monitor: u8 },
    AppFocused { bundle_id: String, title: String },
    ContextSnapshot { ocr: String, app: String, ts: i64 },
    CatSpeak { markdown: String, ttl_ms: u32 },
    CatMood { mood: Mood, energy: u8 },
    DragEnter { paths: Vec<PathBuf> },
    Drop { paths: Vec<PathBuf>, urls: Vec<String> },
    ToolCallProposed { tool: String, args: Value, treats_required: u32 },
    ToolCallExecuted { tool: String, ok: bool, output: Value },
}
```

### 4.2 Cat persona contract

The LLM never produces free-form output that ends up in the bubble. It returns JSON conforming to:

```json
{
  "should_speak": true,
  "mood_delta": "Curious",
  "speech_markdown": "I see a `TypeError` in your terminal. Want me to suggest a fix?",
  "proposed_action": {
    "tool": "omnineko-os.run_shell",
    "args": { "cmd": "pip install requests" }
  },
  "ttl_ms": 8000
}
```

If `should_speak` is false the cat stays silent. This is the single mechanism that prevents Clippy syndrome.

### 4.3 Privacy Claws pre-filter

Before any OCR text leaves the Rust core (even to the local LLM), it passes through a deterministic redactor:

- regex set: credit cards (Luhn-checked), SSN, AWS keys, API tokens by prefix, bearer tokens, JWT shape, IBAN, RFC 5322 emails (configurable)
- a 50 MB DistilBERT classifier for medical / financial / legal sensitivity (optional, on by default)
- on hit: redact the span, emit `CatMood { mood: Embarrassed }` so the cat covers its eyes, write a redaction marker to the event log so Recall can never surface it

### 4.4 Treat economy

Permissions are not a one-time OAuth screen but a progression curve.

- treats are earned by: thumbs-up on suggestions (1), accepting a proposed action (3), 7-day streaks (10)
- each MCP tool has a `treats_required` budget; first invocation always prompts regardless of treat balance
- the balance is visible in the tray menu; the cat literally eats a treat sprite when permission is granted
- this is consent UX, not gamification for retention — treats cannot be purchased, traded, or syncedremotely

### 4.5 Mood / energy state machine

```
        type at >40wpm           cursor idle 30s
Curious ────────────► Working ────────────────► Tired
   ▲                    │                          │
   │ app switch         │ ctx says "fun"           │ idle 10m
   │                    ▼                          ▼
   └─── Hyper ◄───  Playful ────────────────►   Asleep
```

State persists in SQLite. Mood gates LLM behaviour (Tired cat does not volunteer ideas; Curious cat asks clarifying questions). Mood drives sprite animation set selection.

## 5. Feature surface

### A. Context Sniffer

Screenpipe sidecar runs in on-demand mode. App-switch events (macOS `NSWorkspace.didActivateApplication`, Windows `WinEventHook`) trigger a 3-second OCR + active-window-title burst. Result is fed through Privacy Claws then to the LLM with the last five snapshots as rolling context.

### B. Drag-and-Drop Portal

`sprite` window registers for drag-drop via `WindowEvent::DragDrop`. On `DragEnter`, the Rust core toggles `set_ignore_cursor_events(false)` so the drop lands on the cat. Handlers:

- PDF / docx / txt → extract via `pdf-extract` / `docx-rs` → 3-bullet summary in bubble
- URL → fetched via `reqwest`, summarised, stored in `research_notes` table with embeddings
- image → handed to a multimodal model (deferred to v1.1)
- code snippet (text drag from VS Code) → routed to escalation model with "explain or fix?" quick-reply

### C. Cross-App Runner

Multi-step tool sequences are queued as a `Plan`. Between every two steps that target different apps, the sprite plays a "run from window of app A to window of app B" tween, computed from the windows' on-screen rects (`NSWindow.frame` / `GetWindowRect`). This is purely cosmetic but is the entire personality of the product.

### D. Whisker Memory (recall)

A 30-second background job ingests new Screenpipe rows, embeds them with `bge-small`, and writes to LanceDB. The `omnineko-recall` MCP tool exposes:

```
recall(query: string, time_range?: {from, to}, app?: string) -> Snippet[]
```

Surfaced behind palette commands like *"what was that error an hour ago"*.

### E. Privacy Claws — already specified in §4.3.

### F. Treat economy — already specified in §4.4.

### G. Mood / energy — already specified in §4.5.

### H. Hand-off Cat

A specific Plan template: `{ source_app, payload, target_app, target_action }`. The cat literally walks the payload across the screen with a sprite tween before the MCP tool fires. Used for "VS Code error → browser Stack Overflow", "Slack message → Linear ticket", etc.

### I. Whisker Network — deferred to v2.

## 6. Risk register

| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| macOS Accessibility prompt scares users | High | High | Phase 1 uses `rdev` read-only (Input Monitoring only); defer Accessibility ask to first MCP-driven action |
| Screenpipe + Ollama saturate 16 GB Mac | High | High | On-demand bursts, ambient model defaults to 4B-Q4, hard RSS cap via `rlimit` on each sidecar |
| Multi-monitor + Retina coordinate bugs | High | Medium | Use `tauri::Monitor::scale_factor()` and physical pixels everywhere; test mixed-DPI in Phase 1 |
| Sprite flicker under Windows DWM | Medium | Medium | `WS_EX_LAYERED` per-pixel alpha; Tauri 2 exposes via `transparent: true` on Win10+ only |
| Mac App Store rejects global hook | Certain | Low | Distribute outside MAS; notarize the `.dmg` |
| LLM proposes destructive action | High | High | All mutating MCP tools are confirm-before-execute; treat economy doubles as friction |
| Linux/Wayland users feel left out | Medium | Low | Document X11-only v1; track `wlr-virtual-pointer` for v2 |
| Click-through breaks on app fullscreen | Medium | Medium | Detect Spaces/fullscreen on macOS via `NSWorkspace.activeSpace`; hide sprite during exclusive fullscreen |
| Tauri 2 transparent window glitches on Sonoma | Known issue | Medium | Track upstream issue #8255; fall back to opaque-alpha-PNG render if reproduced |
| Drag from web browser drops URL not file | Common | Low | Adapter normalizes both to `Drop { paths, urls }` |

## 7. Open questions

These need answers before Phase 4 starts:

1. Do we ship Ollama as a sidecar or require the user to install it first? (Leaning: detect-and-prompt; do not ship to keep installer small.)
2. Do we ship Screenpipe as a sidecar binary or as a Rust crate dependency? (They publish both; sidecar is simpler.)
3. Hotkey for palette — `Cmd+Shift+Space` collides with Spotlight on macOS. Likely default `Cmd+Shift+\`.
4. Do we encrypt the SQLite event log at rest? (Leaning: SQLCipher with a key in OS keychain.)
5. License: AGPL-3.0 for the app vs MIT — affects derivative cats.

## 8. Glossary

- **Sprite window**: the always-on-top transparent webview hosting the cat
- **Bubble**: the focusable speech/drag-target webview spawned next to the cat
- **Palette**: the hotkey-summoned chat/command webview
- **Ambient model**: the small LLM kept warm for context-snapshot reasoning
- **Escalation model**: the larger LLM loaded on demand for tool-calling tasks
- **Snapshot**: an OCR + active-window-title burst from Screenpipe
- **Plan**: an ordered list of MCP tool calls produced by the LLM
- **Treat**: a virtual unit of permission earned by the user, spent by the cat
