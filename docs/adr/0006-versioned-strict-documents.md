# ADR 0006: Strict, versioned JSON
Status: accepted

**Context.** Restored files are untrusted.
**Options.** Lenient parsing; strict schema and version.
**Decision.** `schema: brief-to-build/plan`, `version: 1`, unknown fields rejected, size and field limits enforced, readiness recomputed rather than trusted.
**Consequences.** A future format needs an explicit migration. Rejected files leave the open plan unchanged; an unreadable stored draft is copied aside.
**Evidence.** `btb-packet` tests; "hostile and broken input" browser journey.
