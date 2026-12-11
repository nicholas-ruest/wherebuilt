use crate::{
    graph,
    integrations::agenticow::CowOverlay,
    model::{
        Artifact, ArtifactState, Corpus, MAX_QUERY_BYTES, ScoreEvidence, SearchRequest,
        SearchResponse, SearchResult, SourceCoverage, SourceKind,
    },
};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

const MAX_RESULTS: usize = 8;
const CANDIDATE_LIMIT: usize = 18;
const FALLBACK_SCORE: f64 = 0.30;
const FALLBACK_MARGIN: f64 = 0.035;

pub fn search(
    corpus: &Corpus,
    overlay: &CowOverlay,
    request: &SearchRequest,
) -> Result<SearchResponse, String> {
    corpus.validate()?;
    let query = request.query.trim();
    if query.is_empty() || query.len() > MAX_QUERY_BYTES {
        return Err(format!("query must contain 1..={MAX_QUERY_BYTES} bytes"));
    }
    let query_terms = expand_intent(&tokenize(query));
    let filtered: Vec<&Artifact> = corpus
        .artifacts
        .iter()
        .filter(|artifact| artifact.state == ArtifactState::Current)
        .filter(|artifact| passes_filters(artifact, request))
        .filter(|artifact| {
            !overlay
                .read(&artifact.id)
                .is_some_and(|value| value.dismissed)
        })
        .collect();
    let coarse = coarse_candidates(&filtered, &query_terms, overlay);
    let mut candidate_results = score_candidates(&coarse, &query_terms, overlay, corpus);
    sort_results(&mut candidate_results);
    let (fallback, fallback_reason) = audit_candidate_set(&candidate_results, query_terms.len());
    let mut results = if fallback {
        score_candidates(&filtered, &query_terms, overlay, corpus)
    } else {
        candidate_results
    };
    sort_results(&mut results);
    results.truncate(MAX_RESULTS);
    let (graph_nodes, graph_edges) = graph::view(corpus, &results);
    let rugraph_receipt = graph::evidence_receipt(
        corpus,
        results.first().map(|result| result.artifact.id.as_str()),
    )?;
    let replay_receipt = replay_hash(corpus, request, &results, &rugraph_receipt);
    let coverage = source_coverage(corpus);
    let clarifying_question = clarifying_question(query, &results);
    Ok(SearchResponse {
        query: query.to_owned(),
        corpus_epoch: corpus.epoch,
        source_coverage: coverage,
        used_exact_fallback: fallback,
        fallback_reason,
        searched_artifacts: filtered.len(),
        results,
        graph_nodes,
        graph_edges,
        rugraph_receipt,
        replay_receipt,
        clarifying_question,
    })
}

pub fn baseline_top_three(corpus: &Corpus, query: &str) -> Vec<String> {
    let terms = tokenize(query);
    let mut scored: Vec<(f64, String)> = corpus
        .artifacts
        .iter()
        .filter(|artifact| artifact.state == ArtifactState::Current)
        .map(|artifact| {
            let title_terms = tokenize(&artifact.title);
            let overlap = terms.intersection(&title_terms).count() as f64;
            let denominator = terms.len().max(1) as f64;
            (overlap / denominator, artifact.project_id.clone())
        })
        .collect();
    scored.sort_by(|left, right| {
        right
            .0
            .total_cmp(&left.0)
            .then_with(|| left.1.cmp(&right.1))
    });
    let mut seen = BTreeSet::new();
    scored
        .into_iter()
        .filter(|(score, _)| *score > 0.0)
        .map(|(_, id)| id)
        .filter(|id| seen.insert(id.clone()))
        .take(3)
        .collect()
}

fn passes_filters(artifact: &Artifact, request: &SearchRequest) -> bool {
    request
        .filters
        .source
        .as_ref()
        .is_none_or(|source| source == &artifact.source)
        && request
            .filters
            .kind
            .as_ref()
            .is_none_or(|kind| kind == &artifact.kind)
        && request
            .filters
            .updated_after
            .is_none_or(|date| artifact.updated_at >= date)
        && request.filters.language.as_ref().is_none_or(|language| {
            artifact
                .language
                .as_ref()
                .is_some_and(|actual| actual.eq_ignore_ascii_case(language))
        })
}

fn coarse_candidates<'a>(
    artifacts: &[&'a Artifact],
    query_terms: &BTreeSet<String>,
    overlay: &CowOverlay,
) -> Vec<&'a Artifact> {
    let mut scored: Vec<(usize, &Artifact)> = artifacts
        .iter()
        .map(|artifact| {
            let searchable = artifact_text(artifact, overlay);
            let terms = tokenize(&searchable);
            let hits = query_terms.intersection(&terms).count();
            (hits, *artifact)
        })
        .collect();
    scored.sort_by(|left, right| {
        right
            .0
            .cmp(&left.0)
            .then_with(|| right.1.updated_at.cmp(&left.1.updated_at))
            .then_with(|| left.1.id.cmp(&right.1.id))
    });
    scored
        .into_iter()
        .filter(|(hits, _)| *hits > 0)
        .take(CANDIDATE_LIMIT)
        .map(|(_, artifact)| artifact)
        .collect()
}

fn score_candidates(
    artifacts: &[&Artifact],
    query_terms: &BTreeSet<String>,
    overlay: &CowOverlay,
    corpus: &Corpus,
) -> Vec<SearchResult> {
    artifacts
        .iter()
        .map(|artifact| {
            let text = artifact_text(artifact, overlay);
            let terms = tokenize(&text);
            let matched: Vec<String> = query_terms.intersection(&terms).cloned().collect();
            let lexical = matched.len() as f64 / query_terms.len().max(1) as f64;
            let intent = trigram_similarity(
                &query_terms.iter().cloned().collect::<Vec<_>>().join(" "),
                &text,
            );
            let metadata = metadata_score(artifact, query_terms);
            let relationship = relationship_score(corpus, &artifact.id, query_terms);
            let confirmation = overlay
                .read(&artifact.id)
                .filter(|value| value.confirmed)
                .map_or(0.0, |_| 1.0);
            let score = (lexical * 0.46
                + intent * 0.25
                + metadata * 0.14
                + relationship * 0.10
                + confirmation * 0.05)
                .clamp(0.0, 1.0);
            let confidence = if score >= 0.72 {
                "high"
            } else if score >= 0.44 {
                "medium"
            } else {
                "low"
            };
            SearchResult {
                artifact: (*artifact).clone(),
                score,
                confidence: confidence.into(),
                excerpt: excerpt(&artifact.body, &matched),
                evidence: ScoreEvidence {
                    lexical,
                    intent,
                    metadata,
                    relationship,
                    confirmation,
                    matched_terms: matched,
                },
            }
        })
        .filter(|result| result.score > 0.04)
        .collect()
}

fn sort_results(results: &mut [SearchResult]) {
    results.sort_by(|left, right| {
        right
            .score
            .total_cmp(&left.score)
            .then_with(|| right.artifact.updated_at.cmp(&left.artifact.updated_at))
            .then_with(|| left.artifact.id.cmp(&right.artifact.id))
    });
}

fn audit_candidate_set(
    results: &[SearchResult],
    query_term_count: usize,
) -> (bool, Option<String>) {
    if results.is_empty() {
        return (
            true,
            Some("candidate generation returned no evidence".into()),
        );
    }
    if query_term_count < 2 {
        return (
            true,
            Some("query is too short for bounded candidate recall".into()),
        );
    }
    if results[0].score < FALLBACK_SCORE {
        return (
            true,
            Some("top candidate is below the calibrated support floor".into()),
        );
    }
    if results.len() > 1 && results[0].score - results[1].score < FALLBACK_MARGIN {
        return (
            true,
            Some("top candidates are inside the calibrated ambiguity margin".into()),
        );
    }
    (false, None)
}

fn artifact_text(artifact: &Artifact, overlay: &CowOverlay) -> String {
    let aliases = overlay
        .read(&artifact.id)
        .map(|value| value.aliases.iter().cloned().collect::<Vec<_>>().join(" "))
        .unwrap_or_default();
    format!(
        "{} {} {} {} {} {}",
        artifact.title,
        artifact.body,
        artifact.project_id,
        artifact.tags.join(" "),
        artifact.language.as_deref().unwrap_or_default(),
        aliases
    )
}

fn metadata_score(artifact: &Artifact, query_terms: &BTreeSet<String>) -> f64 {
    let mut score: f64 = 0.0;
    if let Some(language) = &artifact.language {
        let normalized = language.to_lowercase();
        if query_terms.contains(&normalized) {
            score += 0.55;
        }
    }
    for tag in &artifact.tags {
        let terms = tokenize(tag);
        if !terms.is_disjoint(query_terms) {
            score += 0.18;
        }
    }
    score.min(1.0_f64)
}

fn relationship_score(corpus: &Corpus, artifact_id: &str, query_terms: &BTreeSet<String>) -> f64 {
    let related_ids: BTreeSet<&str> = corpus
        .relationships
        .iter()
        .filter_map(|edge| {
            if edge.source == artifact_id {
                Some(edge.target.as_str())
            } else if edge.target == artifact_id {
                Some(edge.source.as_str())
            } else {
                None
            }
        })
        .collect();
    let hits = corpus
        .artifacts
        .iter()
        .filter(|artifact| related_ids.contains(artifact.id.as_str()))
        .map(|artifact| tokenize(&format!("{} {}", artifact.title, artifact.body)))
        .filter(|terms| !terms.is_disjoint(query_terms))
        .count();
    (hits as f64 / 3.0).min(1.0)
}

fn source_coverage(corpus: &Corpus) -> Vec<SourceCoverage> {
    let mut counts: BTreeMap<SourceKind, usize> = BTreeMap::new();
    for artifact in &corpus.artifacts {
        *counts.entry(artifact.source.clone()).or_default() += 1;
    }
    [
        SourceKind::Github,
        SourceKind::ChatExport,
        SourceKind::LocalManifest,
        SourceKind::SavedHtml,
    ]
    .into_iter()
    .map(|source| SourceCoverage {
        artifact_count: counts.get(&source).copied().unwrap_or_default(),
        refreshed_at: corpus.refreshed_at,
        available: counts.contains_key(&source),
        source,
    })
    .collect()
}

fn clarifying_question(query: &str, results: &[SearchResult]) -> Option<String> {
    let terms = tokenize(query);
    if terms.len() <= 2 && results.len() > 1 {
        Some("Do you remember a technology, customer, approximate date, or source?".into())
    } else if results.first().is_some_and(|result| result.score < 0.22) {
        Some("Could you add what it did or where you may have built it?".into())
    } else {
        None
    }
}

fn excerpt(body: &str, matched: &[String]) -> String {
    let normalized = body.split_whitespace().collect::<Vec<_>>().join(" ");
    let lower = normalized.to_lowercase();
    let start = matched
        .iter()
        .filter_map(|term| lower.find(term))
        .min()
        .unwrap_or(0)
        .saturating_sub(60);
    let start = normalized
        .char_indices()
        .map(|(index, _)| index)
        .take_while(|index| *index <= start)
        .last()
        .unwrap_or(0);
    let end = normalized
        .char_indices()
        .map(|(index, _)| index)
        .find(|index| *index >= start.saturating_add(240))
        .unwrap_or(normalized.len());
    normalized[start..end].to_owned()
}

pub fn tokenize(value: &str) -> BTreeSet<String> {
    value
        .to_lowercase()
        .split(|ch: char| !ch.is_alphanumeric() && ch != '+' && ch != '#')
        .filter(|term| term.len() > 1)
        .map(stem)
        .collect()
}

fn stem(term: &str) -> String {
    for suffix in ["ing", "ers", "ies", "ed", "es", "s"] {
        if term.len() > suffix.len() + 3 && term.ends_with(suffix) {
            return term[..term.len() - suffix.len()].to_owned();
        }
    }
    term.to_owned()
}

fn expand_intent(terms: &BTreeSet<String>) -> BTreeSet<String> {
    let mut expanded = terms.clone();
    let expansions: &[(&str, &[&str])] = &[
        ("db", &["database", "sqlite"]),
        ("database", &["sqlite", "ledger"]),
        ("paper", &["research", "source"]),
        ("monitor", &["scout", "track"]),
        ("duplicate", &["deduplication", "cluster"]),
        ("accessible", &["accessibility", "step"]),
        ("route", &["path", "map"]),
        ("bread", &["proofing", "fermentation", "loaf"]),
        ("story", &["writing", "prose", "momentum"]),
        ("sensor", &["telemetry", "observation"]),
        ("agent", &["harness", "mcp"]),
    ];
    for (term, related) in expansions {
        if terms.contains(*term) {
            expanded.extend(related.iter().map(|value| stem(value)));
        }
    }
    expanded
}

fn trigram_similarity(query: &str, text: &str) -> f64 {
    let left = trigrams(query);
    let right = trigrams(&text.to_lowercase());
    if left.is_empty() || right.is_empty() {
        return 0.0;
    }
    let intersection = left.intersection(&right).count() as f64;
    let union = left.union(&right).count() as f64;
    intersection / union.max(1.0)
}

fn trigrams(value: &str) -> BTreeSet<String> {
    let chars: Vec<char> = value.chars().filter(|ch| !ch.is_whitespace()).collect();
    chars
        .windows(3)
        .map(|window| window.iter().collect::<String>())
        .collect()
}

fn replay_hash(
    corpus: &Corpus,
    request: &SearchRequest,
    results: &[SearchResult],
    rugraph_receipt: &str,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(corpus.epoch.to_le_bytes());
    hasher.update(request.query.as_bytes());
    for result in results {
        hasher.update(result.artifact.id.as_bytes());
        hasher.update(result.score.to_le_bytes());
    }
    hasher.update(rugraph_receipt.as_bytes());
    hasher
        .finalize()
        .iter()
        .take(8)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(query: &str) -> SearchRequest {
        SearchRequest {
            query: query.into(),
            filters: Default::default(),
        }
    }

    #[test]
    fn remembered_intent_finds_research_scout_with_origin() {
        let corpus = crate::seed::corpus();
        let result = search(
            &corpus,
            &CowOverlay::default(),
            &request("agent monitoring research papers duplicate ideas sqlite"),
        )
        .unwrap();
        assert_eq!(result.results[0].artifact.project_id, "frontier-scout");
        assert!(
            result.results[0]
                .artifact
                .canonical_ref
                .starts_with("https://")
        );
    }

    #[test]
    fn stale_artifact_is_never_returned() {
        let corpus = crate::seed::corpus();
        let result = search(
            &corpus,
            &CowOverlay::default(),
            &request("cedar rego authorization migration"),
        )
        .unwrap();
        assert!(
            result
                .results
                .iter()
                .all(|item| item.artifact.id != "permit-mirror-stale")
        );
    }

    #[test]
    fn replay_is_deterministic() {
        let corpus = crate::seed::corpus();
        let overlay = CowOverlay::default();
        let first = search(&corpus, &overlay, &request("gentle museum route noise")).unwrap();
        let second = search(&corpus, &overlay, &request("gentle museum route noise")).unwrap();
        assert_eq!(first.replay_receipt, second.replay_receipt);
        assert_eq!(first.results, second.results);
    }

    #[test]
    fn baseline_deduplicates_without_losing_score_order() {
        let corpus = crate::seed::corpus();
        let ranked = baseline_top_three(&corpus, "story current story idea");
        assert_eq!(ranked.first().map(String::as_str), Some("story-current"));
        assert!(ranked.contains(&"idea-orchard".to_string()));
    }
}
