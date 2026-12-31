//! Readiness rules. A plan is execution-ready only with zero blocking issues.

use btb_graph::Graph;
use btb_model::Plan;
use serde::Serialize;
use std::collections::HashSet;
use ts_rs::TS;

/// Which section of the editor an issue belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum Area {
    /// Goals.
    Goals,
    /// Scope boundaries.
    Scope,
    /// Open decisions.
    Decisions,
    /// Deliverables.
    Deliverables,
}

/// A review finding.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
pub struct Issue {
    /// Blocking issues prevent the handoff packet.
    pub blocking: bool,
    /// Editor section.
    pub area: Area,
    /// Entry to focus, or empty.
    pub target: String,
    /// What is wrong and what to do.
    pub message: String,
}

const VAGUE: [&str; 14] = [
    "fast",
    "quick",
    "quickly",
    "easy",
    "easily",
    "intuitive",
    "user-friendly",
    "better",
    "good",
    "nice",
    "robust",
    "seamless",
    "properly",
    "works",
];
const PLACEHOLDER: [&str; 4] = ["tbd", "todo", "???", "fixme"];

fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '?'))
        .map(str::to_string)
        .collect()
}

/// Whether evidence names something a reviewer can count or observe as pass/fail.
#[must_use]
pub fn is_measurable(evidence: &str) -> bool {
    let lower = evidence.to_lowercase();
    lower.chars().any(|c| c.is_ascii_digit())
        || words(&lower).iter().any(|w| {
            [
                "all",
                "every",
                "each",
                "zero",
                "no",
                "none",
                "exactly",
                "test",
                "tests",
                "log",
                "logs",
                "screenshot",
                "recording",
                "report",
                "demo",
                "passes",
                "shows",
                "returns",
                "matches",
                "rejected",
                "recorded",
            ]
            .contains(&w.as_str())
        })
}

fn has_placeholder(text: &str) -> bool {
    let marks_only = !text.trim().is_empty() && !text.chars().any(char::is_alphanumeric);
    marks_only
        || words(text).iter().any(|w| {
            PLACEHOLDER.contains(&w.as_str()) || PLACEHOLDER.contains(&w.trim_end_matches('?'))
        })
}

fn normal(text: &str) -> String {
    // Ignore how an entry is phrased, so "Don't add billing" conflicts with "billing".
    const PHRASING: [&str; 18] = [
        "no", "not", "dont", "wont", "shouldnt", "mustnt", "never", "do", "we", "should", "must",
        "will", "be", "is", "needed", "required", "build", "add",
    ];
    words(&text.replace(['\'', '\u{2019}'], ""))
        .iter()
        .map(|w| w.trim_end_matches('?'))
        .filter(|w| !w.is_empty() && !PHRASING.contains(w))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Run every rule.
#[must_use]
pub fn review(plan: &Plan, graph: &Graph) -> Vec<Issue> {
    let mut out = Vec::new();
    let mut push = |blocking, area, target: &str, message: String| {
        out.push(Issue {
            blocking,
            area,
            target: target.to_string(),
            message,
        });
    };
    if plan.goals.iter().all(|g| g.text.trim().is_empty()) {
        push(true, Area::Goals, "", "Add at least one goal.".into());
    }
    if plan.scope_in.is_empty() {
        push(true, Area::Scope, "", "Nothing is in scope yet.".into());
    }
    if plan.scope_out.is_empty() {
        push(
            false,
            Area::Scope,
            "",
            "No exclusions recorded. Name what you are not building.".into(),
        );
    }
    let goals = plan.goals.iter().map(|i| (Area::Goals, i));
    let bounds = plan
        .scope_in
        .iter()
        .chain(&plan.scope_out)
        .map(|i| (Area::Scope, i));
    for (area, item) in goals.chain(bounds) {
        if item.text.trim().is_empty() {
            push(
                true,
                area,
                &item.id,
                format!("{} is blank. Write it or remove it.", item.id),
            );
        }
    }
    let excluded: HashSet<String> = plan.scope_out.iter().map(|i| normal(&i.text)).collect();
    for item in &plan.scope_in {
        let key = normal(&item.text);
        if !key.is_empty() && excluded.contains(&key) {
            push(
                true,
                Area::Scope,
                &item.id,
                format!("{} is both in and out of scope.", item.id),
            );
        }
        if !plan
            .deliverables
            .iter()
            .any(|d| d.covers.contains(&item.id))
        {
            push(
                true,
                Area::Scope,
                &item.id,
                format!("No deliverable covers in-scope item {}.", item.id),
            );
        }
    }
    for d in &plan.decisions {
        if d.question.trim().is_empty() {
            push(
                true,
                Area::Decisions,
                &d.id,
                format!("{} has no question.", d.id),
            );
        } else if d.answer.trim().is_empty() || has_placeholder(&d.answer) {
            let kind = if d.blocking {
                "Blocking question"
            } else {
                "Open question"
            };
            push(
                d.blocking,
                Area::Decisions,
                &d.id,
                format!("{kind} {} is unanswered.", d.id),
            );
        }
    }
    if plan.deliverables.is_empty() {
        push(
            true,
            Area::Deliverables,
            "",
            "Add at least one deliverable.".into(),
        );
    }
    let inside: HashSet<&str> = plan.scope_in.iter().map(|i| i.id.as_str()).collect();
    for d in &plan.deliverables {
        let id = d.id.as_str();
        let mut task = |blocking, message: String| push(blocking, Area::Deliverables, id, message);
        if d.title.trim().is_empty() {
            task(true, format!("{id} needs a title."));
        }
        for c in &d.covers {
            if plan.scope_out.iter().any(|i| &i.id == c) {
                task(
                    true,
                    format!("{id} delivers {c}, which is now out of scope."),
                );
            } else if !inside.contains(c.as_str()) {
                task(true, format!("{id} covers {c}, which no longer exists."));
            }
        }
        if d.covers.is_empty() {
            task(true, format!("{id} is not linked to any in-scope item."));
        }
        if d.criteria.is_empty() {
            task(true, format!("{id} has no acceptance criterion."));
        }
        for (n, c) in d.criteria.iter().enumerate() {
            let n = n + 1;
            let (s, e) = (c.statement.trim(), c.evidence.trim());
            if s.is_empty() {
                task(
                    true,
                    format!("{id} criterion {n} does not say what must be true."),
                );
            }
            if e.is_empty() {
                task(
                    true,
                    format!("{id} criterion {n} has no acceptance evidence."),
                );
            } else if !is_measurable(e) {
                task(true, format!("{id} criterion {n} evidence is not measurable. Name a number, test, log or demo result."));
            }
            if has_placeholder(s) || has_placeholder(e) {
                task(
                    true,
                    format!("{id} criterion {n} still contains a placeholder."),
                );
            }
            if words(s).iter().any(|w| VAGUE.contains(&w.as_str()))
                && !s.chars().any(|c| c.is_ascii_digit())
            {
                task(
                    false,
                    format!("{id} criterion {n} uses vague wording. State a threshold."),
                );
            }
        }
        for other in &d.depends_on {
            if let Some(p) = plan.deliverables.iter().find(|p| &p.id == other) {
                if p.priority > d.priority {
                    task(false, format!("{id} outranks its predecessor {other}."));
                }
            }
        }
    }
    for (task, missing) in &graph.missing {
        push(
            true,
            Area::Deliverables,
            task,
            format!("{task} depends on {missing}, which does not exist."),
        );
    }
    for cycle in &graph.cycles {
        let target = cycle.first().map_or("", String::as_str);
        push(
            true,
            Area::Deliverables,
            target,
            format!("Dependency cycle: {}.", cycle.join(" \u{2192} ")),
        );
    }
    out.sort_by_key(|i| !i.blocking);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use btb_model::{Criterion, Decision, Deliverable, Item};

    fn ready() -> Plan {
        let item = |id: &str, text: &str| Item {
            id: id.into(),
            text: text.into(),
        };
        Plan {
            goals: vec![item("G1", "Cut no-shows")],
            scope_in: vec![item("S2", "Reminders")],
            scope_out: vec![item("X3", "Billing")],
            deliverables: vec![Deliverable {
                id: "D4".into(),
                title: "Reminders".into(),
                covers: vec!["S2".into()],
                criteria: vec![Criterion {
                    statement: "Sent a day ahead".into(),
                    evidence: "Log shows 100%".into(),
                }],
                ..Deliverable::default()
            }],
            next_id: 4,
            ..Plan::default()
        }
    }

    fn blockers(plan: &Plan) -> Vec<String> {
        review(plan, &btb_graph::analyse(plan))
            .into_iter()
            .filter(|i| i.blocking)
            .map(|i| i.message)
            .collect()
    }

    #[test]
    fn a_complete_plan_is_clear() {
        assert!(blockers(&ready()).is_empty());
    }

    #[test]
    fn placeholder_answers_and_phrased_conflicts_block() {
        for answer in ["TBD?", "todo??", "?", "???", "Fixme."] {
            let mut p = ready();
            p.decisions.push(Decision {
                id: "Q5".into(),
                question: "Who?".into(),
                blocking: true,
                answer: answer.into(),
            });
            assert!(
                blockers(&p).iter().any(|m| m.contains("Q5 is unanswered")),
                "{answer}"
            );
        }
        let mut p = ready();
        p.scope_out[0].text = "Don\u{2019}t add reminders".into();
        assert!(blockers(&p).iter().any(|m| m.contains("both in and out")));
    }

    #[test]
    fn each_defect_blocks() {
        let mut p = ready();
        p.decisions.push(Decision {
            id: "Q5".into(),
            question: "Who?".into(),
            blocking: true,
            answer: String::new(),
        });
        p.deliverables[0].depends_on = vec!["D9".into()];
        p.deliverables[0].criteria[0].evidence = "it feels right".into();
        let text = blockers(&p).join("|");
        for expected in [
            "Q5 is unanswered",
            "D9, which does not exist",
            "not measurable",
        ] {
            assert!(text.contains(expected), "{expected}: {text}");
        }
        let mut moved = ready();
        let item = moved.scope_in.remove(0);
        moved.scope_out.push(item);
        assert!(blockers(&moved)
            .iter()
            .any(|m| m.contains("now out of scope")));
    }
}
