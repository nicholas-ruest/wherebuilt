# ADR-001: Evidence-bound local project recall

- Status: accepted
- Date: 2026-12-10
- Decision owner: Wherebuilt

## Context

The 2026-12-10 “Dude, Where’s My Code?” specification describes a repeated builder problem: useful work is distributed across repositories, local folders, and AI conversations, while later recall begins with intent rather than a filename. Current evidence included the seven-page specification, multiple same-day Ruflo UI issues around project paths and runtime retrieval, an active multi-repository account, and the Frontier Scout’s versioned materialized-state finding.

## Decision

Build a bounded, browser-local Rust/WASM application. Imports create an immutable validated corpus snapshot. Search produces ranked evidence plus a replay receipt. Feedback is a separate reversible overlay. TypeScript is a presentation/transport shell and does not implement domain fallback behavior.

## Interfaces

- `seed_corpus_json() -> JSON CorpusState`
- `search_json(corpus, overlay, query, source, language) -> JSON SearchResponse`
- `import_corpus_json(current, incoming) -> JSON Corpus`
- `import_github_json(current, payload) -> JSON Corpus`
- `import_saved_html_json(current, name, html) -> JSON Corpus`
- `apply_feedback_json(overlay, action) -> JSON Overlay`
- `overlay_diff_json(overlay) -> JSON Diff`
- `benchmark_json() -> JSON BenchmarkReport`

The generated TypeScript declarations and checked presentation types are compared by `scripts/contract-drift.sh`.

## Invariants

1. Invalid or oversized import never replaces the accepted corpus.
2. Revoked or stale records never appear in results.
3. Every openable result has an `http(s)` canonical reference; local/chat references are display/copy only.
4. A search response identifies its corpus snapshot, query digest, ranking method, and graph receipt.
5. Feedback does not mutate the imported corpus and supports deterministic checkpoint/rollback.
6. Search, evidence, graph construction, state transition, and validation execute in compiled Rust/WASM.
7. All loops and input collections are bounded; unknown graph seeds fail closed.

## Composition

- Cloudflare `lol-html` is the saved-HTML normalization boundary.
- GitHub Octokit transports anonymous public repository metadata.
- Red Hat PatternFly Elements supplies accessible UI primitives.
- Ruvnet ruGraph executes the evidence graph program.
- A source-derived AgenticOW adapter supplies explicit reversible overlay semantics. It is not represented as native upstream execution or RVF compatibility.

Removing a connector removes only its capability. Core seeded/local JSON search continues if lol-html, Octokit, or PatternFly is unavailable; evidence receipts are explicitly unavailable without ruGraph; feedback becomes session-only without the overlay adapter.

## Privacy and security

The app has no server. Browser `localStorage` contains accepted imports and feedback and must be treated as readable profile data, not encrypted storage. GitHub access is anonymous and public-only. HTML active content is removed before extraction. Canonical schemes, input sizes, record counts, strings, and graph edges are validated. CSP blocks unexpected network/script origins in the deployed artifact.

## Research decision

The held-out evaluation was preregistered before tuning. Success required 36 disjoint queries, top-3 recall ≥ 0.85, ≥ 15-point improvement over title-token matching, zero canonical/stale/replay mismatches, exact fallback ≤ 45%, and preservation after invalid import. The fixed result was 0.9722 recall, +77.78 points, zero mismatches, 41.67% fallback, and preservation passed.

## Alternatives rejected

- A runtime/admin “Bundle Lantern” console had evidence but violated the user’s repeated preference against another operations dashboard.
- “Epoch Lens” for memory-state governance was technically current but lacked a clear customer workflow and risked becoming a research workbench.
- A general desktop crawler would require broad filesystem credentials and an indexing daemon, exceeding the bounded daily-build contract.
- TypeScript-only search would violate Rust ownership and create a second semantics path.

## Consequences

The app is useful immediately with seeded data and explicit exports, but it does not silently ingest private accounts. Hosted deployment cannot open local paths. Search evidence is reproducible and inspectable, while corpus quality remains the user’s responsibility.
