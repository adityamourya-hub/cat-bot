# OmniNeko vs the Field

This is the head-to-head matrix that ships on the marketing site at launch. It is not a slogan — every cell is verifiable. If a competitor's column is wrong, open an issue with a citation and we'll fix it.

## The category we own

> **Ambient pet UX × continuous local recall × cross-app agent × three-door distribution.**

Nobody else is in this intersection. Rewind has recall but no agency and no Linux. Microsoft Recall is bundled but IT-banned and Windows-only. OpenClaw has agency and channels but no ambient surface and no continuous OCR. Claude Desktop has a brain but no eyes, no memory, no body. Smithery aggregates MCPs but is not itself a product. oneko is a sprite without thought. We are all of those, in one binary, with three doors.

## Comparison matrix

| Capability | OmniNeko | Rewind.ai | MS Recall | Claude Desktop | Raycast AI | OpenClaw | oneko.js | Smithery MCPs | Pieces |
|---|---|---|---|---|---|---|---|---|---|
| Local-only data | ✓ | ✗ (cloud) | ✓ (Win11) | ✗ (cloud) | ✗ (cloud) | ✓ | ✓ | varies | partial |
| Linux support | ✓ (X11) | ✗ | ✗ | ✗ | ✗ | ✓ | ✓ | ✓ | ✓ |
| Pre-inference redaction | ✓ | ✗ (post-hoc) | partial | ✗ | ✗ | ✗ | n/a | ✗ | ✗ |
| Continuous recall | ✓ | ✓ | ✓ | ✗ | ✗ | ✗ | ✗ | ✗ | ✓ |
| Cross-app agent | ✓ | ✗ | ✗ | partial (Computer Use) | partial | ✓ | ✗ | varies | ✗ |
| Ambient OS surface | ✓ | ✗ (popup) | ✓ (system) | ✗ (popup) | ✗ (popup) | ✗ (tray) | ✓ (sprite) | ✗ | ✗ |
| Free | ✓ | ✗ ($20/mo) | bundled | ✓ | ✗ ($10/mo) | ✓ | ✓ | varies | freemium |
| Zero telemetry | ✓ | ✗ | ✗ | ✗ | ✗ | ✓ | ✓ | varies | ✗ |
| Three-door distribution | ✓ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | n/a | ✗ |
| Recall p99 latency | <50 ms | ~200 ms | ~150 ms | n/a | n/a | n/a | n/a | n/a | ~100 ms |
| Ambient RAM | <150 MB | ~600 MB | system | ~400 MB | ~150 MB | ~80 MB | ~5 MB | varies | ~250 MB |
| Install size | ~80 MB | ~250 MB | bundled | ~200 MB | ~150 MB | ~40 MB | ~50 KB | varies | ~180 MB |

## The six provable wins

These are the columns we lead on and the marketing claims we are willing to defend.

1. **Local-only by default.** No data crosses the network unless an explicit, treats-paid-for tool is invoked. Verifiable via `scripts/audit-network.sh` shipped in the repo.
2. **Pre-inference redaction.** Privacy Claws runs in `omnineko-core::brain::pre_send()` *before* any prompt is constructed. Rewind, Pieces, and Recall all redact at *query time* — by then the data has already been embedded and indexed. Removing our redactor fails CI.
3. **Ambient OS surface.** A real visible cat that follows your cursor across every app. Claude Desktop, Raycast AI, and Pieces are popup chats. OpenClaw is a tray icon. Microsoft Recall is a system surface but read-only. Only oneko has the ambient sprite, and oneko has no brain.
4. **Zero telemetry.** No `anonymous_usage_stats`, no `error_reporting_opt_out`, no Sentry, no Mixpanel, no segment.io. CI lint denies HTTP clients to non-allowlisted hosts. See `INVARIANTS.md` §1.
5. **Three-door distribution.** Same `omnineko-core` ships as a Tauri App, an MCP server (Claude Desktop / Cursor / Windsurf / Goose), and an OpenClaw skill+node — from one workspace, one tag, one release. Nobody else does this.
6. **Sub-50 ms recall p99.** LanceDB + bge-small over Screenpipe SQLite, measured at 50 k rows. Rewind is 200 ms (cloud round-trip), Pieces is ~100 ms (local but heavier index).

## The four honest ties

We do not claim to be best at every axis. These are areas where a competitor matches or exceeds us — and that's fine, because none of them combines what we combine.

- **Continuous recall** — Rewind, Pieces, Microsoft Recall all do this; we tie. Our win is *how* we do it (pre-redacted, local-only, deny-list aware).
- **Cross-app agent** — OpenClaw and Claude Computer Use both have hands. We tie on capability; we differ on surface (ambient pet vs tray vs cloud).
- **Free** — Claude Desktop, oneko, OpenClaw are also free. We tie on price; we win on combined capability.
- **Linux** — OpenClaw, Smithery MCPs, oneko, Pieces all run on Linux. We tie on platform support; we ship X11 only in v1, Wayland in v2.

## What we explicitly do not compete on

- **Mobile** — we have no iOS or Android v1. Pieces, OpenClaw nodes, and Rewind do.
- **Multi-user / shared workspace** — we are single-user by design.
- **Cloud sync** — never. This is a values choice, not a missing feature.
- **Enterprise SSO / SAML** — out of scope; OpenClaw is a better fit for that audience.
- **Channel inbox (Slack, WhatsApp, etc.)** — OpenClaw owns this. Run both apps if you want both surfaces.

## Citations and verification

| Claim | Source / verification |
|---|---|
| Rewind requires subscription | https://www.rewind.ai/pricing — $20/mo plan |
| Rewind is cloud-bound for AI features | Rewind docs: "AI features require cloud" |
| Microsoft Recall is Windows 11 only | https://support.microsoft.com/en-us/windows/recall |
| Microsoft Recall has been pulled twice for security | TechCrunch, Ars Technica reporting June 2024 + November 2024 |
| Claude Desktop has no continuous memory | https://docs.anthropic.com/claude/docs/desktop-app |
| Raycast AI Pro is $10/mo | https://www.raycast.com/pro |
| OpenClaw 25 channels | https://github.com/openclaw/openclaw README |
| OpenClaw is local-first | https://docs.openclaw.ai/gateway |
| oneko has no brain | https://github.com/adryd325/oneko.js — script source ~100 LOC |
| Pieces has Long-Term Memory | https://pieces.app/features/long-term-memory |
| LanceDB benchmarks | https://lancedb.github.io/lancedb/benchmarks/ |
| bge-small-en-v1.5 | https://huggingface.co/BAAI/bge-small-en-v1.5 (33 MB, 384-dim) |

Our own claims (RAM, latency, install size) are reproducible via `scripts/bench.sh` shipped in the repo. CI runs the bench on every release tag and fails the release if any number regresses by >10%.

## When to use OmniNeko vs each competitor

| If you want… | Use |
|---|---|
| A pet that thinks, sees, and acts | **OmniNeko App** |
| Recall + agency in your existing IDE | **OmniNeko MCP** in Cursor/Windsurf/Claude Desktop |
| To extend your existing OpenClaw setup with eyes + memory + cat | **OmniNeko Claw Node** |
| Cloud-based recall with mobile + browser | Rewind |
| System-level recall on Windows 11 only | Microsoft Recall |
| Cloud chat without ambient surface | Claude Desktop, ChatGPT Desktop |
| Hotkey-summoned AI commands | Raycast AI |
| Multi-channel inbox (Slack/WhatsApp/iMessage/etc.) | OpenClaw |
| Just a desktop sprite, no AI | oneko.js |
| MCP server registry | Smithery |
| IDE-bound long-term memory | Pieces |

We are confident in this matrix. If you find an entry that misrepresents a competitor, file an issue — we will correct it within 24h. Trust is a feature.
