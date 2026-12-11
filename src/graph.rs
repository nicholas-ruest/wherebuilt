use crate::model::{ArtifactState, Corpus, GraphEdge, GraphNode, SearchResult};
use ruvector_language::{Context, Edge, Effect, Node, Observation, Snapshot, parser, runtime};
use std::collections::{BTreeMap, BTreeSet};

const PROGRAM_TEMPLATE: &str = r#"
program wherebuilt_evidence {
  effect graph.read;
  effect decision.emit;
  budget 80000;
  let origin = select ["__SEED__"];
  let related = traverse origin "RELATED_TO" depth 2;
  let canonical = observe related "CanonicalOrigin" within 315360000;
  let decisions = assess canonical;
  emit decisions;
}
"#;

pub fn evidence_receipt(corpus: &Corpus, seed_id: Option<&str>) -> Result<String, String> {
    let seed = seed_id
        .or_else(|| {
            corpus
                .artifacts
                .first()
                .map(|artifact| artifact.id.as_str())
        })
        .ok_or_else(|| "cannot build an evidence receipt for an empty corpus".to_owned())?;
    let source = PROGRAM_TEMPLATE.replace("__SEED__", seed);
    let program = parser::parse(&source).map_err(|error| format!("RuGraph program: {error}"))?;
    let now = 2_026_121_000_u64;
    let snapshot = Snapshot {
        version: 1,
        revision: format!("wherebuilt-epoch-{}", corpus.epoch),
        nodes: corpus
            .artifacts
            .iter()
            .map(|artifact| Node {
                id: artifact.id.clone(),
                label: "Artifact".into(),
                properties: BTreeMap::from([
                    (
                        "title".into(),
                        serde_json::Value::String(artifact.title.clone()),
                    ),
                    (
                        "canonical_ref".into(),
                        serde_json::Value::String(artifact.canonical_ref.clone()),
                    ),
                ]),
                vector: None,
            })
            .collect(),
        edges: corpus
            .relationships
            .iter()
            .map(|edge| Edge {
                id: edge.id.clone(),
                source: edge.source.clone(),
                target: edge.target.clone(),
                relation: "RELATED_TO".into(),
            })
            .collect(),
        observations: corpus
            .artifacts
            .iter()
            .filter(|artifact| artifact.state == ArtifactState::Current)
            .map(|artifact| Observation {
                id: format!("origin-{}", artifact.id),
                subject: artifact.id.clone(),
                predicate: "CanonicalOrigin".into(),
                value: true,
                source: artifact.canonical_ref.clone(),
                observed_at: now.saturating_sub(1),
                expires_at: now.saturating_add(315_360_000),
            })
            .collect(),
        rules: Vec::new(),
    };
    let context = Context {
        now,
        capabilities: BTreeSet::from([Effect::GraphRead, Effect::DecisionEmit]),
        max_steps: 80_000,
        max_results: 64,
    };
    let receipt = runtime::execute(&program, &snapshot, &context, None)
        .map_err(|error| format!("RuGraph execution: {error}"))?;
    serde_json::to_string(&receipt).map_err(|error| error.to_string())
}

pub fn view(corpus: &Corpus, results: &[SearchResult]) -> (Vec<GraphNode>, Vec<GraphEdge>) {
    let selected: BTreeSet<&str> = results
        .iter()
        .take(3)
        .map(|result| result.artifact.id.as_str())
        .collect();
    let mut visible = selected.clone();
    for edge in &corpus.relationships {
        if selected.contains(edge.source.as_str()) || selected.contains(edge.target.as_str()) {
            visible.insert(edge.source.as_str());
            visible.insert(edge.target.as_str());
        }
    }
    let nodes = corpus
        .artifacts
        .iter()
        .filter(|artifact| visible.contains(artifact.id.as_str()))
        .map(|artifact| GraphNode {
            id: artifact.id.clone(),
            label: artifact.title.clone(),
            source: artifact.source.clone(),
            selected: selected.contains(artifact.id.as_str()),
            stale: artifact.state != ArtifactState::Current,
        })
        .collect();
    let edges = corpus
        .relationships
        .iter()
        .filter(|edge| {
            visible.contains(edge.source.as_str()) && visible.contains(edge.target.as_str())
        })
        .map(|edge| GraphEdge {
            source: edge.source.clone(),
            target: edge.target.clone(),
            relation: edge.relation.clone(),
            highlighted: selected.contains(edge.source.as_str())
                || selected.contains(edge.target.as_str()),
        })
        .collect();
    (nodes, edges)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rugraph_receipt_binds_snapshot_and_origin_sources() {
        let corpus = crate::seed::corpus();
        let receipt = evidence_receipt(&corpus, Some("frontier-repo")).unwrap();
        assert!(receipt.contains("snapshot_hash"));
        assert!(receipt.contains("frontier-repo"));
        assert!(receipt.contains("receipt_hash"));
    }

    #[test]
    fn rugraph_rejects_unknown_seed() {
        let corpus = crate::seed::corpus();
        assert!(evidence_receipt(&corpus, Some("missing")).is_err());
    }
}
