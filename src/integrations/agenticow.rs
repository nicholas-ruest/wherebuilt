//! Rust adaptation of AgenticOW's exact read-through overlay semantics.
//!
//! Upstream: <https://github.com/ruvnet/agenticow> at
//! `a6467863e250371562c2e0c83f5f993459607746` (MIT).
//! This browser-safe adapter intentionally implements the correctness surface used
//! by Wherebuilt: parent read-through, child override, tombstone, checkpoint,
//! rollback, and deterministic diff. It does not claim AgenticOW's native RVF
//! storage, ANN performance, or O(1) branch-size measurements.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(deny_unknown_fields)]
pub struct Feedback {
    #[serde(default)]
    pub aliases: BTreeSet<String>,
    pub confirmed: bool,
    pub dismissed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct OverlayCheckpoint {
    pub id: String,
    pub label: String,
    values: BTreeMap<String, Feedback>,
    tombstones: BTreeSet<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(deny_unknown_fields)]
pub struct CowOverlay {
    #[serde(default)]
    pub base: BTreeMap<String, Feedback>,
    #[serde(default)]
    pub child: BTreeMap<String, Feedback>,
    #[serde(default)]
    pub tombstones: BTreeSet<String>,
    #[serde(default)]
    pub checkpoints: Vec<OverlayCheckpoint>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum OverlayAction {
    AddAlias { artifact_id: String, alias: String },
    Confirm { artifact_id: String },
    Dismiss { artifact_id: String },
    Restore { artifact_id: String },
    DeleteFeedback { artifact_id: String },
    Checkpoint { label: String },
    Rollback { checkpoint_id: Option<String> },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct OverlayDiff {
    pub added_or_overridden: Vec<String>,
    pub deleted: Vec<String>,
}

impl CowOverlay {
    pub fn read(&self, id: &str) -> Option<&Feedback> {
        if self.tombstones.contains(id) {
            return None;
        }
        self.child.get(id).or_else(|| self.base.get(id))
    }

    fn mutable(&mut self, id: &str) -> &mut Feedback {
        self.tombstones.remove(id);
        let inherited = self.base.get(id).cloned().unwrap_or_default();
        self.child.entry(id.to_owned()).or_insert(inherited)
    }

    pub fn apply(&mut self, action: OverlayAction) -> Result<(), String> {
        match action {
            OverlayAction::AddAlias { artifact_id, alias } => {
                let alias = alias.trim();
                if alias.is_empty() || alias.len() > 96 {
                    return Err("alias must contain 1..=96 bytes".into());
                }
                self.mutable(&artifact_id).aliases.insert(alias.to_owned());
            }
            OverlayAction::Confirm { artifact_id } => {
                let value = self.mutable(&artifact_id);
                value.confirmed = true;
                value.dismissed = false;
            }
            OverlayAction::Dismiss { artifact_id } => {
                let value = self.mutable(&artifact_id);
                value.dismissed = true;
                value.confirmed = false;
            }
            OverlayAction::Restore { artifact_id } => {
                let value = self.mutable(&artifact_id);
                value.dismissed = false;
            }
            OverlayAction::DeleteFeedback { artifact_id } => {
                self.child.remove(&artifact_id);
                self.tombstones.insert(artifact_id);
            }
            OverlayAction::Checkpoint { label } => self.checkpoint(label)?,
            OverlayAction::Rollback { checkpoint_id } => self.rollback(checkpoint_id.as_deref())?,
        }
        Ok(())
    }

    pub fn checkpoint(&mut self, label: String) -> Result<(), String> {
        if label.trim().is_empty() || label.len() > 64 {
            return Err("checkpoint label must contain 1..=64 bytes".into());
        }
        let id = format!("checkpoint-{:03}", self.checkpoints.len() + 1);
        self.checkpoints.push(OverlayCheckpoint {
            id,
            label,
            values: self.child.clone(),
            tombstones: self.tombstones.clone(),
        });
        Ok(())
    }

    pub fn rollback(&mut self, checkpoint_id: Option<&str>) -> Result<(), String> {
        let index = match checkpoint_id {
            Some(id) => self
                .checkpoints
                .iter()
                .position(|checkpoint| checkpoint.id == id)
                .ok_or_else(|| format!("checkpoint not found: {id}"))?,
            None => self
                .checkpoints
                .len()
                .checked_sub(1)
                .ok_or_else(|| "nothing to roll back to".to_owned())?,
        };
        let checkpoint = self.checkpoints[index].clone();
        self.child = checkpoint.values;
        self.tombstones = checkpoint.tombstones;
        self.checkpoints.truncate(index + 1);
        Ok(())
    }

    pub fn diff(&self) -> OverlayDiff {
        OverlayDiff {
            added_or_overridden: self.child.keys().cloned().collect(),
            deleted: self.tombstones.iter().cloned().collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feedback(alias: &str) -> Feedback {
        Feedback {
            aliases: BTreeSet::from([alias.to_owned()]),
            confirmed: false,
            dismissed: false,
        }
    }

    #[test]
    fn upstream_read_through_override_and_isolation_fixture() {
        let mut overlay = CowOverlay {
            base: BTreeMap::from([("artifact-7".into(), feedback("base"))]),
            ..CowOverlay::default()
        };
        assert!(overlay.read("artifact-7").unwrap().aliases.contains("base"));
        overlay
            .apply(OverlayAction::AddAlias {
                artifact_id: "artifact-7".into(),
                alias: "child".into(),
            })
            .unwrap();
        let child = overlay.read("artifact-7").unwrap();
        assert!(child.aliases.contains("base"));
        assert!(child.aliases.contains("child"));
        assert!(!overlay.base["artifact-7"].aliases.contains("child"));
    }

    #[test]
    fn upstream_tombstone_checkpoint_rollback_and_diff_fixture() {
        let mut overlay = CowOverlay {
            base: BTreeMap::from([("clean".into(), feedback("known"))]),
            ..CowOverlay::default()
        };
        overlay
            .apply(OverlayAction::Checkpoint {
                label: "clean".into(),
            })
            .unwrap();
        overlay
            .apply(OverlayAction::AddAlias {
                artifact_id: "poison".into(),
                alias: "wrong".into(),
            })
            .unwrap();
        overlay
            .apply(OverlayAction::DeleteFeedback {
                artifact_id: "clean".into(),
            })
            .unwrap();
        assert_eq!(overlay.diff().deleted, vec!["clean"]);
        assert!(overlay.read("clean").is_none());
        overlay
            .apply(OverlayAction::Rollback {
                checkpoint_id: Some("checkpoint-001".into()),
            })
            .unwrap();
        assert!(overlay.read("poison").is_none());
        assert!(overlay.read("clean").is_some());
        assert_eq!(
            overlay.diff(),
            OverlayDiff {
                added_or_overridden: vec![],
                deleted: vec![]
            }
        );
    }
}
