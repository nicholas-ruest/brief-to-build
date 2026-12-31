//! The editing state machine. Every change is applied to a copy, validated,
//! and only then accepted, so a rejected command leaves the plan untouched.

use btb_graph::Graph;
use btb_model::{
    clean, AgentBoundaries, Criterion, Decision, Deliverable, Item, Plan, Priority, ScopeChange,
    MAX_ITEMS,
};
use btb_review::Issue;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub mod example;

const UNDO_DEPTH: usize = 40;

/// Editable text lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum List {
    /// Goals.
    Goals,
    /// Included work.
    ScopeIn,
    /// Exclusions.
    ScopeOut,
    /// Unplaced brief lines.
    Notes,
}

/// Everything the interface can ask for.
#[derive(Debug, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
// Field docs would be copied into the generated TypeScript contract.
#[allow(missing_docs)]
pub enum Command {
    /// Triage a brief into a new draft.
    FromBrief { title: String, brief: String },
    /// Start with an empty plan.
    Blank,
    /// Replace the plan with an exported document.
    Import { json: String },
    /// Rename the project.
    SetTitle { title: String },
    /// Append to a list.
    AddItem { list: List, text: String },
    /// Rewrite a list entry.
    EditItem { id: String, text: String },
    /// Delete a list entry.
    RemoveItem { id: String, reason: String },
    /// Re-file a list entry, for example to cut it from scope.
    MoveItem {
        id: String,
        to: List,
        reason: String,
    },
    /// Open a decision.
    AddDecision { question: String },
    /// Update or answer a decision.
    EditDecision {
        id: String,
        question: String,
        blocking: bool,
        answer: String,
    },
    /// Delete a decision.
    RemoveDecision { id: String },
    /// Add a deliverable, optionally covering scope.
    AddDeliverable { title: String, covers: Vec<String> },
    /// Update a deliverable's header and links.
    EditDeliverable {
        id: String,
        title: String,
        priority: Priority,
        depends_on: Vec<String>,
        covers: Vec<String>,
    },
    /// Delete a deliverable. Dependents then report a missing predecessor.
    RemoveDeliverable { id: String },
    /// Name the agent role or owner of a deliverable; empty clears it.
    SetAgentRole { id: String, role: String },
    /// Replace the delegation boundaries.
    SetBoundaries { boundaries: AgentBoundaries },
    /// Append a blank acceptance criterion.
    AddCriterion { id: String },
    /// Update a criterion.
    EditCriterion {
        id: String,
        index: u32,
        statement: String,
        evidence: String,
    },
    /// Delete a criterion.
    RemoveCriterion { id: String, index: u32 },
    /// Revert the last change.
    Undo,
}

/// What the interface renders.
#[derive(Serialize, TS)]
pub struct View {
    /// The plan, if one is open.
    pub plan: Option<Plan>,
    /// Dependency analysis.
    pub graph: Graph,
    /// Review findings, blocking first.
    pub issues: Vec<Issue>,
    /// True when the handoff packet can be exported.
    pub ready: bool,
    /// Whether undo is available.
    pub can_undo: bool,
    /// A realistic optional example.
    pub example_title: String,
    /// The example brief text.
    pub example_brief: String,
}

/// The open plan and its history.
#[derive(Default)]
pub struct Workspace {
    plan: Option<Plan>,
    undo: Vec<Option<Plan>>,
}

fn list_of(plan: &mut Plan, list: List) -> &mut Vec<Item> {
    match list {
        List::Goals => &mut plan.goals,
        List::ScopeIn => &mut plan.scope_in,
        List::ScopeOut => &mut plan.scope_out,
        List::Notes => &mut plan.notes,
    }
}

fn locate(plan: &mut Plan, id: &str) -> Result<(List, usize), String> {
    for list in [List::Goals, List::ScopeIn, List::ScopeOut, List::Notes] {
        if let Some(i) = list_of(plan, list).iter().position(|x| x.id == id) {
            return Ok((list, i));
        }
    }
    Err(format!("No entry {id}."))
}

fn task<'a>(plan: &'a mut Plan, id: &str) -> Result<&'a mut Deliverable, String> {
    plan.deliverables
        .iter_mut()
        .find(|d| d.id == id)
        .ok_or_else(|| format!("No deliverable {id}."))
}

fn prefix(list: List) -> char {
    match list {
        List::Goals => 'G',
        List::ScopeIn => 'S',
        List::ScopeOut => 'X',
        List::Notes => 'N',
    }
}

fn is_scope(list: List) -> bool {
    matches!(list, List::ScopeIn | List::ScopeOut)
}

fn record(plan: &mut Plan, item: &Item, action: &str, reason: &str) {
    if plan.changes.len() >= MAX_ITEMS * 4 {
        plan.changes.remove(0);
    }
    plan.changes.push(ScopeChange {
        item: item.id.clone(),
        text: item.text.clone(),
        action: action.into(),
        reason: clean(reason.trim()),
    });
}

/// Text with case, spacing and closing punctuation ignored.
fn meaning(text: &str) -> String {
    let flat = text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    flat.trim_end_matches(['.', '!', ';']).to_string()
}

fn unique(mut ids: Vec<String>) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    ids.retain(|i| !i.trim().is_empty() && seen.insert(i.clone()));
    ids
}

fn edit(plan: &mut Plan, command: Command) -> Result<(), String> {
    match command {
        Command::SetTitle { title } => plan.title = clean(&title),
        Command::AddItem { list, text } => {
            let item = Item {
                id: plan.mint(prefix(list)),
                text: clean(&text),
            };
            if is_scope(list) {
                let action = if list == List::ScopeIn {
                    "added"
                } else {
                    "excluded"
                };
                record(plan, &item, action, "");
            }
            list_of(plan, list).push(item);
        }
        Command::EditItem { id, text } => {
            let (list, i) = locate(plan, &id)?;
            let text = clean(&text);
            let old = std::mem::replace(&mut list_of(plan, list)[i].text, text.clone());
            if is_scope(list) && meaning(&old) != meaning(&text) {
                let item = Item { id, text };
                record(plan, &item, "edited", &format!("was: {old}"));
                // Evidence proved the old wording, so it must be confirmed again.
                for d in plan
                    .deliverables
                    .iter_mut()
                    .filter(|d| d.covers.contains(&item.id))
                {
                    for c in &mut d.criteria {
                        c.evidence.clear();
                    }
                }
            }
        }
        Command::RemoveItem { id, reason } => {
            let (list, i) = locate(plan, &id)?;
            let item = list_of(plan, list).remove(i);
            if is_scope(list) {
                record(plan, &item, "removed", &reason);
            }
        }
        Command::MoveItem { id, to, reason } => {
            let (from, i) = locate(plan, &id)?;
            if from == to {
                return Ok(());
            }
            let mut item = list_of(plan, from).remove(i);
            // Between in and out the id is kept, so affected deliverables are flagged.
            if !(is_scope(from) && is_scope(to)) {
                item.id = plan.mint(prefix(to));
            }
            if is_scope(to) || is_scope(from) {
                let action = match to {
                    List::ScopeIn => "moved in",
                    List::ScopeOut => "moved out",
                    _ => "removed",
                };
                record(plan, &item, action, &reason);
            }
            list_of(plan, to).push(item);
        }
        Command::AddDecision { question } => {
            let id = plan.mint('Q');
            plan.decisions.push(Decision {
                id,
                question: clean(&question),
                blocking: true,
                answer: String::new(),
            });
        }
        Command::EditDecision {
            id,
            question,
            blocking,
            answer,
        } => {
            let d = plan
                .decisions
                .iter_mut()
                .find(|d| d.id == id)
                .ok_or_else(|| format!("No decision {id}."))?;
            d.question = clean(&question);
            d.blocking = blocking;
            d.answer = clean(&answer);
        }
        Command::RemoveDecision { id } => plan.decisions.retain(|d| d.id != id),
        Command::AddDeliverable { title, covers } => {
            let id = plan.mint('D');
            plan.deliverables.push(Deliverable {
                id,
                title: clean(&title),
                covers: unique(covers),
                ..Deliverable::default()
            });
        }
        Command::EditDeliverable {
            id,
            title,
            priority,
            depends_on,
            covers,
        } => {
            let d = task(plan, &id)?;
            d.title = clean(&title);
            d.priority = priority;
            d.depends_on = unique(depends_on);
            d.covers = unique(covers);
        }
        Command::RemoveDeliverable { id } => {
            task(plan, &id)?;
            plan.deliverables.retain(|d| d.id != id);
        }
        Command::SetAgentRole { id, role } => {
            let role = role.split_whitespace().collect::<Vec<_>>().join(" ");
            task(plan, &id)?.agent_role = clean(&role);
        }
        Command::SetBoundaries { boundaries } => plan.agent_boundaries = boundaries.tidied(),
        Command::AddCriterion { id } => task(plan, &id)?.criteria.push(Criterion::default()),
        Command::EditCriterion {
            id,
            index,
            statement,
            evidence,
        } => {
            let c = task(plan, &id)?
                .criteria
                .get_mut(index as usize)
                .ok_or("No such criterion.")?;
            c.statement = clean(&statement);
            c.evidence = clean(&evidence);
        }
        Command::RemoveCriterion { id, index } => {
            let criteria = &mut task(plan, &id)?.criteria;
            if index as usize >= criteria.len() {
                return Err("No such criterion.".into());
            }
            criteria.remove(index as usize);
        }
        Command::FromBrief { .. } | Command::Blank | Command::Import { .. } | Command::Undo => {
            return Err("Not an edit.".into());
        }
    }
    Ok(())
}

impl Workspace {
    /// Apply one JSON command.
    ///
    /// # Errors
    /// Returns a reason; the workspace is unchanged.
    pub fn dispatch(&mut self, json: &str) -> Result<(), String> {
        if json.len() > btb_packet::MAX_IMPORT * 2 {
            return Err("That input is too large.".into());
        }
        let command: Command =
            serde_json::from_str(json).map_err(|_| "Unrecognised command.".to_string())?;
        self.apply(command)
    }

    /// Apply one command.
    ///
    /// # Errors
    /// Returns a reason; the workspace is unchanged.
    pub fn apply(&mut self, command: Command) -> Result<(), String> {
        let next = match command {
            Command::Undo => {
                self.plan = self.undo.pop().ok_or("Nothing to undo.")?;
                return Ok(());
            }
            Command::FromBrief { title, brief } => btb_intake::triage(&title, &brief)?,
            Command::Blank => Plan {
                title: "Untitled project".into(),
                ..Plan::default()
            },
            Command::Import { json } => btb_packet::from_json(&json)?,
            other => {
                let mut next = self.plan.clone().ok_or("Start a plan first.")?;
                edit(&mut next, other)?;
                next
            }
        };
        next.check()?;
        if self.plan.as_ref() != Some(&next) {
            self.undo.push(self.plan.replace(next));
            if self.undo.len() > UNDO_DEPTH {
                self.undo.remove(0);
            }
        }
        Ok(())
    }

    /// Serialise the open plan.
    ///
    /// # Errors
    /// Fails when nothing is open.
    pub fn save(&self) -> Result<String, String> {
        self.plan
            .as_ref()
            .map(btb_packet::to_json)
            .ok_or_else(|| "There is no plan to save.".into())
    }

    /// Reopen a persisted plan.
    ///
    /// # Errors
    /// Rejects malformed or foreign documents.
    pub fn restore(&mut self, json: &str) -> Result<(), String> {
        self.plan = Some(btb_packet::from_json(json)?);
        self.undo.clear();
        Ok(())
    }

    /// Markdown handoff.
    ///
    /// # Errors
    /// Refused while blocked.
    pub fn markdown(&self) -> Result<String, String> {
        btb_packet::to_markdown(self.plan.as_ref().ok_or("There is no plan to export.")?)
    }

    /// Build the view.
    #[must_use]
    pub fn view(&self) -> View {
        let graph = self
            .plan
            .as_ref()
            .map(btb_graph::analyse)
            .unwrap_or_default();
        let issues = self
            .plan
            .as_ref()
            .map(|p| btb_review::review(p, &graph))
            .unwrap_or_default();
        View {
            ready: self.plan.is_some() && !issues.iter().any(|i| i.blocking),
            plan: self.plan.clone(),
            graph,
            issues,
            can_undo: !self.undo.is_empty(),
            example_title: example::TITLE.into(),
            example_brief: example::BRIEF.into(),
        }
    }

    /// The view as JSON.
    #[must_use]
    pub fn view_json(&self) -> String {
        serde_json::to_string(&self.view()).unwrap_or_default()
    }
}
