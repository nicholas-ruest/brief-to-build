# ADR 0004: Use `ruvector-dag` to admit dependency edges
Status: accepted

**Context.** Cycles must be found and named; order must be stable.
**Options.** Hand-written DFS; `petgraph`; `ruvector-dag` 2.3.0.
**Decision.** `QueryDag::add_edge` admits each link; a refused edge is a cycle edge. `topological_sort`, `parents` and `children` drive layering and the cycle path. We add missing-predecessor reporting and our own tie-break (stage, priority, entry order) because the library's order follows hash iteration.
**Consequences.** The library is built for query plans, so deliverables are stored as scan nodes. Its `wasm` feature and transitive crates add weight; `cargo audit` reports unmaintained-crate warnings for `bincode` and `chrono` from that tree.
**Evidence.** Tests in `crates/btb-graph`; checksum pinned in `Cargo.lock`.
