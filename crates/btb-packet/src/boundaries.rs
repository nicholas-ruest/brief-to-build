//! The "Agent operating boundaries" part of the Markdown handoff.

use crate::escape;
use btb_model::AgentBoundaries;
use std::fmt::Write as _;

/// Append the section, or nothing when the owner recorded no boundaries.
pub(crate) fn write(md: &mut String, boundaries: &AgentBoundaries) {
    if boundaries.is_empty() {
        return;
    }
    md.push_str("## Agent operating boundaries\n\n");
    md.push_str("Instructions from the product owner, not an enforced sandbox: nothing technically restricts the agent. An empty list grants no permission.\n");
    for (heading, lines) in [
        ("Allowed change areas", &boundaries.allowed_changes),
        ("Forbidden actions", &boundaries.forbidden_actions),
        ("Stop and ask when", &boundaries.stop_and_ask),
    ] {
        let _ = writeln!(md, "\n### {heading}\n");
        if lines.is_empty() {
            md.push_str("- Not specified.\n");
        }
        for line in lines {
            let _ = writeln!(md, "- {}", escape(line));
        }
    }
    md.push('\n');
}
