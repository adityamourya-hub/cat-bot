# OpenClaw — Deep Analysis & Lessons for OmniNeko

Long-form technical audit of the entire `openclaw` GitHub organization (28 repos as of April 2026). Maps every repo, extracts cross-cutting techniques, names what to copy and what to skip, and ends with six concrete amendments to OmniNeko.

> Companion to `@/Users/adi/cat-bot/DESIGN.md`, `@/Users/adi/cat-bot/ROADMAP.md`, `@/Users/adi/cat-bot/INVARIANTS.md`.

## 1. Executive summary

OpenClaw is "the lobster way" — a personal AI assistant by Peter Steinberger and community. A constellation of 28 small repos around a single local-first **Gateway** daemon. Textbook example of how to ship a distributed agent platform without building a monolith.

- **One control plane** (`openclaw`), Node 24, runs as launchd/systemd
- **Multiple node implementations** per platform (macOS Swift, Windows .NET, Go for Pi, ESP32 firmware, iOS, Android)
- **One skill ecosystem** (`clawhub` + `skills`) with TanStack Start + Convex + OpenAI embeddings
- **A second agent protocol** (`acpx`) — orthogonal to MCP, for orchestrating *other* coding agents
- **A workflow shell** (`lobster`) — typed YAML pipelines
- **Three meta-bots** (`clawsweeper`, `projectclownfish`, `caclawphony`) — AI agents managing their own project's issues, PRs, clusters
- **Hardened deployment** via Ansible+Tailscale+UFW+Docker, or NixOS-on-AWS via OpenTofu+agenix

## 2. Repo taxonomy (all 28)

| Layer | Repos |
|---|---|
| **Control plane** | `openclaw` |
| **Nodes** | `openclaw-windows-node`, `casa`, `clawgo`, `esp-openclaw-node` |
| **Agent protocols** | `acpx`, `lobster` |
| **Skill ecosystem** | `clawhub`, `skills`, `nix-steipete-tools`, `crabpot` |
| **Self-hosting** | `nix-openclaw`, `openclaw-ansible`, `clawdinators`, `homebrew-tap` |
| **Meta / project ops** | `clawsweeper`, `projectclownfish`, `caclawphony`, `multipass`, `hermit` |
| **Brand / community** | `docs`, `openclaw.ai`, `community`, `voice-community`, `butter.bot`, `flawd-bot`, `.github`, `trust` |

## 3. Per-repo technical highlights

### Control plane

**`openclaw`** — Node 24 daemon at `:18789`. 25 messaging channels. Multi-agent routing (workspace per agent). Voice Wake + Talk Mode. Live Canvas with **A2UI** (declarative UI fragments). Sandbox modes: `main` (full host) vs `non-main` (Docker/SSH/OpenShell). DM pairing-code security. Workspace at `~/.openclaw/workspace` with three-file persona injection (`AGENTS.md`/`SOUL.md`/`TOOLS.md`). Slash commands: `/status /new /reset /compact /think /verbose /trace /usage /restart /activation`.

### Nodes

**`openclaw-windows-node`** — .NET tray + WebView2. **Quick Send** hotkey `Ctrl+Alt+Shift+C` requires `operator.write` scope. **Node Mode** exposes `system.notify`, `system.run` (with `exec-policy.json`), `canvas.{present,hide,navigate,eval,snapshot,a2ui.push}`, `screen.snapshot`, `camera.{list,snap,clip}`, `location.get`. **Exec policy rejects dangerous env overrides** (`PATH`, `NODE_OPTIONS`, `LD_*`, `DYLD_*`) and evaluates wrapper payloads (`cmd /c …`, `powershell -Command …`, `bash -c …`) separately. Registers `openclaw://` URL scheme with routes for `settings`, `chat`, `dashboard`, `send?message=`, `agent?message=`.

**`casa`** — Swift HomeKit bridge. Loopback-only API at `127.0.0.1:14663`, optional `X-Casa-Token` header. **Auto-update via Sparkle** (EdDSA-signed appcast). CI needs Apple notarization secrets + Sparkle EdDSA key.

**`clawgo`** — Go node, single binary, cross-compiles to ARM64. **Voice in via FIFO**: `mkfifo /tmp/voice.fifo` + `tail -f | clawgo run -stdin`. TTS engines: `system|piper|elevenlabs|espeak-ng|none`. **mDNS advertising** of `_clawdbot-node._tcp`. **Tailnet binding** (`bridge.bind: "tailnet"`) restricts to Tailscale. State at `~/.clawdbot/clawgo.json`.

**`esp-openclaw-node`** — ESP32 firmware. The protocol is small enough to fit on a microcontroller. Out of scope for OmniNeko but worth knowing.

### Agent protocols (the most underrated cluster)

**`acpx`** — Headless CLI for the **Agent Client Protocol (ACP)**. Distinct from MCP. `acpx codex 'fix tests'`, `acpx claude 'refactor'`, `acpx pi 'review'`, `acpx openclaw 'summarize'`. Auto-downloads adapters via `npx`. Stateful sessions per cwd or named (`-s api`). Permissions: `--approve-all` / `--approve-reads` (default) / `--deny-all`. `acpx flow run <ts-file>` executes typed flows with steps `acp|action|compute|checkpoint`; runs persisted at `~/.acpx/flows/runs/`. Auth via `ACPX_AUTH_<METHOD_ID>` env vars. Config order: `~/.acpx/config.json` → `<cwd>/.acpxrc.json` → CLI flags.

**ACP vs MCP**: MCP gives an agent a typed tool surface. ACP lets one agent *drive another agent's session* (delegation). They are orthogonal. **OmniNeko has not yet considered ACP — see §6 Amendment A.**

**`lobster`** — Local-first workflow shell. Step kinds: `run:` (shell), `pipeline:` (`llm.invoke`, `llm_task.invoke`), `approval:` (hard gate), `checkpoint`. Typed data passing via `stdin: $step.json`. Approvals support `required_approver`, `require_different_approver`, `initiated_by`. Per-step `cwd`, `env`, `when`, `condition`, `retry`, `timeout_ms`, `on_error`.

### Skill ecosystem

**`clawhub`** — TanStack Start + Convex + Convex Auth (GitHub OAuth). Search via OpenAI `text-embedding-3-small` + Convex vector search. **Two registries on one backend**: `clawhub.ai` (skills) and `onlycrabs.ai` (Soul registry — SOUL.md packs only). CLI: `clawhub login`, `search`, `install`, `update --all`, `inspect`, `skill publish`, `sync`, `skill rename`, `skill merge`. **Skill metadata schema** with `requires.{env,bins}`, `primaryEnv`. **Nixmode skills** can declare `metadata.clawdbot.nix.plugin` for Nix-bundled installation. **Backwards-compat aliases**: `metadata.clawdbot` (preferred), `metadata.clawdis`, `metadata.openclaw`. **Telemetry**: opt-out via `CLAWHUB_DISABLE_TELEMETRY=1`, documented.

**`crabpot`** — Plugin compat testbed. Fixture-based regression tests across releases. Dashboard with "Top Discovered Issues."

### Self-hosting

**`nix-openclaw`** — Nix flake with macOS (Home Manager + launchd) and Linux (systemd user) variants. Bundled plugins + community plugins by GitHub URL. Plugin collisions documented + tool override mechanism. Dual-instance prod+dev setup.

**`openclaw-ansible`** — **Tailscale + UFW + Docker isolation by default.** Two modes: Release vs Development. Distributable as Ansible Collection. **macOS support deprecated and disabled.**

**`clawdinators`** — NixOS-on-AWS via OpenTofu + agenix. **Prime Directives**: declarative-first, no manual host edits, image-based only (no SSH, no in-place drift), self-updating. CLAWDINATORs bootstrap each other with one command.

### Meta / project ops (the novel cluster)

**`clawsweeper`** — Issue/PR triage bot. **Two lanes, never combined**: Review (proposal-only, `gpt-5.5` high reasoning, no GitHub write tokens, produces `items/<n>.md` with snapshot hash) + Apply (mutates GitHub only when stored review still valid against snapshot). Cadence: 5min for hot intake, hourly for active, daily for older PRs, weekly for stale. **Reviews fail if Codex leaves tracked or untracked changes behind.**

**`projectclownfish`** — Cluster resolution at scale. Codex harness for resolving issue clusters identified in bulk.

**`caclawphony`** — Symphony PR pipeline. States: `Triage → Todo → Review → Review Complete → Prepare → Prepare Complete → Merge → Done` plus `Request Changes → Backlog`. **GitHub is source of truth for review status.** Human gates explicit. Cluster detection via multi-signal search (`pr-plan --live`, `pr-cluster`).

**`multipass`** — Channel testing CLI. Vercel Chat SDK. **`pnpm verify` is the single quality gate**: oxlint + tsc strict + Vitest 80% coverage + oxfmt. Adapters: `loopback`, `script`, `slack`, `discord`, `matrix`, `imessage`. Modes: `probe`, `send`, `roundtrip`, `agent`. **Script adapter contract**: stdin/stdout JSON with three message shapes (`probe`, `send`, `waitForInbound`).

**`hermit`** — Discord moderation bot. Bun + Carbon (Discord) + Drizzle (SQLite). `/github`, Solved (Mod), `/say`, `/helper`, `/role`. Background: thread-create welcome, thread-length monitor (warn long, auto-close very long), automod with repost/redact + guidance, auto-publish announcements. Read-only HTTP server for ops visibility.

### Brand / community

`docs` (Mintlify-shaped + translation pipeline), `openclaw.ai` (marketing site), `community` (Discord policies, hierarchy, team leads), `voice-community`, `trust` (security/legal docs), `homebrew-tap`, `.github`, `butter.bot`, `flawd-bot` (light/empty branded auxiliary repos).

## 4. Cross-cutting techniques

### 4.1 Three-file persona

`AGENTS.md` (rules) + `SOUL.md` (personality) + `TOOLS.md` (tools). Already adopted in OmniNeko.

### 4.2 SKILL.md manifest with `requires.env`/`requires.bins`/`primaryEnv`

Plus three-axis taxonomy `family/trust/capability`. Plus backwards-compat aliases. Already adopted.

### 4.3 A2UI declarative UI fragments

Agent emits JSONL UI fragments; node renders them. Already adopted as bubble protocol.

### 4.4 Pairing-code approvals

Universal across the org for device pairing, channel DM unlock, skill approval, exec policy. Decouples trigger from approval. Already adopted.

### 4.5 Capability-scoped tokens

`operator.read`/`operator.write`. Tools fail with structured "missing scope" errors with copy-clipboard remediation. **Adopt for `omnineko-mcp`.**

### 4.6 Sandbox by session kind

`main` (full host) vs `non-main` (sandboxed). Already adopted.

### 4.7 mDNS service discovery

`_clawdbot-node._tcp` for LAN auto-discovery. Pairs with Tailscale for secure binding. **Adopt as `_omnineko-node._tcp`.**

### 4.8 Lobster typed workflow YAML

Already adopted as `.omnineko-flow.yaml`.

### 4.9 Adapter pattern (every external dep is swappable)

`acpx` adapters for backends, `multipass` for channels, `clawgo` for TTS engines. Common pattern: stdin/stdout JSON contract, language-agnostic. Already aligned with our flow design.

### 4.10 Hardened defaults

Tailscale + UFW + Docker, loopback-only, tailnet-only bridges. Defense in depth.

### 4.11 Self-update via signed feeds

Sparkle (EdDSA) for macOS apps; npm dist-tags (`latest`/`beta`/`dev`) for daemons. **Adopt Sparkle for the OmniNeko Tauri App.**

### 4.12 AI agents managing the project

Two-lane review/apply pattern with snapshot hashes. Codex with no GitHub write tokens in review lane. Mutation gated on stored review validity. **Adopt as the mandatory pattern for any future ops automation.**

### 4.13 `pnpm verify` quality gate

One command runs lints + types + tests + format + coverage. Same in CI and local. **Adopt for both `pnpm verify` and `cargo verify`.**

### 4.14 Telemetry: opt-out, minimal, documented

ClawHub: install counts only, only when `sync` runs while logged in, opt-out via env var, full doc at `docs/telemetry.md`. **OmniNeko goes stricter: zero telemetry, ever** (per `INVARIANTS.md` §1).

### 4.15 Self-bootstrap onboarding

`acpx` README has an "Agent Copypasta" block: paste into your harness → it installs acpx + the skill + reads the SKILL.md reference URL. **Adopt for OmniNeko MCP onboarding.**

## 5. What we should NOT copy

- **Lobster theming.** Their universe is crab/lobster puns. OmniNeko is neko. Don't dilute.
- **Org-wide Nix.** Barrier for non-power-users. Ship Homebrew + winget + npm + AppImage. Nix as community-maintained tap only.
- **Convex + OpenAI for skill registry.** Binds to SaaS. **Use GitHub-as-registry**: skills are repos with `SKILL.md` at root, plus a static index file regenerated by GitHub Actions.
- **Telemetry by default.** Even minimal. Per `INVARIANTS.md` §1.
- **Linear-driven PR pipeline.** Caclawphony is overkill until we have hundreds of PRs.
- **Discord-as-primary-community.** Bias to GitHub Discussions + a single Matrix room.
- **NixOS-on-AWS for self-hosting.** OmniNeko is a desktop app, not a hosted service.
- **Per-org meme bots** (`butter.bot`, `flawd-bot`). Maintenance debt.
- **ESP32 / smart-home expansion.** Out of scope; identity conflict.

## 6. New amendments to OmniNeko (incorporate when DESIGN.md is revisited)

### Amendment A — ACP as a fourth door (v1.1)

OpenClaw exposes both MCP and ACP. OmniNeko v1 ships three doors (App, MCP, Claw Node). **Add `omnineko-acp` as a v1.1 door.** Lets any ACP-aware harness (Codex, Claude Code, Pi) drive recall + screen + flows as a delegated session: `acpx omnineko 'recall yesterday's typeerror'`.

### Amendment B — mDNS discovery for `omnineko node`

Advertise `_omnineko-node._tcp` in node mode. Optional `--bind tailnet` flag for Tailscale-only. ~50 LOC + `mdns-sd` crate. Ship Week 5 (Day 24).

### Amendment C — Capability-scoped MCP tokens

Tokens carry scopes `omnineko.recall.read`, `omnineko.screen.read`, `omnineko.os.write`, `omnineko.flow.run`, `omnineko.os.shell`. Tools fail with structured "missing scope: …" errors. Borrowed from `openclaw-windows-node` Quick Send. Ship Week 3 (Day 13).

### Amendment D — `cargo verify` and `pnpm verify` quality gates

One-command meta-tasks for lints + types + tests + format + coverage. Borrowed from `multipass`. Ship Week 1 (Day 1, alongside CI matrix).

### Amendment E — Self-bootstrap copy-paste for MCP onboarding

Ship an "Agent Copypasta" block in `README.md` that any Claude Desktop / Cursor / Windsurf / Goose user can paste: installs `@omnineko/mcp`, installs the omnineko-recall skill, reads SKILL.md reference URL. Borrowed from `acpx`. Ship Week 6 (Day 28).

### Amendment F — Two-lane review/apply for any future ops automation

When OmniNeko grows enough community PRs to warrant automation, copy `clawsweeper` verbatim: review lane has GitHub-read but no write; apply lane mutates only against stored snapshot hash; reviews fail if agent leaves any tracked/untracked changes. **Document now in `INVARIANTS.md` as the mandatory pattern** so we don't accidentally invent a worse design later.

## 7. Stack-level diff table

| Need | OpenClaw | OmniNeko | Why we differ |
|---|---|---|---|
| Control plane runtime | Node 24 / Bun | Rust + Tauri 2 | OmniNeko shell is a transparent overlay |
| LLM client | Multi-provider w/ failover | Ollama-first, optional cloud (treats-gated) | Single-user pet |
| Embeddings | OpenAI `text-embedding-3-small` | `bge-small-en-v1.5` via `fastembed-rs` | Local-only invariant |
| Vector DB | Convex vector search | LanceDB embedded | No daemon, no cloud |
| Workflow shell | Lobster (Node) | Native Rust executor reading YAML | Eliminates Node dep |
| Agent protocol | MCP + ACP | MCP v1, ACP v1.1 | Phasing |
| UI push | A2UI (full) | A2UI subset (6 components) | Same wire format |
| Approvals | Pairing codes | Pairing codes (identical) | — |
| Sandbox | Docker / SSH / OpenShell | Process-level v1, Docker v1.2 | Don't require Docker day one |
| Channels | 25 messaging surfaces | None | OS-surface, not chat-surface |
| Voice | Wake words + Talk Mode | Push-to-talk Whisper v1.1 | Battery |
| Skill registry | clawhub.ai (Convex) | GitHub-as-registry + static index | Local-only invariant |
| Skill manifest | `SKILL.md` frontmatter | Same | — |
| Persona | 3-file injection | Same | — |
| Distribution | npm + Homebrew + Nix + Ansible | npm + Homebrew + winget + AppImage + community Nix tap | Avoid Nix-as-mandatory |
| Auto-update | Sparkle + npm dist-tags | Sparkle + Tauri Updater + npm dist-tags | Tauri ships its own updater |
| Auto-discovery | mDNS `_clawdbot-node._tcp` | `_omnineko-node._tcp` | — |
| LAN binding | `bridge.bind: "tailnet"` | Same option name | — |
| CI quality gate | `pnpm verify` | `pnpm verify` + `cargo verify` | Two languages |
| Telemetry | Opt-out, minimal | Zero, ever, audited | Strictly stricter |
| Issue automation | Two-lane review/apply | Same when ever needed | — |

## 8. Reading order for further study

1. `openclaw/openclaw` — README, then `docs/concepts/architecture` and `docs/reference/rpc`.
2. `openclaw/clawhub` — `docs/spec.md` + `docs/skill-format.md`. Skill manifest schema is the single most important reference.
3. `openclaw/lobster` — workflow YAML examples.
4. `openclaw/acpx` — `docs/CLI.md`. Cleanest CLI design in the org.
5. `openclaw/openclaw-windows-node` — node mode commands + exec policy + capability scopes + deep links.
6. `openclaw/clawgo` — minimal Go node showing pairing + mDNS + FIFO voice + capability flags.
7. `openclaw/multipass` — quality gate + adapter pattern + script contract.
8. `openclaw/clawsweeper` — two-lane review/apply for AI ops.

---

## What this analysis triggers in our workspace

No code yet. This file is descriptive. The six amendments in §6 will be applied to `@/Users/adi/cat-bot/DESIGN.md` and `@/Users/adi/cat-bot/ROADMAP.md` when we revisit them in a later session. Until then, this file stands as the canonical reference for "what OpenClaw does and what we learned from it."
