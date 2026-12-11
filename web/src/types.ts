export type SourceKind = "github" | "chat_export" | "local_manifest" | "saved_html";
export type ArtifactKind = "repository" | "conversation" | "file" | "document" | "deployment";

export interface Artifact {
  id: string;
  project_id: string;
  title: string;
  body: string;
  source: SourceKind;
  kind: ArtifactKind;
  canonical_ref: string;
  openable: boolean;
  language: string | null;
  updated_at: number;
  state: "current" | "stale" | "revoked";
  tags: string[];
}

export interface Corpus {
  version: number;
  epoch: number;
  label: string;
  refreshed_at: number;
  artifacts: Artifact[];
  relationships: Array<{ id: string; source: string; target: string; relation: string }>;
}

export interface FeedbackOverlay {
  base: Record<string, Feedback>;
  child: Record<string, Feedback>;
  tombstones: string[];
  checkpoints: Array<{ id: string; label: string }>;
}

interface Feedback {
  aliases: string[];
  confirmed: boolean;
  dismissed: boolean;
}

export interface SearchResponse {
  query: string;
  corpus_epoch: number;
  source_coverage: Array<{
    source: SourceKind;
    artifact_count: number;
    refreshed_at: number;
    available: boolean;
  }>;
  used_exact_fallback: boolean;
  fallback_reason: string | null;
  searched_artifacts: number;
  results: SearchResult[];
  graph_nodes: GraphNode[];
  graph_edges: GraphEdge[];
  rugraph_receipt: string;
  replay_receipt: string;
  clarifying_question: string | null;
}

export interface SearchResult {
  artifact: Artifact;
  score: number;
  confidence: string;
  excerpt: string;
  evidence: {
    lexical: number;
    intent: number;
    metadata: number;
    relationship: number;
    confirmation: number;
    matched_terms: string[];
  };
}

export interface GraphNode {
  id: string;
  label: string;
  source: SourceKind;
  selected: boolean;
  stale: boolean;
}

export interface GraphEdge {
  source: string;
  target: string;
  relation: string;
  highlighted: boolean;
}

export interface BenchmarkResult {
  calibration_fixtures: number;
  held_out_fixtures: number;
  baseline_top3_recall: number;
  candidate_top3_recall: number;
  top3_recall_gain: number;
  exact_fallback_rate: number;
  passed: boolean;
}

export interface GithubPayload {
  full_name: string;
  html_url: string;
  description: string | null;
  language: string | null;
  updated_at: string;
  readme: string | null;
  topics: string[];
}
