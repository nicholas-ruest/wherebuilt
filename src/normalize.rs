use crate::model::{Artifact, ArtifactKind, ArtifactState, Corpus, MAX_BODY_BYTES, SourceKind};
use lol_html::{HtmlRewriter, Settings, element, text};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{cell::RefCell, rc::Rc};

const MAX_HTML_BYTES: usize = 256 * 1024;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GithubPayload {
    pub full_name: String,
    pub html_url: String,
    pub description: Option<String>,
    pub language: Option<String>,
    pub updated_at: String,
    pub readme: Option<String>,
    #[serde(default)]
    pub topics: Vec<String>,
}

pub fn import_corpus(current: &Corpus, incoming_json: &str) -> Result<Corpus, String> {
    if incoming_json.len() > crate::model::MAX_CORPUS_BYTES {
        return Err("import exceeds the corpus byte limit".into());
    }
    let mut incoming: Corpus = serde_json::from_str(incoming_json)
        .map_err(|error| format!("invalid corpus JSON: {error}"))?;
    incoming.validate()?;
    incoming.epoch = current.epoch.saturating_add(1);
    Ok(incoming)
}

pub fn import_github(current: &Corpus, payload_json: &str) -> Result<Corpus, String> {
    if payload_json.len() > 256 * 1024 {
        return Err("GitHub connector response exceeds 256 KiB".into());
    }
    let payload: GithubPayload = serde_json::from_str(payload_json)
        .map_err(|error| format!("invalid GitHub connector response: {error}"))?;
    validate_https(&payload.html_url)?;
    if payload.full_name.is_empty() || payload.full_name.len() > 160 {
        return Err("GitHub repository name is invalid".into());
    }
    let mut next = current.clone();
    let id = format!("github-{}", stable_slug(&payload.full_name));
    let updated_at = parse_rfc3339_date(&payload.updated_at)?;
    let mut body = payload.description.unwrap_or_default();
    if let Some(readme) = payload.readme {
        body.push('\n');
        body.push_str(&readme);
    }
    if body.len() > MAX_BODY_BYTES {
        body.truncate(MAX_BODY_BYTES);
    }
    let artifact = Artifact {
        id: id.clone(),
        project_id: stable_slug(&payload.full_name),
        title: payload.full_name.clone(),
        body,
        source: SourceKind::Github,
        kind: ArtifactKind::Repository,
        canonical_ref: payload.html_url,
        openable: true,
        language: payload.language,
        updated_at,
        state: ArtifactState::Current,
        tags: payload.topics,
    };
    if let Some(existing) = next.artifacts.iter_mut().find(|item| item.id == id) {
        *existing = artifact;
    } else {
        next.artifacts.push(artifact);
    }
    next.epoch = next.epoch.saturating_add(1);
    next.refreshed_at = updated_at.max(next.refreshed_at);
    next.label = format!("{} + {}", current.label, payload.full_name);
    next.validate()?;
    Ok(next)
}

pub fn import_saved_html(current: &Corpus, name: &str, html: &str) -> Result<Corpus, String> {
    if name.trim().is_empty() || name.len() > 160 {
        return Err("saved HTML name must contain 1..=160 bytes".into());
    }
    let normalized = normalize_html(html)?;
    if normalized.text.trim().is_empty() {
        return Err("saved HTML contains no indexable text".into());
    }
    let mut next = current.clone();
    let digest = hex_digest(format!("{name}\n{}", normalized.text).as_bytes());
    let id = format!("html-{}", &digest[..12]);
    next.artifacts.push(Artifact {
        id,
        project_id: stable_slug(name),
        title: name.trim().to_owned(),
        body: normalized.text,
        source: SourceKind::SavedHtml,
        kind: ArtifactKind::Document,
        canonical_ref: format!("saved-html://{}", stable_slug(name)),
        openable: false,
        language: None,
        updated_at: next.refreshed_at,
        state: ArtifactState::Current,
        tags: normalized.links,
    });
    next.epoch = next.epoch.saturating_add(1);
    next.validate()?;
    Ok(next)
}

#[derive(Debug)]
struct NormalizedHtml {
    text: String,
    links: Vec<String>,
}

fn normalize_html(input: &str) -> Result<NormalizedHtml, String> {
    if input.len() > MAX_HTML_BYTES {
        return Err(format!("saved HTML exceeds {MAX_HTML_BYTES} bytes"));
    }
    let links_output = Rc::new(RefCell::new(Vec::new()));
    let links_sink = Rc::clone(&links_output);
    let settings = Settings::new()
        .append_element_content_handler(element!(
            "script, style, iframe, object, embed, form",
            |element| {
                element.remove();
                Ok(())
            }
        ))
        .append_element_content_handler(element!("a", move |element| {
            if let Some(href) = element.get_attribute("href")
                && (href.starts_with("https://") || href.starts_with("http://"))
            {
                let mut links = links_sink.borrow_mut();
                if links.len() < 32 && !links.contains(&href) {
                    links.push(href);
                }
            }
            Ok(())
        }));
    let mut sanitized_output = Vec::new();
    let mut rewriter = HtmlRewriter::new(settings, |chunk: &[u8]| {
        sanitized_output.extend_from_slice(chunk)
    });
    rewriter
        .write(input.as_bytes())
        .map_err(|error| format!("HTML parse rejected: {error}"))?;
    rewriter
        .end()
        .map_err(|error| format!("HTML finalization rejected: {error}"))?;
    let text_output = Rc::new(RefCell::new(String::new()));
    let text_sink = Rc::clone(&text_output);
    let text_settings =
        Settings::new().append_element_content_handler(text!("body", move |chunk| {
            text_sink.borrow_mut().push_str(chunk.as_str());
            text_sink.borrow_mut().push(' ');
            Ok(())
        }));
    let mut discarded_output = Vec::new();
    let mut text_rewriter = HtmlRewriter::new(text_settings, |chunk: &[u8]| {
        discarded_output.extend_from_slice(chunk)
    });
    text_rewriter
        .write(&sanitized_output)
        .map_err(|error| format!("HTML text pass rejected: {error}"))?;
    text_rewriter
        .end()
        .map_err(|error| format!("HTML text finalization rejected: {error}"))?;
    let normalized_text = collapse_whitespace(&text_output.borrow());
    if normalized_text.len() > MAX_BODY_BYTES {
        return Err(format!("normalized HTML exceeds {MAX_BODY_BYTES} bytes"));
    }
    Ok(NormalizedHtml {
        text: normalized_text,
        links: links_output.borrow().clone(),
    })
}

fn stable_slug(value: &str) -> String {
    let mut output = String::new();
    let mut previous_dash = false;
    for ch in value.chars().flat_map(char::to_lowercase) {
        if ch.is_ascii_alphanumeric() {
            output.push(ch);
            previous_dash = false;
        } else if !previous_dash && !output.is_empty() {
            output.push('-');
            previous_dash = true;
        }
    }
    output.trim_matches('-').chars().take(96).collect()
}

fn validate_https(value: &str) -> Result<(), String> {
    if !value.starts_with("https://github.com/") || value.len() > 2_048 {
        return Err("GitHub canonical URL must be an https://github.com URL".into());
    }
    Ok(())
}

fn parse_rfc3339_date(value: &str) -> Result<u64, String> {
    let date = value
        .get(..10)
        .ok_or_else(|| "GitHub updated_at must begin with YYYY-MM-DD".to_owned())?;
    let parts = date
        .split('-')
        .map(str::parse::<u64>)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| "GitHub updated_at has invalid date digits".to_owned())?;
    if parts.len() != 3 || !(1..=12).contains(&parts[1]) || !(1..=31).contains(&parts[2]) {
        return Err("GitHub updated_at has an invalid date".into());
    }
    Ok(parts[0] * 10_000 + parts[1] * 100 + parts[2])
}

fn collapse_whitespace(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn hex_digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cloudflare_html_normalizer_keeps_text_and_drops_active_content() {
        let output = normalize_html(
            r#"<body><h1>Research scout</h1><a href="https://github.com/example/repo">repo</a><script>steal()</script><a href="javascript:bad()">bad</a></body>"#,
        )
        .unwrap();
        assert!(output.text.contains("Research scout"));
        assert_eq!(output.links, vec!["https://github.com/example/repo"]);
        assert!(!output.text.contains("steal"));
    }

    #[test]
    fn invalid_github_origin_preserves_boundary() {
        assert!(validate_https("https://github.com/ruvnet/ruflo").is_ok());
        assert!(validate_https("https://evil.example/repo").is_err());
    }
}
