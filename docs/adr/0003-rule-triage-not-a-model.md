# ADR 0003: Transparent rule triage, not a language model
Status: accepted

**Context.** The first draft must not invent scope or send the brief elsewhere.
**Options.** Hosted LLM; in-browser model; plain wording rules.
**Decision.** Deterministic rules move the owner's sentences into goals, in, out, question or note. Criteria and dependencies are never generated. Unsure lines become notes.
**Consequences.** Private and repeatable, but weak: on held-out text it matched a naive baseline on accuracy (see `benchmarks/RESULT.md`). Its measured benefit is that exclusions were not drafted as work.
**Evidence.** `benchmarks/`, `crates/btb-intake`.
