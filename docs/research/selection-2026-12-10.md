# Product selection record — 2026-12-10

## Relevance gate

The build was allowed because the current-day evidence converged on an explicit product need rather than a generic hobby utility: the seven-page “Dude, Where’s My Code?” specification asks for connected project search and links to original sources; current Ruflo UI issues concern project paths and missing runtime/package locations; the authenticated GitHub account contains many recently active repositories; and the Frontier Scout identified versioned, auditable materialized state as the day’s strongest research signal.

| Concept | Who + job | Current evidence | Relevance | Composition | Verdict |
|---|---|---|---:|---:|---|
| **Wherebuilt** | Prolific builder: find an existing project from remembered intent and return to its canonical source | Same-day product specification, path/runtime issues, multi-repo activity, versioned-state research | 94/100 | 89/100 | Build |
| Bundle Lantern | Platform maintainer: diagnose optional package/runtime gaps | Same-day Ruflo UI issues #1396, #1397, #1408 | 88/100 | 86/100 | Reject: another admin/runtime console, explicitly low-value category |
| Epoch Lens | Agent-memory engineer: inspect materialized memory state and replay | Frontier Scout primary synthesis | 78/100 | 91/100 | Reject: weak concrete customer workflow; governance workbench risk |

Independent concept review returned a conditional go only after removing weak “integration by association” candidates and constraining the MVP to public GitHub plus explicit exports. The required held-out gate became the preregistration in `evidence/frontier-preregistration.json`.

## Enterprise candidate breadth

The same-day radar was evaluated across 15 projects and eight organizations before broadening for the specific architecture. Selected projects are bold.

| Organization | Candidate | Decision |
|---|---|---|
| Cloudflare | Workers SDK / Wrangler 4.173.0 | Reject: deployment toolkit, not product behavior |
| AWS | Modern Data Architecture Accelerator 1.11.0 | Reject: infrastructure mismatch |
| Microsoft | Agent Framework Go 0.4.0 | Reject: prerelease and language mismatch |
| Microsoft | Agents for .NET 1.10 | Reject: runtime mismatch |
| IBM | MCP Context Forge 1.1.3 | Reject: gateway scope exceeds local recall |
| Google | Agents CLI 1.18.0 | Reject: CLI agent, no necessary role |
| Apple | SwiftNIO 2.106.0 | Reject: language/runtime mismatch |
| AWS | SageMaker Python SDK 3.32.0 | Reject: unrelated ML control plane |
| NVIDIA | K8s Test Infrastructure 0.9.0 | Reject: operations tooling |
| Cloudflare | Workers OAuth Provider 1.4.2 | Reject: anonymous/public MVP needs no OAuth |
| NVIDIA | Model Optimizer 0.49.0 | Reject: no local model in the architecture |
| Databricks | AppKit 0.111.0 | Reject: deployment framework, not necessary |
| AWS | Durable Execution SDK for Rust 1.1.0 | Reject: no durable backend workflow |
| IBM | audit-ci 8.0.0 beta 2 | Reject: prerelease and redundant with fixed audits |
| IBM | API Connect Trawler 2.1.0 | Reject: unrelated API discovery |
| Cloudflare | **lol-html** | Select: Rust/WASM-safe bounded HTML normalization |
| GitHub | **Octokit.js** | Select: official public GitHub transport |
| Red Hat | **PatternFly Elements** | Select: accessible custom-element UI primitives |

Potential tiktoken and Linguist integrations were explicitly rejected by independent review because token counting and language heuristics did not justify a runtime dependency.

## Ruvnet candidate breadth

| Project | Fit | Decision |
|---|---|---|
| **ruGraph** | Evidence paths and immutable snapshot receipt | Direct pinned runtime dependency |
| **agenticow** | Reversible overlay/checkpoint semantics | Pinned, attributed source-derived adapter with upstream behavior tests |
| code-mesh | Distributed agent coordination | Reject: no distributed agents |
| agentdb | Vector/memory store | Reject: duplicate storage/search semantics and uncertain browser necessity |
| rudevolution | Evolutionary search | Reject: no asserted license and no customer need |
| RuLake | Data lake | Reject: excessive storage scope |
| ruv-FANN | Neural inference | Reject: fixed deterministic ranker is adequate |
| ruvector | Vector retrieval | Reject: current held-out gate passes without embedding runtime |

## Rotation and cooldown

Recent successful concepts were Idea Orchard (creative clustering), Story Current (animated prose), Loafline (proofing comparison), and Shadebound (indoor route rehearsal). Wherebuilt is a different user, job, interaction, visual metaphor, and integration composition. It uses a source constellation and evidence route, not canopy, river, proofing lens, or route map. It does not reuse recent enterprise or Ruvnet project sets.

## Frontier outcome

The 36-query held-out set was untouched during calibration. Candidate top-3 recall was 0.9722 versus baseline 0.1944, an absolute gain of 77.78 points. Exact fallback was 41.67%; canonical-link, stale-result, and replay mismatches were all zero. Invalid import preserved the accepted state. This is evidence for the frozen corpus, not a universal retrieval claim.
