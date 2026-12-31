# ADR 0009: Delegation boundaries are written instructions, not permissions
Status: accepted

**Context.** An owner handing work to a coding agent needs to say what may change, what must not happen and when to stop.
**Options.** Leave it to free text; generate defaults; optional owner-written lists; a sandbox.
**Decision.** Three optional lists (allowed change areas, forbidden actions, stop-and-ask) and an optional role per deliverable, validated in Rust and copied into the handoff. Nothing is pre-filled. Over-long lines are rejected rather than clipped, because a shortened rule could mean something else. Version 1 files without these fields still open.
**Consequences.** The UI and packet state that nothing is enforced. Files saved with these fields cannot be opened by a build that predates them.
**Evidence.** `btb-model/src/boundaries.rs`, `btb-packet/src/boundaries.rs`, `e2e/boundaries.spec.ts`.
