//! Delegation boundaries the owner writes for a coding agent.
//!
//! These are handoff instructions only. Nothing here grants or enforces a
//! permission, and nothing is ever filled in on the owner's behalf.

use crate::MAX_FIELD;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use ts_rs::TS;

/// Most entries in any one boundary list.
pub const MAX_BOUNDARIES: usize = 30;

/// What the owner tells a coding agent it may, must not, and must ask about.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default, deny_unknown_fields)]
pub struct AgentBoundaries {
    /// Paths or resources the agent may change.
    pub allowed_changes: Vec<String>,
    /// Actions the agent must not take.
    pub forbidden_actions: Vec<String>,
    /// Conditions under which the agent must stop and ask.
    pub stop_and_ask: Vec<String>,
}

/// One entry per non-blank line, without control characters or repeats.
///
/// Nothing is clipped: an over-long rule is rejected by `check`, because a
/// shortened one could mean something else.
fn tidy(entries: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    entries
        .iter()
        .flat_map(|e| e.lines())
        .map(|line| {
            let line: String = line
                .chars()
                .filter(|c| *c == '\t' || !c.is_control())
                .collect();
            line.trim().to_string()
        })
        .filter(|line| !line.is_empty() && seen.insert(line.clone()))
        .collect()
}

impl AgentBoundaries {
    /// Normalise owner input.
    #[must_use]
    pub fn tidied(&self) -> Self {
        Self {
            allowed_changes: tidy(&self.allowed_changes),
            forbidden_actions: tidy(&self.forbidden_actions),
            stop_and_ask: tidy(&self.stop_and_ask),
        }
    }

    /// Whether the owner recorded nothing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.allowed_changes.is_empty()
            && self.forbidden_actions.is_empty()
            && self.stop_and_ask.is_empty()
    }

    /// Check the limits of an untrusted value.
    ///
    /// # Errors
    /// Returns a human-readable reason when a limit is broken.
    pub fn check(&self) -> Result<(), String> {
        for list in [
            &self.allowed_changes,
            &self.forbidden_actions,
            &self.stop_and_ask,
        ] {
            if list.len() > MAX_BOUNDARIES {
                return Err(format!(
                    "An agent boundary list holds more than {MAX_BOUNDARIES} lines."
                ));
            }
            if list.iter().any(|e| e.chars().count() > MAX_FIELD) {
                return Err(format!(
                    "An agent boundary line is longer than {MAX_FIELD} characters."
                ));
            }
            if list.iter().any(|e| e.trim().is_empty()) {
                return Err("An agent boundary line is blank.".into());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tidies_lines_and_rejects_rather_than_clips() {
        let raw = AgentBoundaries {
            allowed_changes: vec![" web/ \r\n\n web/\ncrates/\u{0}".into()],
            ..AgentBoundaries::default()
        };
        assert_eq!(raw.tidied().allowed_changes, ["web/", "crates/"]);
        assert!(AgentBoundaries::default().is_empty());

        let long = AgentBoundaries {
            forbidden_actions: vec!["x".repeat(MAX_FIELD + 1)],
            ..AgentBoundaries::default()
        };
        assert!(long.tidied().check().unwrap_err().contains("longer"));
        let many = AgentBoundaries {
            stop_and_ask: (0..=MAX_BOUNDARIES).map(|n| n.to_string()).collect(),
            ..AgentBoundaries::default()
        };
        assert!(many.check().unwrap_err().contains("more than"));
    }
}
