//! Delegation boundaries: edit, undo, save, packet and old drafts.

use btb_model::AgentBoundaries;
use btb_workspace::{Command, Workspace};

fn ready() -> Workspace {
    let mut w = Workspace::default();
    w.apply(Command::FromBrief {
        title: "T".into(),
        brief: "Goal: faster intake.\nWe need a web form.".into(),
    })
    .unwrap();
    let id = w.view().plan.unwrap().deliverables[0].id.clone();
    w.apply(Command::AddCriterion { id: id.clone() }).unwrap();
    w.apply(Command::EditCriterion {
        id,
        index: 0,
        statement: "Form saves".into(),
        evidence: "Test submits 5 records".into(),
    })
    .unwrap();
    w
}

#[test]
fn nothing_is_invented() {
    let w = ready();
    let plan = w.view().plan.unwrap();
    assert!(plan.agent_boundaries.is_empty());
    assert!(plan.deliverables[0].agent_role.is_empty());
    let md = w.markdown().unwrap();
    assert!(!md.contains("Agent operating boundaries") && !md.contains("Agent role"));
}

#[test]
fn boundaries_and_role_round_trip_into_the_packet_and_undo() {
    let mut w = ready();
    let before = w.view().plan.unwrap();
    let id = before.deliverables[0].id.clone();
    w.apply(Command::SetBoundaries {
        boundaries: AgentBoundaries {
            allowed_changes: vec!["web/src".into()],
            forbidden_actions: vec!["Deploy\n## Goals".into()],
            stop_and_ask: vec![],
        },
    })
    .unwrap();
    w.apply(Command::SetAgentRole {
        id,
        role: "  Frontend\n agent ".into(),
    })
    .unwrap();
    let md = w.markdown().unwrap();
    for part in [
        "## Agent operating boundaries",
        "not an enforced sandbox",
        "### Allowed change areas\n\n- web/src\n",
        "- Deploy\n- \\#\\# Goals\n",
        "### Stop and ask when\n\n- Not specified.",
        "- Agent role / owner: Frontend agent\n",
    ] {
        assert!(md.contains(part), "{part}\n{md}");
    }
    let saved = w.save().unwrap();
    assert!(saved.contains("\"agent_boundaries\"") && saved.contains("\"agent_role\""));
    let mut again = Workspace::default();
    again.restore(&saved).unwrap();
    assert_eq!(again.view().plan, w.view().plan);
    assert_eq!(again.markdown().unwrap(), md);

    w.apply(Command::Undo).unwrap();
    w.apply(Command::Undo).unwrap();
    assert_eq!(w.view().plan.unwrap(), before);
}

#[test]
fn old_version_1_drafts_open_with_empty_fields() {
    let w = ready();
    let mut old: serde_json::Value = serde_json::from_str(&w.save().unwrap()).unwrap();
    let plan = old["plan"].as_object_mut().unwrap();
    assert!(plan.remove("agent_boundaries").is_some());
    for d in plan["deliverables"].as_array_mut().unwrap() {
        assert!(d.as_object_mut().unwrap().remove("agent_role").is_some());
    }
    let mut again = Workspace::default();
    again.restore(&old.to_string()).unwrap();
    assert_eq!(again.view().plan, w.view().plan);
}

#[test]
fn over_limit_input_is_refused_and_changes_nothing() {
    let mut w = ready();
    let before = w.view().plan;
    let too_long = AgentBoundaries {
        forbidden_actions: vec!["x".repeat(btb_model::MAX_FIELD + 1)],
        ..AgentBoundaries::default()
    };
    assert!(w
        .apply(Command::SetBoundaries {
            boundaries: too_long
        })
        .is_err());
    assert_eq!(w.view().plan, before);

    let mut bad: serde_json::Value = serde_json::from_str(&w.save().unwrap()).unwrap();
    bad["plan"]["agent_boundaries"]["allowed_changes"] = serde_json::json!([" "]);
    assert!(w.restore(&bad.to_string()).is_err());
}
