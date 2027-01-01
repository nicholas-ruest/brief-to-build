//! Headless entry points for drafting, selecting work and checking the Git index.

use serde_json::{json, Value};
use std::{collections::HashSet, env, io::Read, process::Command};

const USAGE: &str = "btb draft TITLE < brief.txt | btb start TASK [PATH ...] | btb check TASK";
const PLAN: &str = "HEAD:.btb/plan.json";
const ACCEPTED: &str = "HEAD:.btb/accepted.json";

fn git(args: &[&str]) -> Result<Vec<u8>, String> {
    let result = Command::new("git")
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;
    if !result.status.success() {
        return Err(String::from_utf8_lossy(&result.stderr).trim().to_string());
    }
    Ok(result.stdout)
}

fn document(spec: &str) -> Result<String, String> {
    String::from_utf8(git(&["show", spec])?).map_err(|_| format!("Invalid UTF-8 in {spec}"))
}

// A trailing slash admits descendants. A plain entry admits exactly one file.
fn valid_rule(path: &str) -> bool {
    let base = path.strip_suffix('/').unwrap_or(path);
    !base
        .split('/')
        .any(|part| matches!(part, "" | "." | ".." | ".git" | ".btb"))
        && !path.contains(['*', '?', '[', ']', '\\'])
        && !path.chars().any(char::is_control)
}

fn valid_candidate(path: &str) -> bool {
    !path
        .split('/')
        .any(|part| matches!(part, "" | "." | ".." | ".btb" | ".git"))
}

fn staged_paths() -> Result<Vec<String>, String> {
    let raw = git(&[
        "diff",
        "--cached",
        "--no-renames",
        "--no-relative",
        "--ignore-submodules=none",
        "--name-only",
        "-z",
        "HEAD",
        "--",
    ])?;
    raw.split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| String::from_utf8(p.to_vec()).map_err(|_| "Cannot check a non-UTF-8 path".into()))
        .collect()
}

fn evaluate(mode: &str, id: &str, proposed: &[String]) -> Result<(Value, bool), String> {
    let plan = btb_packet::from_json(&document(PLAN)?)?;
    let issues = btb_review::review(&plan, &btb_graph::analyse(&plan));
    let task = plan
        .deliverables
        .iter()
        .find(|d| d.id == id)
        .ok_or_else(|| format!("Unknown deliverable {id}"))?;
    let mut blockers = Vec::new();
    if issues.iter().any(|i| i.blocking) {
        blockers.push("Resolve blocking plan findings".to_owned());
    }
    let mut rules = Vec::new();
    for entry in &plan.agent_boundaries.allowed_changes {
        if let Some(path) = entry.strip_prefix("path:") {
            let path = path.trim();
            if valid_rule(path) {
                rules.push(path);
            } else {
                blockers.push(format!("Invalid path rule: {entry}"));
            }
        }
    }
    if rules.is_empty() {
        blockers.push("No explicit path: rule in allowed_changes".into());
    }
    if !task.depends_on.is_empty() {
        let accepted: HashSet<String> = serde_json::from_str(&document(ACCEPTED)?)
            .map_err(|e| format!("Invalid accepted task list: {e}"))?;
        for dependency in &task.depends_on {
            if !accepted.contains(dependency) {
                blockers.push(format!("Await acceptance of {dependency}"));
            }
        }
    }
    let staged = if mode == "check" {
        let paths = staged_paths()?;
        if paths.is_empty() {
            blockers.push("No staged changes to check".into());
        }
        Some(paths)
    } else {
        None
    };
    for path in staged.as_deref().unwrap_or(proposed) {
        let within_rule = rules.iter().any(|rule| {
            if rule.ends_with('/') {
                path.starts_with(rule)
            } else {
                path == rule
            }
        });
        if !valid_candidate(path) || !within_rule {
            blockers.push(format!("Outside allowed paths: {path}"));
        }
    }
    let pass = blockers.is_empty();
    let scope: Vec<_> = plan
        .scope_in
        .iter()
        .filter(|s| task.covers.contains(&s.id))
        .collect();
    Ok((
        json!({"status": if pass {"pass"} else {"blocked"}, "gate": mode, "task": task, "scope": scope,
        "exclusions": plan.scope_out, "decisions": plan.decisions, "boundaries": plan.agent_boundaries,
        "issues": issues, "blockers": blockers, "staged_paths": staged, "proposed_paths": proposed}),
        pass,
    ))
}

fn run() -> Result<i32, String> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [help] if help == "--help" => {
            println!("{USAGE}");
            Ok(0)
        }
        [mode, title] if mode == "draft" => {
            let mut brief = String::new();
            std::io::stdin()
                .take(160_001)
                .read_to_string(&mut brief)
                .map_err(|e| e.to_string())?;
            let plan = btb_intake::triage(title, &brief)?;
            println!("{}", btb_packet::to_json(&plan));
            Ok(0)
        }
        [mode, task, paths @ ..] if mode == "start" || (mode == "check" && paths.is_empty()) => {
            let (report, pass) = evaluate(mode, task, paths)?;
            println!("{report}");
            Ok(if pass { 0 } else { 1 })
        }
        _ => Err(USAGE.into()),
    }
}

fn main() {
    let code = run().unwrap_or_else(|message| {
        println!("{}", json!({"status":"error","message":message}));
        2
    });
    std::process::exit(code);
}
