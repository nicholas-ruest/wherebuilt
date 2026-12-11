import "@patternfly/elements/pf-v5-button/pf-v5-button.js";
import "@patternfly/elements/pf-v5-card/pf-v5-card.js";
import "@patternfly/elements/pf-v5-clipboard-copy/pf-v5-clipboard-copy.js";
import "@patternfly/elements/pf-v5-label/pf-v5-label.js";
import "@patternfly/elements/pf-v5-progress/pf-v5-progress.js";
import "@patternfly/elements/pf-v5-spinner/pf-v5-spinner.js";
import "./styles.css";

import init, {
  apply_feedback_json,
  benchmark_json,
  empty_overlay_json,
  import_corpus_json,
  import_github_json,
  import_saved_html_json,
  search_json,
  seed_corpus_json,
} from "../generated/wherebuilt.js";
import { fetchPublicRepository, githubError } from "./github";
import type {
  BenchmarkResult,
  Corpus,
  FeedbackOverlay,
  GraphNode,
  SearchResponse,
  SourceKind,
} from "./types";

const CORPUS_KEY = "wherebuilt.corpus.v1";
const OVERLAY_KEY = "wherebuilt.overlay.v1";
const QUERY_KEY = "wherebuilt.query.v1";
const DEFAULT_QUERY = "Where is the agent that monitors research papers and avoids duplicate ideas? I think it used SQLite.";

const mount = document.querySelector<HTMLDivElement>("#app");
if (!mount) throw new Error("Application mount is missing.");
const app: HTMLDivElement = mount;

let corpus: Corpus;
let overlay: FeedbackOverlay;
let response: SearchResponse | null = null;
let benchmark: BenchmarkResult;
let busy = false;
let notice: { kind: "success" | "danger" | "info"; text: string } | null = null;

async function boot(): Promise<void> {
  await init();
  corpus = loadStored<Corpus>(CORPUS_KEY) ?? JSON.parse(seed_corpus_json()) as Corpus;
  overlay = loadStored<FeedbackOverlay>(OVERLAY_KEY) ?? JSON.parse(empty_overlay_json()) as FeedbackOverlay;
  benchmark = JSON.parse(benchmark_json()) as BenchmarkResult;
  renderShell();
  await runSearch(localStorage.getItem(QUERY_KEY) ?? DEFAULT_QUERY, { showLoading: false, clearNotice: true });
}

function renderShell(): void {
  app.innerHTML = `
    <header class="masthead">
      <a class="brand" href="#top" aria-label="Wherebuilt home">
        <span class="brand-mark" aria-hidden="true"><i></i><i></i><i></i></span>
        <span>WHEREBUILT</span>
      </a>
      <div class="build-proof" title="Held-out benchmark status">
        <span class="proof-dot ${benchmark.passed ? "passed" : "failed"}"></span>
        Held-out ${Math.round(benchmark.candidate_top3_recall * 100)}% top-3
      </div>
    </header>
    <main id="main">
      <section class="hero" id="top" aria-labelledby="page-title">
        <p class="eyebrow">PRIVATE, LOCAL-FIRST PROJECT RECALL</p>
        <h1 id="page-title">Find the thing you built.</h1>
        <p class="lede">Search by what it did—not what you named it. Every result keeps its evidence and opens the original source when the browser safely can.</p>
        <form id="search-form" class="search-panel" role="search">
          <label for="query">What do you remember?</label>
          <div class="search-row">
            <textarea id="query" name="query" rows="2" maxlength="512" placeholder="A Rust service that summarized research and wrote to SQLite…"></textarea>
            <pf-v5-button id="search-button" type="submit">Trace it</pf-v5-button>
          </div>
          <div class="filter-row">
            <label>Source <select id="source-filter"><option value="">All connected</option><option value="github">GitHub</option><option value="chat_export">Chat exports</option><option value="local_manifest">Local manifests</option><option value="saved_html">Saved HTML</option></select></label>
            <label>Language <input id="language-filter" maxlength="32" placeholder="Any" /></label>
            <span id="corpus-label" class="corpus-label"></span>
          </div>
        </form>
      </section>

      <section class="workspace" aria-label="Search workspace">
        <aside class="source-rail" aria-labelledby="sources-title">
          <div class="section-heading"><p class="eyebrow">SEARCHED</p><h2 id="sources-title">Source coverage</h2></div>
          <div id="coverage"></div>
          <div class="rail-divider"></div>
          <h3>Add a public repository</h3>
          <label class="sr-only" for="github-repo">GitHub owner and repository</label>
          <input id="github-repo" placeholder="owner/repository" value="nicholas-ruest/worldgraph" />
          <pf-v5-button id="github-import" variant="secondary">Import with Octokit</pf-v5-button>
          <p class="microcopy">Anonymous, read-only GitHub transport. Rate limits and missing repositories fail closed.</p>
          <div class="rail-divider"></div>
          <h3>Import a local export</h3>
          <input id="file-import" type="file" accept=".json,.html,.htm,application/json,text/html" />
          <p class="microcopy">Processed locally. Invalid input keeps the last accepted corpus.</p>
          <div class="rail-actions">
            <pf-v5-button id="checkpoint" variant="secondary">Checkpoint feedback</pf-v5-button>
            <pf-v5-button id="rollback" variant="secondary">Rollback</pf-v5-button>
            <pf-v5-button id="reset" variant="plain">Reset sample</pf-v5-button>
          </div>
        </aside>

        <section class="result-column" aria-labelledby="results-title">
          <div id="notice" role="status"></div>
          <div class="section-heading result-heading">
            <div><p class="eyebrow">LIKELY ORIGINS</p><h2 id="results-title">Ranked evidence</h2></div>
            <div id="receipt" class="receipt"></div>
          </div>
          <div id="clarify"></div>
          <div id="results" aria-live="polite"></div>
        </section>

        <aside class="constellation-panel" aria-labelledby="constellation-title">
          <div class="section-heading"><p class="eyebrow">WHY IT MATCHED</p><h2 id="constellation-title">Evidence route</h2></div>
          <div id="constellation"></div>
          <details class="method-card">
            <summary>Retrieval receipt</summary>
            <p>Every search binds the corpus epoch, query, result identities, and a RuGraph snapshot receipt.</p>
            <pre id="receipt-detail"></pre>
          </details>
          <div class="benchmark-card">
            <span>Held-out gain</span><strong>+${Math.round(benchmark.top3_recall_gain * 100)} pts</strong>
            <small>${benchmark.held_out_fixtures} disjoint authored queries; fallback ${Math.round(benchmark.exact_fallback_rate * 100)}%</small>
          </div>
        </aside>
      </section>
    </main>
    <footer><span>MIT licensed</span><span>Rust/WASM owns search, evidence, state, and validation</span><a href="https://github.com/nicholas-ruest/wherebuilt">Source</a></footer>
  `;
  bindShell();
}

function bindShell(): void {
  const form = required<HTMLFormElement>("#search-form");
  const query = required<HTMLTextAreaElement>("#query");
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    void runSearch(query.value);
  });
  required<HTMLElement>("#search-button").addEventListener("click", () => void runSearch(query.value));
  required<HTMLElement>("#github-import").addEventListener("click", importGithub);
  required<HTMLInputElement>("#file-import").addEventListener("change", importFile);
  required<HTMLElement>("#checkpoint").addEventListener("click", () => updateOverlay({ action: "checkpoint", label: `checkpoint ${new Date().toISOString()}` }));
  required<HTMLElement>("#rollback").addEventListener("click", () => updateOverlay({ action: "rollback", checkpoint_id: null }));
  required<HTMLElement>("#reset").addEventListener("click", resetSample);
}

async function runSearch(
  value: string,
  options: { showLoading: boolean; clearNotice: boolean } = { showLoading: true, clearNotice: true },
): Promise<void> {
  const query = value.trim();
  const queryInput = required<HTMLTextAreaElement>("#query");
  queryInput.value = query;
  if (!query) {
    setNotice("danger", "Describe what the project did before searching.");
    return;
  }
  const sourceValue = required<HTMLSelectElement>("#source-filter").value;
  const languageValue = required<HTMLInputElement>("#language-filter").value.trim();
  const request = {
    query,
    filters: {
      source: sourceValue || null,
      language: languageValue || null,
      kind: null,
      updated_after: null,
    },
  };
  const previousResponse = response;
  if (options.clearNotice) notice = null;
  if (options.showLoading) {
    response = null;
    renderState();
    await new Promise<void>((resolve) => requestAnimationFrame(() => resolve()));
  }
  try {
    response = JSON.parse(search_json(JSON.stringify(corpus), JSON.stringify(overlay), JSON.stringify(request))) as SearchResponse;
    localStorage.setItem(QUERY_KEY, query);
    renderState();
  } catch (error: unknown) {
    response = previousResponse;
    setNotice("danger", messageOf(error));
    renderState();
  }
}

function renderState(): void {
  required<HTMLElement>("#corpus-label").textContent = `${corpus.label} · epoch ${corpus.epoch}`;
  renderNotice();
  renderCoverage();
  renderResults();
  renderConstellation();
  renderReceipt();
}

function renderCoverage(): void {
  const target = required<HTMLElement>("#coverage");
  if (!response) {
    target.innerHTML = `<pf-v5-spinner size="md" aria-label="Loading sources"></pf-v5-spinner>`;
    return;
  }
  target.innerHTML = response.source_coverage.map((item) => `
    <div class="coverage-row ${item.available ? "available" : "unavailable"}">
      <span class="source-icon ${item.source}" aria-hidden="true">${sourceGlyph(item.source)}</span>
      <span><strong>${sourceLabel(item.source)}</strong><small>${item.available ? `${item.artifact_count} indexed` : "not connected"}</small></span>
      <i title="${item.available ? "Searched" : "Unavailable"}"></i>
    </div>
  `).join("");
}

function renderResults(): void {
  const target = required<HTMLElement>("#results");
  const clarify = required<HTMLElement>("#clarify");
  if (!response) {
    target.innerHTML = `<div class="loading-card"><pf-v5-spinner aria-label="Searching"></pf-v5-spinner><span>Tracing evidence…</span></div>`;
    return;
  }
  clarify.innerHTML = response.clarifying_question
    ? `<div class="notice info">${escapeHtml(response.clarifying_question)}</div>`
    : "";
  if (response.results.length === 0) {
    target.innerHTML = `<div class="empty-card"><span aria-hidden="true">⌁</span><h3>No grounded match</h3><p>Try what it did, a technology, customer, or approximate date. No source coverage was invented.</p></div>`;
    return;
  }
  target.innerHTML = response.results.map((result, index) => {
    const artifact = result.artifact;
    const originAction = artifact.openable
      ? `<a class="origin-link" href="${escapeAttribute(artifact.canonical_ref)}" target="_blank" rel="noopener noreferrer">Open original <span aria-hidden="true">↗</span></a>`
      : `<button class="copy-origin" data-copy="${escapeAttribute(artifact.canonical_ref)}">Copy local reference</button>`;
    return `
      <article class="result-card ${index === 0 ? "best" : ""}">
        <div class="result-rank">${String(index + 1).padStart(2, "0")}</div>
        <div class="result-main">
          <div class="result-meta"><pf-v5-label color="${sourceColor(artifact.source)}">${sourceLabel(artifact.source)}</pf-v5-label><span>${escapeHtml(artifact.kind.replace("_", " "))}</span><span>${escapeHtml(artifact.language ?? "mixed")}</span></div>
          <h3>${escapeHtml(artifact.title)}</h3>
          <p>${escapeHtml(result.excerpt)}${result.excerpt.length >= 230 ? "…" : ""}</p>
          <div class="match-terms">${result.evidence.matched_terms.slice(0, 7).map((term) => `<span>${escapeHtml(term)}</span>`).join("")}</div>
          <div class="result-actions">
            ${originAction}
            <button data-feedback="confirm" data-id="${escapeAttribute(artifact.id)}">This is it</button>
            <button data-feedback="dismiss" data-id="${escapeAttribute(artifact.id)}">Not this</button>
            <button data-feedback="alias" data-id="${escapeAttribute(artifact.id)}">Add alias</button>
          </div>
        </div>
        <div class="score-orbit" style="--score:${Math.round(result.score * 100)}"><strong>${Math.round(result.score * 100)}</strong><span>${result.confidence}</span></div>
      </article>`;
  }).join("");
  target.querySelectorAll<HTMLButtonElement>("[data-feedback]").forEach((button) => button.addEventListener("click", feedbackClick));
  target.querySelectorAll<HTMLButtonElement>(".copy-origin").forEach((button) => button.addEventListener("click", () => copyText(button.dataset.copy ?? "")));
}

function renderConstellation(): void {
  const target = required<HTMLElement>("#constellation");
  if (!response || response.graph_nodes.length === 0) {
    target.innerHTML = `<div class="constellation-empty">Evidence nodes appear after a grounded search.</div>`;
    return;
  }
  const currentResponse = response;
  const width = 420;
  const height = 360;
  const centerX = width / 2;
  const centerY = height / 2;
  const positions = new Map<string, { x: number; y: number }>();
  currentResponse.graph_nodes.forEach((node, index) => {
    const angle = -Math.PI / 2 + (index * Math.PI * 2) / currentResponse.graph_nodes.length;
    const radius = node.selected ? 108 : 142;
    positions.set(node.id, { x: centerX + Math.cos(angle) * radius, y: centerY + Math.sin(angle) * radius });
  });
  const edges = currentResponse.graph_edges.map((edge) => {
    const source = positions.get(edge.source);
    const destination = positions.get(edge.target);
    if (!source || !destination) return "";
    return `<g class="graph-edge ${edge.highlighted ? "highlighted" : ""}"><line x1="${source.x}" y1="${source.y}" x2="${destination.x}" y2="${destination.y}"/><text x="${(source.x + destination.x) / 2}" y="${(source.y + destination.y) / 2}">${escapeHtml(edge.relation.replaceAll("_", " "))}</text></g>`;
  }).join("");
  const nodes = currentResponse.graph_nodes.map((node) => graphNode(node, positions.get(node.id), centerX, centerY)).join("");
  target.innerHTML = `<svg class="constellation" viewBox="0 0 ${width} ${height}" role="img" aria-labelledby="graph-title graph-desc"><title id="graph-title">Evidence route for search results</title><desc id="graph-desc">Selected result nodes and their source relationships. Animated pulses follow highlighted evidence routes.</desc><circle class="query-core" cx="${centerX}" cy="${centerY}" r="31"/><text class="query-label" x="${centerX}" y="${centerY + 4}">QUERY</text>${edges}${nodes}</svg>`;
}

function graphNode(node: GraphNode, position: { x: number; y: number } | undefined, centerX: number, centerY: number): string {
  if (!position) return "";
  const lineX = position.x + (position.x < centerX ? -10 : 10);
  const anchor = position.x < centerX ? "end" : "start";
  return `<g class="graph-node ${node.selected ? "selected" : ""} ${node.source}">
    <line class="query-tether" x1="${centerX}" y1="${centerY}" x2="${position.x}" y2="${position.y}"/>
    <circle class="node-pulse" cx="${position.x}" cy="${position.y}" r="17"/>
    <circle class="node-core" cx="${position.x}" cy="${position.y}" r="10"/>
    <text x="${lineX}" y="${position.y + 30}" text-anchor="${anchor}">${escapeHtml(shorten(node.label, 22))}</text>
  </g>`;
}

function renderReceipt(): void {
  const receipt = required<HTMLElement>("#receipt");
  const detail = required<HTMLElement>("#receipt-detail");
  if (!response) {
    receipt.textContent = "";
    detail.textContent = "";
    return;
  }
  receipt.innerHTML = `<span class="receipt-dot"></span>${response.used_exact_fallback ? "exact fallback" : "audited candidates"} · ${response.replay_receipt}`;
  const rugraph = JSON.parse(response.rugraph_receipt) as { snapshot_revision?: string; work?: number; receipt_hash?: string };
  detail.textContent = JSON.stringify({
    epoch: response.corpus_epoch,
    replay: response.replay_receipt,
    snapshot: rugraph.snapshot_revision,
    rugraph_work: rugraph.work,
    rugraph_receipt: rugraph.receipt_hash,
    fallback_reason: response.fallback_reason,
  }, null, 2);
}

async function importGithub(): Promise<void> {
  if (busy) return;
  busy = true;
  setNotice("info", "Reading public repository metadata through Octokit…");
  try {
    const value = required<HTMLInputElement>("#github-repo").value;
    const payload = await fetchPublicRepository(value);
    const next = JSON.parse(import_github_json(JSON.stringify(corpus), JSON.stringify(payload))) as Corpus;
    acceptCorpus(next);
    void runSearch(required<HTMLTextAreaElement>("#query").value, { showLoading: false, clearNotice: false });
    setNotice("success", `${payload.full_name} was added locally. Search it by intent now.`);
  } catch (error: unknown) {
    setNotice("danger", githubError(error));
  } finally {
    busy = false;
  }
}

async function importFile(event: Event): Promise<void> {
  const input = event.currentTarget;
  if (!(input instanceof HTMLInputElement) || !input.files?.[0]) return;
  const file = input.files[0];
  if (file.size > 2 * 1024 * 1024) {
    setNotice("danger", "Import exceeds the 2 MiB browser boundary. The accepted corpus was not changed.");
    input.value = "";
    return;
  }
  try {
    const text = await file.text();
    const nextJson = file.name.toLowerCase().endsWith(".json")
      ? import_corpus_json(JSON.stringify(corpus), text)
      : import_saved_html_json(JSON.stringify(corpus), file.name, text);
    acceptCorpus(JSON.parse(nextJson) as Corpus);
    void runSearch(required<HTMLTextAreaElement>("#query").value, { showLoading: false, clearNotice: false });
    setNotice("success", `${file.name} was accepted locally at epoch ${corpus.epoch}.`);
  } catch (error: unknown) {
    setNotice("danger", `${messageOf(error)} The accepted corpus was not changed.`);
  } finally {
    input.value = "";
  }
}

function feedbackClick(event: Event): void {
  const button = event.currentTarget;
  if (!(button instanceof HTMLButtonElement)) return;
  const action = button.dataset.feedback;
  const artifactId = button.dataset.id;
  if (!artifactId || !action) return;
  if (action === "alias") {
    const alias = window.prompt("What else do you call this project?");
    if (!alias) return;
    updateOverlay({ action: "add_alias", artifact_id: artifactId, alias });
  } else {
    updateOverlay({ action, artifact_id: artifactId });
  }
}

function updateOverlay(action: Record<string, unknown>): void {
  try {
    overlay = JSON.parse(apply_feedback_json(JSON.stringify(overlay), JSON.stringify(action))) as FeedbackOverlay;
    localStorage.setItem(OVERLAY_KEY, JSON.stringify(overlay));
    setNotice("success", action.action === "rollback" ? "Feedback rolled back to the last checkpoint." : "Local feedback saved. Source systems were not changed.");
    void runSearch(required<HTMLTextAreaElement>("#query").value, { showLoading: false, clearNotice: false });
  } catch (error: unknown) {
    setNotice("danger", messageOf(error));
  }
}

function resetSample(): void {
  corpus = JSON.parse(seed_corpus_json()) as Corpus;
  overlay = JSON.parse(empty_overlay_json()) as FeedbackOverlay;
  persist();
  setNotice("success", "Sample corpus and feedback were reset.");
  void runSearch(DEFAULT_QUERY, { showLoading: false, clearNotice: false });
}

function acceptCorpus(next: Corpus): void {
  corpus = next;
  persist();
}

function persist(): void {
  localStorage.setItem(CORPUS_KEY, JSON.stringify(corpus));
  localStorage.setItem(OVERLAY_KEY, JSON.stringify(overlay));
}

function setNotice(kind: "success" | "danger" | "info", text: string): void {
  notice = { kind, text };
  renderNotice();
}

function renderNotice(): void {
  const target = document.querySelector<HTMLElement>("#notice");
  if (!target) return;
  target.innerHTML = notice ? `<div class="notice ${notice.kind}">${escapeHtml(notice.text)}</div>` : "";
}

async function copyText(value: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(value);
    setNotice("success", "Reference copied. Browsers cannot open local filesystem paths without a native host.");
  } catch {
    setNotice("danger", "Clipboard access was unavailable. Select the reference from the receipt instead.");
  }
}

function loadStored<T>(key: string): T | null {
  const value = localStorage.getItem(key);
  if (!value) return null;
  try {
    return JSON.parse(value) as T;
  } catch {
    localStorage.removeItem(key);
    return null;
  }
}

function sourceLabel(source: SourceKind): string {
  return ({ github: "GitHub", chat_export: "Chat export", local_manifest: "Local manifest", saved_html: "Saved HTML" })[source];
}

function sourceGlyph(source: SourceKind): string {
  return ({ github: "GH", chat_export: "CH", local_manifest: "LF", saved_html: "HT" })[source];
}

function sourceColor(source: SourceKind): string {
  return ({ github: "blue", chat_export: "purple", local_manifest: "green", saved_html: "orange" })[source];
}

function required<T extends Element>(selector: string): T {
  const value = document.querySelector<T>(selector);
  if (!value) throw new Error(`Missing required element: ${selector}`);
  return value;
}

function escapeHtml(value: string): string {
  return value.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;").replaceAll("'", "&#039;");
}

function escapeAttribute(value: string): string {
  return escapeHtml(value).replaceAll("`", "&#096;");
}

function shorten(value: string, length: number): string {
  return value.length > length ? `${value.slice(0, length - 1)}…` : value;
}

function messageOf(error: unknown): string {
  if (error instanceof Error) return error.message;
  return String(error);
}

void boot().catch((error: unknown) => {
  app.innerHTML = `<main class="fatal"><h1>Wherebuilt could not start</h1><p>${escapeHtml(messageOf(error))}</p><p>WASM failure is explicit; no TypeScript search fallback is available.</p></main>`;
});
