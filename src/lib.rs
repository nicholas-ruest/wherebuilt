#![forbid(unsafe_code)]

pub mod benchmark;
mod graph;
pub mod integrations;
pub mod model;
mod normalize;
mod search;
mod seed;

use integrations::agenticow::{CowOverlay, OverlayAction};
use model::{Corpus, SearchRequest};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn seed_corpus_json() -> Result<String, JsValue> {
    to_json(&seed::corpus())
}

#[wasm_bindgen]
pub fn empty_overlay_json() -> Result<String, JsValue> {
    to_json(&CowOverlay::default())
}

#[wasm_bindgen]
pub fn search_json(
    corpus_json: &str,
    overlay_json: &str,
    request_json: &str,
) -> Result<String, JsValue> {
    let corpus: Corpus = from_json(corpus_json, "corpus")?;
    let overlay: CowOverlay = from_json(overlay_json, "feedback overlay")?;
    let request: SearchRequest = from_json(request_json, "search request")?;
    let response = search::search(&corpus, &overlay, &request).map_err(js_error)?;
    to_json(&response)
}

#[wasm_bindgen]
pub fn import_corpus_json(current_json: &str, incoming_json: &str) -> Result<String, JsValue> {
    let current: Corpus = from_json(current_json, "current corpus")?;
    let next = normalize::import_corpus(&current, incoming_json).map_err(js_error)?;
    to_json(&next)
}

#[wasm_bindgen]
pub fn import_github_json(current_json: &str, payload_json: &str) -> Result<String, JsValue> {
    let current: Corpus = from_json(current_json, "current corpus")?;
    let next = normalize::import_github(&current, payload_json).map_err(js_error)?;
    to_json(&next)
}

#[wasm_bindgen]
pub fn import_saved_html_json(
    current_json: &str,
    name: &str,
    html: &str,
) -> Result<String, JsValue> {
    let current: Corpus = from_json(current_json, "current corpus")?;
    let next = normalize::import_saved_html(&current, name, html).map_err(js_error)?;
    to_json(&next)
}

#[wasm_bindgen]
pub fn apply_feedback_json(overlay_json: &str, action_json: &str) -> Result<String, JsValue> {
    let mut overlay: CowOverlay = from_json(overlay_json, "feedback overlay")?;
    let action: OverlayAction = from_json(action_json, "feedback action")?;
    overlay.apply(action).map_err(js_error)?;
    to_json(&overlay)
}

#[wasm_bindgen]
pub fn overlay_diff_json(overlay_json: &str) -> Result<String, JsValue> {
    let overlay: CowOverlay = from_json(overlay_json, "feedback overlay")?;
    to_json(&overlay.diff())
}

#[wasm_bindgen]
pub fn benchmark_json() -> Result<String, JsValue> {
    let result = benchmark::run().map_err(js_error)?;
    to_json(&result)
}

fn from_json<T: serde::de::DeserializeOwned>(value: &str, label: &str) -> Result<T, JsValue> {
    serde_json::from_str(value).map_err(|error| js_error(format!("invalid {label}: {error}")))
}

fn to_json<T: serde::Serialize>(value: &T) -> Result<String, JsValue> {
    serde_json::to_string(value).map_err(|error| js_error(error.to_string()))
}

fn js_error(message: impl ToString) -> JsValue {
    JsValue::from_str(&message.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_import_preserves_last_accepted_state() {
        let current = seed::corpus();
        let before = serde_json::to_string(&current).unwrap();
        let result = normalize::import_corpus(&current, r#"{"version":1,"epoch":2}"#);
        assert!(result.is_err());
        assert_eq!(before, serde_json::to_string(&current).unwrap());
    }
}
