# 🧭 Wherebuilt

**Find the thing you built—even when you only remember what it did.** Wherebuilt is a private, local-first project recall app for builders whose work is scattered across GitHub repositories, local manifests, chat exports, and saved HTML. It ranks remembered intent, shows why each candidate matched, and keeps a canonical source reference so the result leads back to the original rather than becoming another copy.

The immediate customer is a prolific individual builder or small engineering team. The recurring problem is costly reconstruction: a useful prototype, decision, or code path already exists, but its name and location are forgotten. Wherebuilt turns bounded exports into one browser-local corpus; it does not crawl private accounts, upload content, or pretend a browser can open arbitrary local paths.

![Wherebuilt desktop search result](docs/screenshots/desktop.png)

## Enterprise open-source integrations

| Project | Maintainer | License | Pinned release/revision | Concrete runtime role | Exact execution location | Tested success / rejection | If removed |
|---|---|---|---|---|---|---|---|
| [lol-html](https://github.com/cloudflare/lol-html) | Cloudflare | BSD-3-Clause | `688644c3a38bf3a75ee0414860918c861938a363` | Streaming active-content removal and text/link extraction for saved HTML | `src/normalize.rs` through a direct Cargo git dependency | Script/style content is removed; only `http(s)` links survive; malformed/oversize imports reject without replacing accepted state | Saved HTML connector is disabled; JSON/GitHub imports and search remain available |
| [Octokit.js](https://github.com/octokit/octokit.js) | GitHub | MIT | `5.0.7`, source revision `fa21b9e783c2aee32425abdad5eff2b6632f701b` | Anonymous, read-only public GitHub repository transport | `web/src/github.ts` | Mocked success, 404, rate-limit, and payload mapping; failures close with a visible message | Public GitHub import is disabled; local imports and seeded search remain available |
| [PatternFly Elements](https://github.com/patternfly/patternfly-elements) | Red Hat | MIT | npm `5.0.0`; release-source revision `73b238911e9fd2ca4775136024d32179bfe51c14` | Accessible buttons, labels, progress/spinner primitives | `web/src/main.ts` and Shadow DOM at runtime | Desktop/mobile keyboard journeys render custom elements without console errors | Controls fall back only after an explicit UI replacement; search engine is unaffected |

## Ruvnet integrations

| Project | Maintainer | License | Pinned revision | Concrete runtime role | Exact execution location | Tested success / rejection | If removed |
|---|---|---|---|---|---|---|---|
| [ruGraph](https://github.com/ruvnet/ruGraph) | Ruvnet | MIT | `d66d976c0ba8fa792fcf024c2a07b51480e4fbf1` | Parses and executes the bounded evidence-route graph and produces a snapshot-bound receipt | `src/graph.rs` through the direct `ruvector-language` Cargo dependency | Valid route produces a stable receipt; unknown seeds reject | Results still rank, but evidence graph and graph receipt are unavailable |
| [agenticow](https://github.com/ruvnet/agenticow) | Ruvnet | MIT | `a6467863e250371562c2e0c83f5f993459607746` | Source-derived reversible feedback branch: parent read-through, child override, tombstone, checkpoint, diff, rollback | `src/integrations/agenticow.rs` | Upstream-behavior fixtures cover override, delete, checkpoint, rollback, and deterministic diff | Feedback becomes session-only; imported corpus remains usable |

The AgenticOW adapter is an attributed reimplementation of selected semantics, not a claim that its Python runtime, RVF format, performance, or complete product is embedded. Every dependency is public, license-checked, pinned, necessary, and visible in the actual execution path.

## How it works

![Animated source normalization](docs/assets/01-source-normalization.svg)

1. Import a bounded JSON export, saved HTML file, or a public GitHub repository. Parsing happens locally. Invalid input preserves the last accepted corpus.
2. Enter remembered intent. Rust/WASM expands bounded terms, scores metadata and relationships, audits candidates, and falls back to exact matching when needed.
3. Inspect ranked evidence and the RuGraph route. A GitHub URL opens in a new tab; local and chat references are display/copy only.
4. Confirm, dismiss, or alias a result. The local feedback branch can be checkpointed and rolled back.

![Animated audited retrieval](docs/assets/02-search-fallback.svg)

![Animated evidence route](docs/assets/03-evidence-route.svg)

![Animated reversible feedback](docs/assets/04-feedback-branch.svg)

## Frontier result

The 2026-12-10 preregistered hypothesis was: a bounded evidence-aware retriever must beat title-token matching by at least 15 percentage points on 36 disjoint authored queries, reach top-3 recall of at least 0.85, expose no stale/revoked artifacts, produce no canonical-link or replay mismatch, and use exact fallback on no more than 45% of queries.

| Measure | Held-out result | Gate |
|---|---:|---:|
| Candidate top-3 recall | 0.9722 | ≥ 0.85 |
| Baseline top-3 recall | 0.1944 | reference |
| Absolute gain | +77.78 points | ≥ +15 points |
| Exact fallback rate | 41.67% | ≤ 45% |
| Canonical / stale / replay mismatches | 0 / 0 / 0 | all 0 |

Calibration has 12 separate queries; held-out evaluation has 36. The benchmark fixtures, preregistration, and replay receipts are checked into `evidence/`. This result supports the fixed corpus only; it is not a general search-quality claim.

## Architecture and trust boundary

```text
public GitHub ─ Octokit ─┐
chat/local JSON ─────────┼─ bounded Rust validation ─ immutable corpus snapshot
saved HTML ─ lol-html ───┘                       │
                                                 ├─ Rust rank + audit + exact fallback
                                                 ├─ ruGraph evidence receipt
                                                 └─ AgenticOW-derived feedback branch
                                                              │
                                         TypeScript presentation + localStorage persistence
```

Rust owns parsing, validation, search, evidence, graph construction, feedback state, benchmark logic, and WASM serialization. TypeScript owns DOM rendering, user events, file selection, Octokit transport, and browser persistence. There is no TypeScript search fallback.

Privacy and security boundaries:

- No backend, analytics, telemetry, tokens, or content upload.
- Anonymous Octokit requests can access public repositories only and are subject to GitHub rate limits.
- Saved HTML is normalized with active content stripped; file size, record count, string length, and relationship count are bounded.
- Canonical links are restricted to safe `http(s)` destinations. Local references are never treated as browser-openable URLs.
- Content Security Policy and dependency audits are part of the fixed gate. Browser storage is not encryption; anyone with access to the browser profile may read it.

See [`docs/ADR-001-wherebuilt.md`](docs/ADR-001-wherebuilt.md) for invariants and [`docs/research/selection-2026-12-10.md`](docs/research/selection-2026-12-10.md) for concept selection and rotation evidence.

## Run it

Prerequisites: Rust `1.99.1`, target `wasm32-unknown-unknown`, `wasm-pack 0.15.1`, Node.js 24, and npm 11.

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --version 0.15.1 --locked
npm ci
npm run dev
```

Open the printed local URL. The seeded corpus is immediately searchable; importing files or a public repository is optional.

## Fixed validation

```bash
./scripts/validate.sh
```

The gate runs formatting, clippy with warnings denied, Rust tests/build/docs and package-manifest preview, unsafe-code scan, Rust advisory audit, clean npm install, WASM generation, TypeScript typecheck, ESLint, unit tests, production build, production dependency audit, interface drift, the frozen held-out benchmark, Playwright desktop/mobile journeys, SVG validation, and language-inventory drift. The crate is intentionally non-publishable because the required Ruvnet dependency is pinned to an unreleased git revision.

Run individual evidence checks with:

```bash
./scripts/benchmark.sh
./scripts/contract-drift.sh
./scripts/language-inventory.sh
```

## Language inventory

The reproducible inventory is generated into `evidence/language-inventory.json`. Handwritten domain and application semantics are Rust; TypeScript is presentation, transport, and test code. Generated WASM glue, vendored dependencies, build output, fixtures, documentation, and CSS are reported separately and excluded from the Rust ownership ratio.

## Limits and non-claims

- This is project recall, not a general desktop indexer, private-account crawler, or source-of-truth replacement.
- It cannot open arbitrary local file paths from a hosted browser; it displays and copies them.
- Public GitHub imports fetch repository metadata and a bounded root tree/readme, not every branch or file.
- Search quality is measured on a small authored corpus; different organizations need their own fixtures.
- The feedback branch is local and single-user; it is not a collaborative CRDT or full AgenticOW/RVF integration.
- A clean production audit does not imply the absence of all supply-chain risk.

MIT licensed. Built as a daily full-application relevance gate on 2026-12-10.
