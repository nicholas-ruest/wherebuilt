use serde::{Deserialize, Serialize};

pub const MAX_ARTIFACTS: usize = 512;
pub const MAX_BODY_BYTES: usize = 48 * 1024;
pub const MAX_CORPUS_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_QUERY_BYTES: usize = 512;
pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    Github,
    ChatExport,
    LocalManifest,
    SavedHtml,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactKind {
    Repository,
    Conversation,
    File,
    Document,
    Deployment,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactState {
    Current,
    Stale,
    Revoked,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Artifact {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub body: String,
    pub source: SourceKind,
    pub kind: ArtifactKind,
    pub canonical_ref: String,
    pub openable: bool,
    pub language: Option<String>,
    pub updated_at: u64,
    pub state: ArtifactState,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Relationship {
    pub id: String,
    pub source: String,
    pub target: String,
    pub relation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Corpus {
    pub version: u32,
    pub epoch: u64,
    pub label: String,
    pub refreshed_at: u64,
    pub artifacts: Vec<Artifact>,
    pub relationships: Vec<Relationship>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(deny_unknown_fields)]
pub struct SearchFilters {
    pub source: Option<SourceKind>,
    pub language: Option<String>,
    pub kind: Option<ArtifactKind>,
    pub updated_after: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SearchRequest {
    pub query: String,
    #[serde(default)]
    pub filters: SearchFilters,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ScoreEvidence {
    pub lexical: f64,
    pub intent: f64,
    pub metadata: f64,
    pub relationship: f64,
    pub confirmation: f64,
    pub matched_terms: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SearchResult {
    pub artifact: Artifact,
    pub score: f64,
    pub confidence: String,
    pub excerpt: String,
    pub evidence: ScoreEvidence,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GraphNode {
    pub id: String,
    pub label: String,
    pub source: SourceKind,
    pub selected: bool,
    pub stale: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct GraphEdge {
    pub source: String,
    pub target: String,
    pub relation: String,
    pub highlighted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SearchResponse {
    pub query: String,
    pub corpus_epoch: u64,
    pub source_coverage: Vec<SourceCoverage>,
    pub used_exact_fallback: bool,
    pub fallback_reason: Option<String>,
    pub searched_artifacts: usize,
    pub results: Vec<SearchResult>,
    pub graph_nodes: Vec<GraphNode>,
    pub graph_edges: Vec<GraphEdge>,
    pub rugraph_receipt: String,
    pub replay_receipt: String,
    pub clarifying_question: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SourceCoverage {
    pub source: SourceKind,
    pub artifact_count: usize,
    pub refreshed_at: u64,
    pub available: bool,
}

impl Corpus {
    pub fn validate(&self) -> Result<(), String> {
        if self.version != SCHEMA_VERSION {
            return Err(format!("unsupported corpus version {}", self.version));
        }
        if self.artifacts.len() > MAX_ARTIFACTS {
            return Err(format!("artifact limit exceeded: {}", self.artifacts.len()));
        }
        let mut ids = std::collections::BTreeSet::new();
        let mut total = 0usize;
        for artifact in &self.artifacts {
            if artifact.id.is_empty() || artifact.id.len() > 128 {
                return Err("artifact id must contain 1..=128 bytes".into());
            }
            if !ids.insert(artifact.id.clone()) {
                return Err(format!("duplicate artifact id: {}", artifact.id));
            }
            if artifact.title.is_empty() || artifact.title.len() > 256 {
                return Err(format!("invalid title for {}", artifact.id));
            }
            if artifact.body.len() > MAX_BODY_BYTES {
                return Err(format!("body limit exceeded for {}", artifact.id));
            }
            if artifact.project_id.is_empty() || artifact.project_id.len() > 128 {
                return Err(format!("invalid project id for {}", artifact.id));
            }
            if artifact
                .language
                .as_ref()
                .is_some_and(|value| value.len() > 64)
            {
                return Err(format!("language limit exceeded for {}", artifact.id));
            }
            if artifact.tags.len() > 32 || artifact.tags.iter().any(|tag| tag.len() > 64) {
                return Err(format!("tag limit exceeded for {}", artifact.id));
            }
            if !valid_reference(&artifact.canonical_ref, artifact.openable) {
                return Err(format!("invalid canonical reference for {}", artifact.id));
            }
            total = total
                .saturating_add(artifact.title.len())
                .saturating_add(artifact.body.len())
                .saturating_add(artifact.canonical_ref.len());
        }
        if total > MAX_CORPUS_BYTES {
            return Err(format!("corpus byte limit exceeded: {total}"));
        }
        for edge in &self.relationships {
            if !ids.contains(&edge.source) || !ids.contains(&edge.target) {
                return Err(format!(
                    "relationship {} references an unknown artifact",
                    edge.id
                ));
            }
            if edge.source == edge.target {
                return Err(format!("relationship {} is a self-loop", edge.id));
            }
        }
        Ok(())
    }
}

fn valid_reference(reference: &str, openable: bool) -> bool {
    if reference.is_empty() || reference.len() > 2_048 {
        return false;
    }
    if reference.starts_with("javascript:") || reference.starts_with("data:") {
        return false;
    }
    if openable {
        reference.starts_with("https://") || reference.starts_with("http://")
    } else {
        !reference.contains('\0')
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn openable_references_fail_closed() {
        assert!(valid_reference("https://github.com/ruvnet/ruflo", true));
        assert!(!valid_reference("javascript:alert(1)", true));
        assert!(!valid_reference("/Users/nick/code", true));
        assert!(valid_reference("/Users/nick/code", false));
    }
}
