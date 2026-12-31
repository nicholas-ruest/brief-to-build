# ADR 0005: Cycles and missing predecessors are editable findings
Status: accepted

**Context.** Scope changes naturally leave dangling or circular links.
**Options.** Reject the edit; silently delete links; accept and block export.
**Decision.** Accept them in the draft, explain them, and refuse the handoff until repaired. Only limits and identifier rules reject a plan outright.
**Consequences.** Deleting work never silently changes another deliverable. Draft JSON may contain broken links and is marked `draft`.
**Evidence.** `btb-review` tests; "scope change" browser journey.
