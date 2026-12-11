use crate::model::{
    Artifact, ArtifactKind, ArtifactState, Corpus, Relationship, SCHEMA_VERSION, SourceKind,
};

pub fn corpus() -> Corpus {
    let refreshed_at = 20261210;
    let artifacts = vec![
        artifact(
            "frontier-repo",
            "frontier-scout",
            "Frontier Research Scout",
            "Primary-source research scout that monitors papers, avoids duplicate themes, stores a durable SQLite ledger, and keeps exact provenance for Ruflo memory promotion.",
            SourceKind::Github,
            ArtifactKind::Repository,
            "https://github.com/nicholas-ruest/ruvnet-dream-machine",
            true,
            Some("Rust"),
            &["research", "papers", "sqlite", "deduplication", "ruflo"],
        ),
        artifact(
            "frontier-chat",
            "frontier-scout",
            "Research de-duplication planning chat",
            "Conversation about searching six primary sources, clustering themes, rejecting duplicates, and writing a checked SQLite research ledger.",
            SourceKind::ChatExport,
            ArtifactKind::Conversation,
            "chat-export://frontier-research-scout-planning",
            false,
            None,
            &[
                "avoid duplicate ideas",
                "paper monitor",
                "source clustering",
            ],
        ),
        artifact(
            "idea-orchard",
            "idea-orchard",
            "Idea Orchard",
            "Local-first Rust and WebAssembly studio that reveals when creative proposals collapse into shared semantic families and routes teams toward underused evidence roots.",
            SourceKind::Github,
            ArtifactKind::Repository,
            "https://github.com/nicholas-ruest/idea-orchard",
            true,
            Some("Rust"),
            &["creative diversity", "semantic families", "evidence roots"],
        ),
        artifact(
            "story-current",
            "story-current",
            "Story Current",
            "Browser-local Rust and WebAssembly studio for writers and speakers that turns prose into an animated momentum river and compares an adjacent reorder.",
            SourceKind::Github,
            ArtifactKind::Repository,
            "https://github.com/nicholas-ruest/story-current",
            true,
            Some("Rust"),
            &["writing", "speaker", "attention valley", "river"],
        ),
        artifact(
            "loafline-repo",
            "loafline",
            "Loafline",
            "A local-first proofing-session comparison lens using bounded sensor calibration, time-warped rise curves, ONNX residuals, and explicit abstention.",
            SourceKind::Github,
            ArtifactKind::Repository,
            "https://github.com/nicholas-ruest/loafline",
            true,
            Some("Rust"),
            &["bread", "fermentation", "sensor", "onnx"],
        ),
        artifact(
            "loafline-local",
            "loafline",
            "Proofing model calibration notes",
            "Local notes for the bread rise comparison demo, synthetic fixtures, residual model and conformal abstention threshold.",
            SourceKind::LocalManifest,
            ArtifactKind::File,
            "/Users/nick/Projects/loafline/evidence/frontier-result.json",
            false,
            Some("JSON"),
            &["calibration", "proofing", "residual"],
        ),
        artifact(
            "shadebound",
            "shadebound",
            "Shadebound",
            "Indoor gentle-route rehearsal for libraries and museums with separate noise, heat, crowd, distance, and step-free constraints.",
            SourceKind::Github,
            ArtifactKind::Repository,
            "https://github.com/nicholas-ruest/shadebound",
            true,
            Some("Rust"),
            &["accessibility", "museum", "library", "route", "map"],
        ),
        artifact(
            "worldgraph",
            "worldgraph",
            "WorldGraph",
            "Privacy-aware environmental digital twin with typed provenance for rooms, sensors, people, beliefs, occupancy and RF observations.",
            SourceKind::Github,
            ArtifactKind::Repository,
            "https://github.com/nicholas-ruest/worldgraph",
            true,
            Some("Rust"),
            &["digital twin", "sensors", "occupancy", "provenance"],
        ),
        artifact(
            "metaharness",
            "metaharness",
            "MetaHarness",
            "Scaffold focused branded agent harnesses with a CLI, MCP server, memory, learning loop and witness-signed releases.",
            SourceKind::Github,
            ArtifactKind::Repository,
            "https://github.com/nicholas-ruest/metaharness",
            true,
            Some("TypeScript"),
            &["agent harness", "mcp", "witness", "learning"],
        ),
        artifact(
            "permit-mirror-stale",
            "permit-mirror",
            "Permit Mirror draft",
            "Historical authorization migration workbench draft for comparing Cedar and Rego decisions over bounded traffic strata.",
            SourceKind::LocalManifest,
            ArtifactKind::File,
            "/Users/nick/archive/permit-mirror",
            false,
            Some("Rust"),
            &["authorization", "cedar", "rego", "historical"],
        ),
    ];
    let relationships = vec![
        relationship("r1", "frontier-chat", "frontier-repo", "CREATED_FROM"),
        relationship("r2", "loafline-local", "loafline-repo", "CREATED_FROM"),
        relationship("r3", "idea-orchard", "frontier-repo", "USES_EVIDENCE_FROM"),
        relationship("r4", "shadebound", "worldgraph", "USES"),
        relationship("r5", "frontier-repo", "metaharness", "RUNS_WITH"),
    ];
    let mut corpus = Corpus {
        version: SCHEMA_VERSION,
        epoch: 7,
        label: "Seeded builder corpus".into(),
        refreshed_at,
        artifacts,
        relationships,
    };
    corpus.artifacts.last_mut().unwrap().state = ArtifactState::Stale;
    corpus
}

#[allow(clippy::too_many_arguments)]
fn artifact(
    id: &str,
    project_id: &str,
    title: &str,
    body: &str,
    source: SourceKind,
    kind: ArtifactKind,
    canonical_ref: &str,
    openable: bool,
    language: Option<&str>,
    tags: &[&str],
) -> Artifact {
    Artifact {
        id: id.into(),
        project_id: project_id.into(),
        title: title.into(),
        body: body.into(),
        source,
        kind,
        canonical_ref: canonical_ref.into(),
        openable,
        language: language.map(str::to_owned),
        updated_at: 20261210,
        state: ArtifactState::Current,
        tags: tags.iter().map(|tag| (*tag).to_owned()).collect(),
    }
}

fn relationship(id: &str, source: &str, target: &str, relation: &str) -> Relationship {
    Relationship {
        id: id.into(),
        source: source.into(),
        target: target.into(),
        relation: relation.into(),
    }
}
