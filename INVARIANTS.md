# OmniNeko — Engineering Invariants

Seven non-negotiable rules the codebase enforces forever. Each invariant is a constraint, not a feature: it has a CI lint or runtime assertion that fails the build when violated. We ship these because the alternative — promising privacy, repeatability, and architectural cleanliness in a `CONTRIBUTING.md` and trusting humans not to break them — does not work.

## Invariant 1 — Zero telemetry

**Rule.** No code in this repository may make a network request to an analytics, error-reporting, crash-reporting, or feature-flag service. No `anonymous_usage_stats` opt-out, no Sentry, no Mixpanel, no segment.io, no PostHog, no LaunchDarkly, no `tauri-plugin-updater` against an opaque endpoint.

**Enforcement.**
- CI lint `cargo deny advisories` with a custom `bans` rule listing forbidden crates: `sentry`, `sentry-anyhow`, `sentry-tracing`, `posthog-rs`, `mixpanel-rs`, `segment`, `aptabase`, `analytics-next`.
- A `scripts/audit-network.sh` script greps the source tree for hardcoded hosts and flags anything not in `crates/omnineko-core/src/allowlist.rs`. Allowlisted hosts: `127.0.0.1`, `localhost`, the user's configured Ollama host, the user's configured OpenClaw gateway, an explicit user-configured cloud provider (only after a treats-paid opt-in).
- The script runs in CI on every PR. PR fails red if any non-allowlisted host is found.

**Failure mode if violated.** Trust evaporates. Rewind, Recall, Pieces have all eaten public reputation hits over telemetry that "wasn't supposed to leave the device." We never get to make that mistake.

**Reference.** `scripts/audit-network.sh`, `crates/omnineko-core/src/allowlist.rs`, `.github/workflows/ci.yml` job `audit-network`.

## Invariant 2 — Encrypted at rest

**Rule.** Every persistent store containing user-derived data is encrypted at rest using a key held in the OS-native keychain. This includes the SQLite event log, the LanceDB embeddings, the Screenpipe OCR cache, the treats ledger, and the research notes table.

**Enforcement.**
- SQLite via SQLCipher (`rusqlite` with the `sqlcipher` feature flag).
- Key stored in macOS Keychain via `security-framework`, Windows DPAPI via `windows-security`, Linux libsecret via `secret-service`.
- Startup assertion: `omnineko-core::storage::ensure_encrypted()` panics if any database file is opened without a key.
- A `omnineko doctor` check verifies that every store under `~/.omnineko/` is encrypted; reports the keychain entry id; offers a one-shot `omnineko rekey` flow.

**Failure mode if violated.** A stolen laptop hands an attacker your last 90 days of OCR'd screen content. With encryption, they get noise.

**Reference.** `crates/omnineko-core/src/storage/encryption.rs`, `crates/omnineko-cli/src/doctor.rs::check_encryption`.

## Invariant 3 — Pre-inference redaction

**Rule.** Privacy Claws runs *before* the LLM prompt is constructed. Not after. Not optionally. Not "in user-configurable mode." Redaction is the first thing every snapshot, drop, recall result, and bubble payload sees.

**Enforcement.**
- All LLM-bound text flows through `omnineko-core::brain::pre_send(text: &str) -> RedactedText`. Constructing a prompt without calling `pre_send` is a type error: `Brain::chat` accepts only `RedactedText`, not `&str` or `String`.
- A `forbidden-symbols` lint at CI build time walks the AST of all four shells (`omnineko-app`, `omnineko-mcp`, `omnineko-claw-node`, `omnineko-cli`) and rejects any direct call to `reqwest::Client` against the Ollama / cloud endpoint that does not originate inside `omnineko-core::brain::*`.
- Property test: 10 000 randomized snapshots containing labelled PII. Test fails if any redaction is missed.

**Failure mode if violated.** A user's API key, password, or medical info gets embedded into the LanceDB index, and when they later ask "what was I doing yesterday at 3pm" the model emits the secret. Rewind shipped a similar bug in 2024.

**Reference.** `crates/omnineko-core/src/brain/pre_send.rs`, `crates/omnineko-core/src/brain/types.rs::RedactedText`, `tests/redaction_fuzz.rs`.

## Invariant 4 — Air-gapped default

**Rule.** Out of the box, OmniNeko works with no internet connection. The default brain is local Ollama. The default embedding model is local `bge-small`. The default LLM is `gemma3:4b-q4_K_M`. The default speech model is `whisper.cpp` `tiny.en` (when v1.1 ships voice).

**Enforcement.**
- The first-run wizard never asks for an API key. The "cloud provider" option is hidden behind an "advanced" toggle that requires the user to spend treats to unlock.
- A boot-time check: if the user has explicitly configured a cloud provider but Ollama is unavailable, the cat falls asleep instead of silently routing to the cloud. Log says: `Brain offline. Cat resting until local model returns.`
- An integration test runs the entire test suite with `iptables -A OUTPUT -j DROP` (Linux) / `pfctl` (macOS) to prove that nothing crashes when offline.

**Failure mode if violated.** A user on a plane / in a SCIF / on a sensitive corporate network installs OmniNeko expecting local-only and discovers their screen content is being POSTed to an OpenAI endpoint.

**Reference.** `crates/omnineko-core/src/brain/router.rs::default_provider()`, `tests/integration/offline.rs`.

## Invariant 5 — Reproducible builds

**Rule.** `cargo build --release --workspace` produces byte-identical artefacts on any reference machine, modulo timestamps in the binary's metadata section. Two clean clones at the same git SHA must produce the same hash.

**Enforcement.**
- `Cargo.lock` is committed and verified.
- All build dependencies pin to exact versions (`=1.2.3`, not `^1.2`).
- CI matrix builds on macOS, Windows, and Linux at every PR; computes SHA256 of stripped binaries; uploads to a GitHub Release on tag push. The hashes appear in the release notes.
- A `scripts/verify-reproducible.sh` does a clean clone, builds, and compares hashes against the published values.

**Failure mode if violated.** Users cannot verify they are running the same binary as the audit. Reproducibility is the only thing that turns "no telemetry" into a checkable claim.

**Reference.** `Cargo.toml::[workspace.dependencies]` (pinned), `.github/workflows/release.yml` step `compute-hashes`, `scripts/verify-reproducible.sh`.

## Invariant 6 — No business logic in shells

**Rule.** The four shell crates (`omnineko-app`, `omnineko-mcp`, `omnineko-claw-node`, `omnineko-cli`) contain only transport and presentation. All business logic lives in `omnineko-core`. A shell that needs new logic must add it to `omnineko-core` first, then call it.

**Enforcement.**
- A custom `dylint` rule `forbidden-symbols-in-shells` walks the AST of each shell crate and forbids:
  - direct file I/O outside the user's chosen workspace
  - direct DB I/O (must go through `omnineko-core::storage`)
  - direct LLM calls (must go through `omnineko-core::brain`)
  - direct redaction or PII regex (must go through `omnineko-core::claws`)
  - direct flow execution (must go through `omnineko-core::flows`)
- The lint runs as a `clippy::deny(warnings)` step in CI.
- Architectural decision record: `docs/adr/0001-three-door-architecture.md` documents *why* this matters and what to do if you genuinely need an exception (you don't).

**Failure mode if violated.** The MCP server gains a tiny convenience feature that the App doesn't have. Six months later someone adds the same feature to the App, slightly differently. A year later we have three subtly-incompatible recall implementations and bug reports that don't reproduce across surfaces. This is how every "platform" project rots.

**Reference.** `dylint/forbidden-symbols-in-shells/src/lib.rs`, `.cargo/config.toml::[lints]`, `docs/adr/0001-three-door-architecture.md`.

## Invariant 7 — Workflow files are version-controllable

**Rule.** The only persistent representation of a multi-step plan is a `.omnineko-flow.yaml` file. No proprietary binary state, no opaque "saved automation" blob in a database, no JSON dump of internal types.

**Enforcement.**
- The `.omnineko-flow.yaml` schema is published in `docs/schema/flow.schema.json`. CI validates every file in `flows/` against it.
- The flow executor refuses to load any flow representation other than YAML on disk. Even when the brain emits a Plan, it is serialized as YAML before execution; the executor reads YAML.
- `omnineko flow run --dry-run path/to/flow.yaml` prints the resolved plan as YAML; this output is git-diffable.
- A round-trip test loads every flow in `flows/`, serialises, re-parses, and asserts byte-equality after canonical formatting.

**Failure mode if violated.** Users cannot share workflows in git, cannot review what the agent is about to do in a PR, cannot audit what was executed last Tuesday. Cursor Rules and Claude Skills succeed because they are plain text in your repo. Our flows must be the same.

**Reference.** `crates/omnineko-core/src/flows/yaml.rs`, `docs/schema/flow.schema.json`, `tests/flow_roundtrip.rs`.

---

## How to add or change an invariant

These rules are not infinite. If you have a strong argument for adding an eighth or relaxing one of the existing seven, open an ADR in `docs/adr/`. The ADR must:

1. Quote the invariant verbatim.
2. State the proposed change.
3. Show a real example where the current rule causes more harm than good.
4. Propose the new enforcement mechanism (lint, test, runtime assertion).
5. Get sign-off from at least two maintainers in writing on the PR.

Verbal agreement, slack messages, "we discussed this," and "obvious in retrospect" do not count. The reason these rules survive contact with feature pressure is that bypassing them is always more expensive than doing the right thing.

## CI checklist

Every PR runs:

```
cargo deny check                    # Invariant 1: deny banned crates
scripts/audit-network.sh            # Invariant 1: deny non-allowlisted hosts
cargo test -p omnineko-core         # Invariant 2-4: encryption, redaction, offline
scripts/verify-reproducible.sh      # Invariant 5: byte-identical artefacts
cargo dylint --workspace            # Invariant 6: forbidden symbols in shells
cargo test --test flow_roundtrip    # Invariant 7: YAML round-trip
```

A PR that does not pass all six is not merged. There are no exceptions, including for the maintainers.
