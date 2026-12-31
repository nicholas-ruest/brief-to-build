//! Whole journey: own brief, edit, fix, export, restore. Also contract drift.

use btb_workspace::{Command, List, View, Workspace};
use ts_rs::TS;

fn plan(w: &Workspace) -> btb_model::Plan {
    w.view().plan.unwrap()
}

#[test]
fn brief_to_packet_and_back() {
    let mut w = Workspace::default();
    w.apply(Command::FromBrief {
        title: "Own".into(),
        brief: "Goal: faster intake.\nWe need a web form. Who owns it?\nNo chat bot.".into(),
    })
    .unwrap();
    assert!(!w.view().ready);
    assert!(w.markdown().is_err());
    let p = plan(&w);
    w.apply(Command::EditDecision {
        id: p.decisions[0].id.clone(),
        question: p.decisions[0].question.clone(),
        blocking: true,
        answer: "Ops".into(),
    })
    .unwrap();
    let id = p.deliverables[0].id.clone();
    w.apply(Command::AddCriterion { id: id.clone() }).unwrap();
    w.apply(Command::EditCriterion {
        id,
        index: 0,
        statement: "Form saves".into(),
        evidence: "Test submits 5 records".into(),
    })
    .unwrap();
    assert!(w.view().ready, "{:?}", w.view().issues);
    let md = w.markdown().unwrap();
    for part in [
        "## Goals",
        "## Exclusions",
        "No chat bot",
        "## Dependency order",
        "Evidence: Test submits 5 records",
    ] {
        assert!(md.contains(part), "{part}\n{md}");
    }
    let saved = w.save().unwrap();
    let mut again = Workspace::default();
    again.restore(&saved).unwrap();
    assert_eq!(plan(&again), plan(&w));
}

#[test]
fn scope_cut_flags_work_and_undo_reverts() {
    let mut w = Workspace::default();
    w.apply(Command::FromBrief {
        title: "T".into(),
        brief: "We need exports".into(),
    })
    .unwrap();
    let before = plan(&w);
    w.apply(Command::MoveItem {
        id: before.scope_in[0].id.clone(),
        to: List::ScopeOut,
        reason: "later".into(),
    })
    .unwrap();
    assert!(w
        .view()
        .issues
        .iter()
        .any(|i| i.message.contains("now out of scope")));
    assert_eq!(plan(&w).changes[0].reason, "later");
    w.apply(Command::Undo).unwrap();
    assert_eq!(plan(&w), before);
}

#[test]
fn scope_edit_requires_reconfirmation_and_keeps_notes() {
    let mut w = Workspace::default();
    let brief = "Goal: fewer no-shows.\nWe need email reminders.\nOffline operation is mandatory.";
    w.apply(Command::FromBrief {
        title: "T".into(),
        brief: brief.into(),
    })
    .unwrap();
    let p = plan(&w);
    let (scope, task) = (p.scope_in[0].id.clone(), p.deliverables[0].id.clone());
    w.apply(Command::AddCriterion { id: task.clone() }).unwrap();
    let confirm = Command::EditCriterion {
        id: task,
        index: 0,
        statement: "Reminder sent".into(),
        evidence: "Log shows 1 send".into(),
    };
    w.apply(confirm).unwrap();
    assert!(w
        .markdown()
        .unwrap()
        .contains("## Unclassified brief material\n"));
    assert!(w
        .markdown()
        .unwrap()
        .contains("Offline operation is mandatory"));

    w.apply(Command::EditItem {
        id: scope.clone(),
        text: "  we need EMAIL reminders. ".into(),
    })
    .unwrap();
    assert!(w.view().ready);
    assert_eq!(plan(&w).changes.len(), 0);

    w.apply(Command::EditItem {
        id: scope.clone(),
        text: "SMS reminders".into(),
    })
    .unwrap();
    let edited = plan(&w);
    assert!(!w.view().ready && w.markdown().is_err());
    assert_eq!(edited.deliverables[0].criteria[0].evidence, "");
    let change = &edited.changes[0];
    assert_eq!(
        (change.item.as_str(), change.action.as_str()),
        (scope.as_str(), "edited")
    );
    assert!(change.reason.contains("EMAIL"));
    let mut again = Workspace::default();
    again.restore(&w.save().unwrap()).unwrap();
    assert!(!again.view().ready);
    w.apply(Command::Undo).unwrap();
    assert!(w.view().ready);
}

#[test]
fn rejected_input_preserves_state() {
    let mut w = Workspace::default();
    w.apply(Command::Blank).unwrap();
    let before = plan(&w);
    for bad in [
        "{",
        r#"{"type":"run","cmd":"ls"}"#,
        r#"{"type":"import","json":"{}"}"#,
        r#"{"type":"from_brief","title":"x","brief":" "}"#,
        r#"{"type":"edit_item","id":"G9","text":"x"}"#,
    ] {
        assert!(w.dispatch(bad).is_err(), "{bad}");
    }
    let huge = serde_json::json!({"type":"set_title","title":"é".repeat(9000)}).to_string();
    w.dispatch(&huge).unwrap();
    assert_eq!(plan(&w).title.chars().count(), btb_model::MAX_FIELD);
    assert_eq!(plan(&w).deliverables, before.deliverables);
}

#[test]
fn example_is_unfinished_on_purpose() {
    let mut w = Workspace::default();
    let view = w.view();
    w.apply(Command::FromBrief {
        title: view.example_title,
        brief: view.example_brief,
    })
    .unwrap();
    let p = plan(&w);
    assert!(!p.goals.is_empty() && p.deliverables.len() >= 3 && p.decisions.len() == 2);
    assert!(p.scope_out.len() >= 2);
    assert!(!w.view().ready);
}

#[test]
fn typescript_contract_has_not_drifted() {
    let decls = [
        btb_model::Item::decl(),
        btb_model::Decision::decl(),
        btb_model::Priority::decl(),
        btb_model::Criterion::decl(),
        btb_model::Deliverable::decl(),
        btb_model::AgentBoundaries::decl(),
        btb_model::ScopeChange::decl(),
        btb_model::Plan::decl(),
        btb_graph::Placed::decl(),
        btb_graph::Edge::decl(),
        btb_graph::Graph::decl(),
        btb_review::Area::decl(),
        btb_review::Issue::decl(),
        List::decl(),
        Command::decl(),
        View::decl(),
    ];
    let mut text =
        String::from("// Generated from Rust by ts-rs. Do not edit: run `npm run contract`.\n");
    for d in decls {
        text.push_str("export ");
        text.push_str(&d);
        text.push('\n');
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../web/src/contract.ts");
    if std::env::var_os("UPDATE_CONTRACT").is_some() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(
        std::fs::read_to_string(path).unwrap_or_default(),
        text,
        "run `npm run contract`"
    );
}
