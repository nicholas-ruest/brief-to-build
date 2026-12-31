# ADR 0001: Rust owns every rule; TypeScript only presents
Status: accepted

**Context.** Validation that differs between screen and export would let an unready plan reach an implementer.
**Options.** TypeScript domain with a Rust helper; a server; a Rust/WASM core with a thin browser shell.
**Decision.** Triage, editing, ordering, review, persistence format and export live in Rust. TypeScript sends JSON commands and draws the returned view. There is no TypeScript fallback: if WASM fails to load, the app says so.
**Consequences.** One source of truth and native tests for it; a WASM download of a few hundred kilobytes before first use.
**Evidence.** `crates/btb-workspace/tests/journey.rs`; `web/src/main.ts` holds no readiness rule.
