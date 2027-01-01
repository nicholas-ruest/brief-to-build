//! Exercise the production binary against a real Git index.
use serde_json::{json, Value};
use std::{fs, path::Path, process::Command};

fn git(dir: &Path, args: &[&str]) {
    assert!(Command::new("git")
        .args(args)
        .current_dir(dir)
        .status()
        .unwrap()
        .success());
}

fn invoke(dir: &Path, args: &[&str], code: i32) -> Value {
    let result = Command::new(env!("CARGO_BIN_EXE_btb"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    let value: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(result.status.code(), Some(code), "{value}");
    value
}

fn gate(dir: &Path, mode: &str, code: i32) -> Value {
    invoke(dir, &[mode, "D3"], code)
}

#[test]
fn committed_contract_controls_work_and_staged_renames() {
    let dir = std::env::temp_dir().join(format!("btb-gates-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    git(&dir, &["init", "-q"]);
    git(&dir, &["config", "user.email", "agent@example.invalid"]);
    git(&dir, &["config", "user.name", "Test agent"]);
    fs::create_dir(dir.join(".btb")).unwrap();
    fs::create_dir(dir.join("src")).unwrap();
    let plan = dir.join(".btb/plan.json");
    let mut doc: Value = serde_json::from_str(include_str!("../../../examples/plan.json")).unwrap();
    fs::write(&plan, doc.to_string()).unwrap();
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "-qm", "contract"]);
    gate(&dir, "start", 0);
    invoke(
        &dir,
        &[
            "start",
            "D3",
            "src/validator.rs",
            "tests/validation/empty.rs",
        ],
        0,
    );
    for denied in [
        "tests/validation-other/a",
        "tests/validation/../../other",
        ".btb/plan.json",
    ] {
        invoke(&dir, &["start", "D3", denied], 1);
    }
    gate(&dir, "check", 1);
    fs::write(dir.join("src/validator.rs"), "validator").unwrap();
    git(&dir, &["add", "."]);
    gate(&dir.join("src"), "check", 0);
    git(&dir, &["commit", "-qm", "implementation"]);
    git(&dir, &["mv", "src/validator.rs", "outside.rs"]);
    doc["plan"]["agent_boundaries"]["allowed_changes"] = json!(["path:outside.rs"]);
    fs::write(&plan, doc.to_string()).unwrap();
    git(&dir, &["add", ".btb"]);
    let report = gate(&dir, "check", 1);
    for path in ["outside.rs", ".btb/plan.json"] {
        assert!(report["blockers"]
            .as_array()
            .unwrap()
            .contains(&json!(format!("Outside allowed paths: {path}"))));
    }
    let mut prior = doc["plan"]["deliverables"][0].clone();
    prior["id"] = json!("D5");
    doc["plan"]["deliverables"]
        .as_array_mut()
        .unwrap()
        .push(prior);
    doc["plan"]["next_id"] = json!(5);
    doc["plan"]["deliverables"][0]["depends_on"] = json!(["D5"]);
    fs::write(&plan, doc.to_string()).unwrap();
    let ledger = dir.join(".btb/accepted.json");
    fs::write(&ledger, "[]").unwrap();
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "-qm", "dependent task"]);
    gate(&dir, "start", 1);
    fs::write(&ledger, r#"["D5"]"#).unwrap();
    git(&dir, &["add", "."]);
    gate(&dir, "start", 1);
    git(&dir, &["commit", "-qm", "accepted"]);
    gate(&dir, "start", 0);
    fs::remove_dir_all(dir).unwrap();
}
