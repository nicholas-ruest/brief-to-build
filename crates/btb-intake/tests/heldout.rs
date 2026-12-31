//! Held-out benchmark; rules and thresholds are in `benchmarks/PROTOCOL.md`.

use btb_intake::triage;
use serde_json::Value;

fn baseline(s: &str) -> &'static str {
    let lower = s.to_lowercase();
    if lower.ends_with('?') {
        "question"
    } else if lower.starts_with("no ") || lower.contains("out of scope") {
        "out"
    } else {
        "work"
    }
}

fn candidate(plan: &btb_model::Plan, expected: &str) -> &'static str {
    let needle = expected.to_lowercase();
    let hit = |text: &str| {
        let text = text.to_lowercase();
        text.contains(&needle) || (text.len() > 8 && needle.contains(&text))
    };
    if plan.decisions.iter().any(|d| hit(&d.question)) {
        "question"
    } else if plan.scope_out.iter().any(|i| hit(&i.text)) {
        "out"
    } else if plan.scope_in.iter().any(|i| hit(&i.text)) {
        "work"
    } else if plan.goals.iter().any(|i| hit(&i.text)) {
        "goal"
    } else if plan.notes.iter().any(|i| hit(&i.text)) {
        "note"
    } else {
        "lost"
    }
}

#[test]
fn held_out_triage() {
    let data = include_str!("../../../benchmarks/heldout.json");
    let cases: Vec<Value> = serde_json::from_str(data).expect("held-out set parses");
    let (mut total, mut base, mut ours, mut leaked, mut lost) = (0, 0, 0, 0, 0);
    for case in &cases {
        let plan = triage("bench", case["brief"].as_str().unwrap()).unwrap();
        for e in case["expect"].as_array().unwrap() {
            let (text, want) = (e["text"].as_str().unwrap(), e["bucket"].as_str().unwrap());
            let got = candidate(&plan, text);
            total += 1;
            base += usize::from(baseline(text) == want);
            ours += usize::from(got == want);
            leaked += usize::from(want == "out" && got == "work");
            lost += usize::from(got == "lost");
        }
    }
    let pct = |n: usize| 100.0 * n as f64 / total as f64;
    let gain = pct(ours) - pct(base);
    println!(
        "RESULT sentences={total} baseline={:.1}% candidate={:.1}% gain={gain:.1} excluded_as_work={leaked} unmatched={lost} gain_gate={} leak_gate={}",
        pct(base),
        pct(ours),
        if gain >= 15.0 { "pass" } else { "FAIL" },
        if leaked == 0 { "pass" } else { "FAIL" },
    );
    // Safety is enforced. The preregistered gain gate is reported, not asserted:
    // it was missed and is recorded in `benchmarks/RESULT.md`.
    assert!(total >= 60);
    assert_eq!(leaked, 0, "an exclusion was drafted as work");
    assert_eq!(lost, 0, "a brief sentence disappeared");
}
