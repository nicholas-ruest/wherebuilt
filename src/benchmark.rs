use crate::{
    integrations::agenticow::CowOverlay,
    model::{SearchFilters, SearchRequest},
    search,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Deserialize)]
struct Fixture {
    query: String,
    expected_project: String,
}

#[derive(Debug, Deserialize)]
struct Preregistration {
    selection_fixture_count: usize,
    evaluation_fixture_count: usize,
    fixture_sha256: FixtureHashes,
    thresholds: Thresholds,
}

#[derive(Debug, Deserialize)]
struct FixtureHashes {
    calibration: String,
    held_out: String,
}

#[derive(Debug, Deserialize)]
struct Thresholds {
    candidate_top3_recall_min: f64,
    top3_recall_gain_min: f64,
    canonical_link_mismatch_max: usize,
    stale_result_exposure_max: usize,
    replay_mismatch_max: usize,
    exact_fallback_rate_max: f64,
}

#[derive(Debug, Serialize)]
pub struct BenchmarkResult {
    pub calibration_fixtures: usize,
    pub held_out_fixtures: usize,
    pub baseline_top3_recall: f64,
    pub candidate_top3_recall: f64,
    pub top3_recall_gain: f64,
    pub canonical_link_mismatch: usize,
    pub stale_result_exposure: usize,
    pub replay_mismatch: usize,
    pub exact_fallbacks: usize,
    pub exact_fallback_rate: f64,
    pub passed: bool,
}

pub fn run() -> Result<BenchmarkResult, String> {
    let preregistration: Preregistration =
        serde_json::from_str(include_str!("../evidence/frontier-preregistration.json"))
            .map_err(|error| error.to_string())?;
    let calibration_bytes = include_bytes!("../evidence/calibration-fixtures.json");
    let held_out_bytes = include_bytes!("../evidence/held-out-fixtures.json");
    let calibration_hash = format!("{:x}", Sha256::digest(calibration_bytes));
    let held_out_hash = format!("{:x}", Sha256::digest(held_out_bytes));
    if calibration_hash != preregistration.fixture_sha256.calibration
        || held_out_hash != preregistration.fixture_sha256.held_out
    {
        return Err("fixture bytes changed after preregistration".into());
    }
    let calibration: Vec<Fixture> =
        serde_json::from_slice(calibration_bytes).map_err(|error| error.to_string())?;
    let held_out: Vec<Fixture> =
        serde_json::from_slice(held_out_bytes).map_err(|error| error.to_string())?;
    if calibration.len() != preregistration.selection_fixture_count
        || held_out.len() != preregistration.evaluation_fixture_count
    {
        return Err("fixture cardinality changed after preregistration".into());
    }
    let corpus = crate::seed::corpus();
    let overlay = CowOverlay::default();
    let mut baseline_hits = 0usize;
    let mut candidate_hits = 0usize;
    let mut canonical_link_mismatch = 0usize;
    let mut stale_result_exposure = 0usize;
    let mut replay_mismatch = 0usize;
    let mut exact_fallbacks = 0usize;
    for fixture in &held_out {
        if search::baseline_top_three(&corpus, &fixture.query)
            .iter()
            .any(|project| project == &fixture.expected_project)
        {
            baseline_hits += 1;
        }
        let request = SearchRequest {
            query: fixture.query.clone(),
            filters: SearchFilters::default(),
        };
        let response = search::search(&corpus, &overlay, &request)?;
        let replay = search::search(&corpus, &overlay, &request)?;
        if response
            .results
            .iter()
            .take(3)
            .any(|result| result.artifact.project_id == fixture.expected_project)
        {
            candidate_hits += 1;
        }
        canonical_link_mismatch += response
            .results
            .iter()
            .take(3)
            .filter(|result| {
                result.artifact.canonical_ref.is_empty()
                    || (result.artifact.openable
                        && !result.artifact.canonical_ref.starts_with("https://"))
            })
            .count();
        stale_result_exposure += response
            .results
            .iter()
            .filter(|result| result.artifact.state != crate::model::ArtifactState::Current)
            .count();
        replay_mismatch += usize::from(response.replay_receipt != replay.replay_receipt);
        exact_fallbacks += usize::from(response.used_exact_fallback);
    }
    let count = held_out.len() as f64;
    let baseline = baseline_hits as f64 / count;
    let candidate = candidate_hits as f64 / count;
    let gain = candidate - baseline;
    let fallback_rate = exact_fallbacks as f64 / count;
    let thresholds = preregistration.thresholds;
    let passed = candidate >= thresholds.candidate_top3_recall_min
        && gain >= thresholds.top3_recall_gain_min
        && canonical_link_mismatch <= thresholds.canonical_link_mismatch_max
        && stale_result_exposure <= thresholds.stale_result_exposure_max
        && replay_mismatch <= thresholds.replay_mismatch_max
        && fallback_rate <= thresholds.exact_fallback_rate_max;
    Ok(BenchmarkResult {
        calibration_fixtures: calibration.len(),
        held_out_fixtures: held_out.len(),
        baseline_top3_recall: baseline,
        candidate_top3_recall: candidate,
        top3_recall_gain: gain,
        canonical_link_mismatch,
        stale_result_exposure,
        replay_mismatch,
        exact_fallbacks,
        exact_fallback_rate: fallback_rate,
        passed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_out_gate_passes() {
        let result = run().unwrap();
        assert!(result.passed, "{result:#?}");
    }
}
