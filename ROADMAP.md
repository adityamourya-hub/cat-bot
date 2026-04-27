# OmniNeko — Roadmap

32-day trifecta build plan. Six weeks of parallel tracks ending in a single coordinated launch where OmniNeko ships simultaneously as a desktop App, an MCP server, and an OpenClaw skill+node. Each day has a deliverable and an acceptance criterion. The hard gate between Week 5 and Week 6 cuts any failing surface from the simultaneous launch — we do not ship three half-broken products.

Total estimate to public launch: **~32 working days**.

## Architectural premise

One Rust workspace, three thin shells over one `omnineko-core`:

- `omnineko-core` — all logic (claws, eyes, recall, brain, flows, hands, treats, manifest)
- `omnineko-app` — Tauri 2 + SolidJS shell (sprite, bubble, palette)
- `omnineko-mcp` — `rmcp` stdio + SSE server
- `omnineko-claw-node` — OpenClaw node WS client
- `omnineko-cli` — `doctor`, `approve`, `flow run`, `recall`

A `forbidden-symbols` lint forbids business logic in the shells. See `INVARIANTS.md`.

---

## Week 1 — `omnineko-core` foundations (Days 1–5)

| Day | Deliverable | Acceptance |
|---|---|---|
| 1 | Cargo workspace + pnpm workspace; CI matrix mac/win/linux × stable rustc | `cargo build --workspace` green on all three OSes; CI publishes nightly artefacts |
| 2 | `omnineko-core::claws` — Privacy Claws redactor (regex + Luhn + token shapes; optional DistilBERT) | 200 test cases incl. nested PII; zero false negatives on the seed set |
| 3 | `omnineko-core::eyes` — Screenpipe sidecar lifecycle + ad-hoc snapshot API | `eyes::snapshot()` returns OCR + active app within 1.5 s of focus change |
| 4 | `omnineko-core::recall` — LanceDB index + `fastembed-rs` (bge-small) ingest job + query API | 50 k rows ingested; top-k=10 query <50 ms p99 |
| 5 | `omnineko-core::brain` — Ollama client + 3-file persona assembler (`AGENTS.md`/`SOUL.md`/`TOOLS.md`) + A2UI JSON schema validator | Prompt against Gemma 3 4B → schema-valid JSON 100/100 runs |

## Week 2 — `omnineko-core` completion (Days 6–10)

| Day | Deliverable | Acceptance |
|---|---|---|
| 6 | `omnineko-core::flows` — `.omnineko-flow.yaml` parser + sequential executor (Lobster-shape syntax) | `flows/pdf-summarise.flow.yaml` runs end-to-end on the CLI |
| 7 | `omnineko-core::hands` — `enigo` + osascript + PowerShell + xdotool stubs | `os.open_app("VS Code")` works on macOS, Windows, Linux X11 |
| 8 | `omnineko-core::treats` — SQLite ledger + 6-digit pairing-code approval flow | Approve flow records ledger row; replay-attack rejected; codes expire in 5 min |
| 9 | `omnineko-core::manifest` — `SKILL.md` frontmatter parser + allow/deny enforcement | A skill with `deny-apps: [1Password]` blocks recall + snapshot when 1Password is foreground |
| 10 | `omnineko-cli` — `omnineko {doctor,recall,flow run,approve}` subcommands | All four commands green; `omnineko doctor` surfaces missing perms on a clean macOS VM |

## Week 3 — MCP door + skills (Days 11–15)

| Day | Deliverable | Acceptance |
|---|---|---|
| 11 | `omnineko-mcp` binary scaffold (stdio + SSE transports via `rmcp`) | Claude Desktop `claude_desktop_config.json` lists OmniNeko tools; `npx @omnineko/mcp` boots |
| 12 | Tools: `recall`, `screen.snapshot`, `summarise`, `flow.run` | All four callable from Claude Desktop, Cursor, Windsurf, Goose; valid MCP responses |
| 13 | Tools: `os.open_app`, `os.focus_window`, `os.type_text`, `os.run_shell` (treat-gated) | First call surfaces pairing code via stderr + `~/.omnineko/pending-approvals.json`; user runs `omnineko approve <code>` |
| 14 | `@omnineko/mcp` npm package with `postinstall` native-binary fetcher + Smithery registry submission | `npx @omnineko/mcp` works from clean machine; Smithery PR open |
| 15 | Five first-party `SKILL.md` skills (`whisker-memory`, `privacy-claws`, `pet-canvas`, `cross-app-runner`, `recipe-cat`) + ClawHub install scripts | All five lint-pass via `crabpot`-compatible test fixtures |

## Week 4 — App door, shell + sprite (Days 16–20)

| Day | Deliverable | Acceptance |
|---|---|---|
| 16 | Tauri 2 + SolidJS scaffold; three windows registered (`sprite`, `bubble`, `palette`) | `pnpm tauri dev` opens a 256×256 transparent always-on-top sprite window |
| 17 | `oneko.js` port (SolidJS) + `rdev` global cursor hook + window-follow physics | Cat follows cursor across all monitors with no visible lag |
| 18 | Dynamic click-through with alpha-mask hit-testing; multi-monitor coord conversion | Click on cat fires `pointerdown` in webview; click on cat-shadow pixel focuses app below; works on dual-DPI setup |
| 19 | Bubble window + A2UI renderer (text, code, button, list, image, progress) | Six demo fragments render correctly; button click round-trips action payload to `omnineko-core` |
| 20 | Drag-and-drop portal wired to `omnineko-core::flows` | Drop `~/Desktop/test.pdf` → 3-bullet summary in bubble within 5 s; URL drop stored in `research_notes` table |

## Week 5 — App polish + Claw node + flows (Days 21–25)

| Day | Deliverable | Acceptance |
|---|---|---|
| 21 | Palette window with `/recall /flows /treats /mood /approve` slash commands | All slash commands functional; hotkey `Cmd/Ctrl+Shift+\` opens palette |
| 22 | Mood state machine + animation-set selection | Mood transitions visible during a 30-min real work session; persisted in SQLite |
| 23 | Cross-App Runner sprite tween between window rects | Cat physically runs from VS Code's frame to Slack's frame on `slack-handoff.flow.yaml` |
| 24 | `omnineko-claw-node` binary (OpenClaw WS protocol: pair, `system.notify`, `screen.snapshot`, `canvas.a2ui.push`, `cat.*` extension) | Pairs with a running gateway via `openclaw devices approve <id>`; agent can call `cat.speak`, `cat.run_to`, `cat.cover_eyes` |
| 25 | Five first-party `.omnineko-flow.yaml` flows (`pdf-summarise`, `url-research`, `code-fix`, `slack-handoff`, `meeting-notes`) | Each runs identically from CLI, MCP, App, and Claw Node |

### Hard gate (end of Week 5)

Any door whose acceptance criteria fail is **cut from the simultaneous launch** and ships in v1.0.x. We do not ship three half-broken products. The gate is reviewed against this matrix:

| Door | Pass criterion |
|---|---|
| App | Days 16–23 acceptance all green on macOS + Windows |
| MCP | Days 11–15 acceptance all green; works in Claude Desktop, Cursor, Windsurf |
| Claw Node | Day 24 acceptance green against latest OpenClaw release |

## Week 6 — Distribution + onboarding (Days 26–30)

| Day | Deliverable | Acceptance |
|---|---|---|
| 26 | Tauri bundler config; macOS notarization; Windows EV signing | Signed `.dmg` + `.msi` produced by CI on tag push |
| 27 | Homebrew tap (`omnineko/tap/omnineko` cask + `omnineko` formula) + winget manifest | `brew install omnineko/tap/omnineko` works on a clean macOS VM; `winget install OmniNeko.OmniNeko` works on a clean Win11 VM |
| 28 | Marketing site (Astro) — hero demo, comparison matrix from `COMPETITION.md`, docs | Lighthouse perf ≥ 95 on `/`; matrix renders all 8 competitors |
| 29 | Onboarding wizard (perms, model bootstrap, ClawHub detection) | First-run on clean macOS VM completes without terminal; no pre-existing Ollama required |
| 30 | Beta with 5 friends across mac/win/linux; triage sprint | All P0/P1 bugs closed; zero-telemetry audit passes |

## Week 7 — Launch (Days 31–32)

| Day | Deliverable |
|---|---|
| 31 | Final QA + zero-telemetry audit (`scripts/audit-network.sh`) + network-call audit + security review |
| 32 | Coordinated launch — Show HN, Product Hunt, Twitter/X, Smithery list, ClawHub list, npm publish, Homebrew tap push, winget publish, GitHub Release with signed artefacts |

## v1 deferrals (explicitly cut to keep ~32 days)

- Multimodal model (image drops, screenshot describe) → v1.1
- Push-to-talk Whisper voice → v1.1
- Browser MCP via Playwright → v1.1
- Self-hosted ClawHub mirror → v1.2
- Whisker Network (libp2p P2P cat visits) → v2
- Wayland support → v2
- Mobile companion (read-only recall) → v2
- Mac App Store distribution → never (rejects global hooks)
- Continuous Screenpipe (vs. on-demand) → never (battery + privacy)

## Beyond v1

- **v1.1** — multimodal drops, push-to-talk voice, Playwright MCP for browser control
- **v1.2** — focus mode (cat blocks distracting apps, becomes a stern tiger), self-hosted ClawHub mirror
- **v1.3** — extended SOUL personalities (Ninja for security/clipboard, Wizard for code, Scientist for data analysis)
- **v2.0** — Whisker Network (P2P cat visits), Wayland, mobile companion

## Out of scope (will refuse PRs)

- cloud sync of any user content
- ad-supported tier or freemium gating
- "always-on" microphone capture
- proprietary tool ecosystem locked to OmniNeko (everything goes through MCP / SKILL.md / `.omnineko-flow.yaml`)
- telemetry of any kind, including "anonymous usage stats"
- bundling closed-source models in the installer
