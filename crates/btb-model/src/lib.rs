//! The plan aggregate: everything a product owner reviews before coding starts.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use ts_rs::TS;

mod boundaries;
pub use boundaries::{AgentBoundaries, MAX_BOUNDARIES};

/// Schema identifier written into every exported plan.
pub const SCHEMA: &str = "brief-to-build/plan";
/// Current schema version. Older or newer files are rejected, never guessed at.
pub const VERSION: u32 = 1;
/// Longest accepted source brief, in characters.
pub const MAX_BRIEF: usize = 40_000;
/// Longest accepted single text field, in characters.
pub const MAX_FIELD: usize = 2_000;
/// Most entries accepted in any one list.
pub const MAX_ITEMS: usize = 150;
/// Most predecessors or covered items on one deliverable.
pub const MAX_LINKS: usize = 40;
/// Most acceptance criteria on one deliverable.
pub const MAX_CRITERIA: usize = 30;

/// A line of text with a stable identifier (goal, scope item or note).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Item {
    /// Stable identifier such as `G1` or `S3`.
    pub id: String,
    /// Product-owner text.
    pub text: String,
}

/// An explicit open decision.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    /// Stable identifier such as `Q1`.
    pub id: String,
    /// The question that needs an owner's call.
    pub question: String,
    /// Whether work cannot start until it is answered.
    pub blocking: bool,
    /// The recorded answer; empty while open.
    pub answer: String,
}

/// Delivery priority.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS,
)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    /// Required for the release.
    Must,
    /// Important, but the release survives without it.
    #[default]
    Should,
    /// Only if time allows.
    Could,
}

/// One acceptance criterion with the evidence that proves it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Criterion {
    /// Observable condition that must be true.
    pub statement: String,
    /// Measurable evidence: what is checked, and the pass threshold.
    pub evidence: String,
}

/// A deliverable an implementer can be handed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Deliverable {
    /// Stable identifier such as `D2`.
    pub id: String,
    /// Short name.
    pub title: String,
    /// Delivery priority.
    pub priority: Priority,
    /// Identifiers of deliverables that must finish first.
    pub depends_on: Vec<String>,
    /// Identifiers of in-scope items this delivers.
    pub covers: Vec<String>,
    /// Acceptance criteria.
    pub criteria: Vec<Criterion>,
    /// Optional agent role or owner; empty when unassigned.
    #[serde(default)]
    pub agent_role: String,
}

/// A recorded change of scope.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct ScopeChange {
    /// Scope item identifier.
    pub item: String,
    /// Item text at the time of the change.
    pub text: String,
    /// `added`, `removed`, `moved in` or `moved out`.
    pub action: String,
    /// The owner's reason, possibly empty.
    pub reason: String,
}

/// The aggregate root.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    /// Project name.
    pub title: String,
    /// The original brief, kept verbatim.
    pub brief: String,
    /// Outcomes the project exists to achieve.
    pub goals: Vec<Item>,
    /// Work explicitly included.
    pub scope_in: Vec<Item>,
    /// Work explicitly excluded.
    pub scope_out: Vec<Item>,
    /// Brief lines that were not confidently placed.
    pub notes: Vec<Item>,
    /// Open and answered decisions.
    pub decisions: Vec<Decision>,
    /// Deliverables.
    pub deliverables: Vec<Deliverable>,
    /// Scope history, oldest first.
    pub changes: Vec<ScopeChange>,
    /// Counter that keeps identifiers from being reused.
    pub next_id: u32,
    /// Optional delegation boundaries for a coding agent.
    #[serde(default)]
    pub agent_boundaries: AgentBoundaries,
}

/// Clip text to the field limit and drop control characters other than newline and tab.
#[must_use]
pub fn clean(text: &str) -> String {
    text.chars()
        .filter(|c| *c == '\n' || *c == '\t' || !c.is_control())
        .take(MAX_FIELD)
        .collect()
}

impl Plan {
    /// Allocate a never-reused identifier with the given prefix.
    pub fn mint(&mut self, prefix: char) -> String {
        self.next_id += 1;
        format!("{prefix}{}", self.next_id)
    }

    /// Check structural invariants of an untrusted plan.
    ///
    /// Missing predecessors and cycles are legal here: they are review findings
    /// the owner must be able to open and repair.
    ///
    /// # Errors
    /// Returns a human-readable reason when a limit or identity rule is broken.
    pub fn check(&self) -> Result<(), String> {
        let lists = [&self.goals, &self.scope_in, &self.scope_out, &self.notes];
        if self.brief.chars().count() > MAX_BRIEF {
            return Err(format!("The brief is longer than {MAX_BRIEF} characters."));
        }
        if lists.iter().any(|l| l.len() > MAX_ITEMS)
            || self.decisions.len() > MAX_ITEMS
            || self.deliverables.len() > MAX_ITEMS
            || self.changes.len() > MAX_ITEMS * 4
        {
            return Err(format!("A list holds more than {MAX_ITEMS} entries."));
        }
        let mut ids = HashSet::new();
        let mut texts: Vec<&str> = vec![&self.title];
        for item in lists.into_iter().flatten() {
            ids_ok(&mut ids, &item.id, self.next_id)?;
            texts.push(&item.text);
        }
        for d in &self.decisions {
            ids_ok(&mut ids, &d.id, self.next_id)?;
            texts.extend([d.question.as_str(), d.answer.as_str()]);
        }
        for d in &self.deliverables {
            ids_ok(&mut ids, &d.id, self.next_id)?;
            texts.extend([d.title.as_str(), d.agent_role.as_str()]);
            if d.depends_on.len() > MAX_LINKS
                || d.covers.len() > MAX_LINKS
                || d.criteria.len() > MAX_CRITERIA
            {
                return Err(format!("{} has too many links or criteria.", d.id));
            }
            texts.extend(d.depends_on.iter().chain(&d.covers).map(String::as_str));
            for c in &d.criteria {
                texts.extend([c.statement.as_str(), c.evidence.as_str()]);
            }
        }
        for c in &self.changes {
            texts.extend([
                c.item.as_str(),
                c.text.as_str(),
                c.action.as_str(),
                c.reason.as_str(),
            ]);
        }
        if texts.iter().any(|t| t.chars().count() > MAX_FIELD) {
            return Err(format!("A field is longer than {MAX_FIELD} characters."));
        }
        self.agent_boundaries.check()
    }
}

fn ids_ok<'a>(seen: &mut HashSet<&'a str>, id: &'a str, next: u32) -> Result<(), String> {
    let mut chars = id.chars();
    let prefix = chars.next().is_some_and(|c| c.is_ascii_uppercase());
    let number: Option<u32> = chars.as_str().parse().ok();
    if !prefix || !number.is_some_and(|n| n <= next) {
        return Err(format!("Invalid identifier: {}", clean(id)));
    }
    if !seen.insert(id) {
        return Err(format!("Duplicate identifier: {id}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mints_and_validates_identifiers() {
        let mut plan = Plan::default();
        let id = plan.mint('G');
        plan.goals.push(Item {
            id,
            text: "a".into(),
        });
        assert!(plan.check().is_ok());
        plan.scope_in.push(plan.goals[0].clone());
        assert!(plan.check().unwrap_err().contains("Duplicate"));
        plan.scope_in[0].id = "S99".into();
        assert!(plan.check().unwrap_err().contains("Invalid"));
    }

    #[test]
    fn enforces_bounds_and_strips_controls() {
        let plan = Plan {
            title: "x".repeat(MAX_FIELD + 1),
            ..Plan::default()
        };
        assert!(plan.check().is_err());
        assert_eq!(clean("a\u{0}b\nc"), "ab\nc");
    }
}
