use super::*;

#[test]
fn places_sections_questions_and_exclusions() {
    let plan = triage(
        "T",
        "Goals:\n- Fewer no-shows\nWe need SMS reminders. No mobile app. Who pays for SMS?\nOut of scope:\n1. billing",
    )
    .unwrap();
    assert!(plan.goals.iter().any(|g| g.text == "Fewer no-shows"));
    assert!(plan
        .decisions
        .iter()
        .any(|d| d.question.starts_with("Who pays")));
    assert!(plan.scope_out.iter().any(|i| i.text == "No mobile app"));
    assert!(plan.scope_out.iter().any(|i| i.text == "billing"));
    assert!(plan
        .deliverables
        .iter()
        .all(|d| d.criteria.is_empty() && d.depends_on.is_empty()));
}

fn texts(items: &[Item]) -> Vec<&str> {
    items.iter().map(|i| i.text.as_str()).collect()
}

#[test]
fn negated_sentences_never_become_work() {
    for s in [
        "We should not build billing.",
        "We must not add billing.",
        "Don\u{2019}t add billing.",
        "Billing is not needed.",
        "Billing should not be built.",
    ] {
        let plan = triage("t", s).unwrap();
        assert!(
            plan.scope_in.is_empty() && plan.deliverables.is_empty(),
            "{s}"
        );
        assert_eq!(plan.scope_out.len(), 1, "{s}");
    }
    let plan = triage("t", "Patients should not have to log in.").unwrap();
    assert!(plan.scope_in.is_empty() && plan.scope_out.is_empty());
    assert!(plan.decisions[0].blocking);
    let plan = triage("t", "We need to show no-shows.").unwrap();
    assert_eq!(plan.scope_in.len(), 1);
}

#[test]
fn negated_headings_exclude_or_ask() {
    for h in [
        "Don't build:",
        "Not needed:",
        "Must not have:",
        "Won\u{2019}t have",
        "Things we should not build here:",
        "## Do not add",
    ] {
        let plan = triage("t", &format!("Requirements:\n- reminders\n{h}\n- billing")).unwrap();
        assert_eq!(texts(&plan.scope_in), ["reminders"], "{h}");
        assert_eq!(texts(&plan.scope_out), ["billing"], "{h}");
    }
    let plan = triage("t", "Should not need:\n- billing").unwrap();
    assert!(plan.scope_in.is_empty());
    assert_eq!(plan.decisions[0].question, "billing");
    let plan = triage("t", "Don't build: billing").unwrap();
    assert_eq!(texts(&plan.scope_out), ["billing"]);
}

#[test]
fn bare_headings_and_cross_bucket_repeats() {
    let plan = triage("t", "Requirements:\n- reminders\nOut of scope\n- billing").unwrap();
    assert_eq!(texts(&plan.scope_out), ["billing"]);
    assert_eq!(texts(&plan.scope_in), ["reminders"]);
    let plan = triage(
        "t",
        "Scope:\n- billing\n- billing\nOut of scope:\n- billing",
    )
    .unwrap();
    assert_eq!(texts(&plan.scope_in), ["billing"]);
    assert_eq!(texts(&plan.scope_out), ["billing"]);
}

#[test]
fn keeps_unplaced_text_and_rejects_bad_input() {
    let plan = triage("", "The clinic has three sites").unwrap();
    assert_eq!(plan.notes.len(), 1);
    assert_eq!(plan.title, "Untitled project");
    assert!(triage("t", "  \n").is_err());
    assert!(triage("t", &"a".repeat(MAX_BRIEF + 1)).is_err());
}

#[test]
fn splits_sentences_and_reads_priority() {
    assert_eq!(
        sentences("Version 2.5 ships. Then e.g. this."),
        ["Version 2.5 ships", "Then e.g. this"]
    );
    assert_eq!(priority("It must work"), Priority::Must);
    assert_eq!(priority("Would be nice to export"), Priority::Could);
}
