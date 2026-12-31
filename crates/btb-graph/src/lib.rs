//! Dependency ordering.
//!
//! Edge admission and cycle rejection are delegated to `ruvector-dag`'s
//! [`QueryDag`]: an edge it refuses is exactly an edge that closes a loop.
//! This crate adds missing-predecessor reporting, the offending path, and a
//! deterministic order (the library's own order follows hash iteration).

use btb_model::{Deliverable, Plan};
use ruvector_dag::{DagError, OperatorNode, QueryDag};
use serde::Serialize;
use std::collections::HashMap;
use ts_rs::TS;

/// One placed deliverable.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
pub struct Placed {
    /// Deliverable identifier.
    pub id: String,
    /// Dependency depth: 0 can start immediately.
    pub layer: u32,
    /// Row within the layer.
    pub row: u32,
}

/// A predecessor link.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
pub struct Edge {
    /// Predecessor identifier.
    pub from: String,
    /// Dependent identifier.
    pub to: String,
    /// True when this link closes a cycle.
    pub cyclic: bool,
}

/// Result of analysing the dependency links.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
pub struct Graph {
    /// Deliverables in build order (acyclic links only when cycles exist).
    pub order: Vec<Placed>,
    /// All resolvable links.
    pub edges: Vec<Edge>,
    /// Each cycle as a closed path, e.g. `[D1, D2, D1]`.
    pub cycles: Vec<Vec<String>>,
    /// `(dependent, missing predecessor)` pairs.
    pub missing: Vec<(String, String)>,
}

fn path(dag: &QueryDag, from: usize, to: usize) -> Vec<usize> {
    let mut previous = HashMap::new();
    let mut queue = std::collections::VecDeque::from([from]);
    while let Some(node) = queue.pop_front() {
        if node == to {
            break;
        }
        for &child in dag.children(node) {
            if child != from && !previous.contains_key(&child) {
                previous.insert(child, node);
                queue.push_back(child);
            }
        }
    }
    let mut out = vec![to];
    while let Some(&p) = out.last().and_then(|n| previous.get(n)) {
        out.push(p);
    }
    out.reverse();
    out
}

/// Analyse the plan's dependency links.
#[must_use]
pub fn analyse(plan: &Plan) -> Graph {
    let tasks: &[Deliverable] = &plan.deliverables;
    let mut dag = QueryDag::new();
    let mut index = HashMap::new();
    for (i, task) in tasks.iter().enumerate() {
        // QueryDag assigns ids 0.. in insertion order, matching `i`.
        dag.add_node(OperatorNode::seq_scan(i, &task.id));
        index.insert(task.id.as_str(), i);
    }
    let mut graph = Graph::default();
    for (to, task) in tasks.iter().enumerate() {
        for dependency in &task.depends_on {
            let Some(&from) = index.get(dependency.as_str()) else {
                graph.missing.push((task.id.clone(), dependency.clone()));
                continue;
            };
            let cyclic = matches!(dag.add_edge(from, to), Err(DagError::CycleDetected));
            if cyclic {
                let mut cycle: Vec<String> = path(&dag, to, from)
                    .iter()
                    .map(|&n| tasks[n].id.clone())
                    .collect();
                cycle.push(task.id.clone());
                graph.cycles.push(cycle);
            }
            graph.edges.push(Edge {
                from: dependency.clone(),
                to: task.id.clone(),
                cyclic,
            });
        }
    }
    // Every admitted edge kept the graph acyclic, so this cannot fail.
    let topological = dag.topological_sort().unwrap_or_default();
    let mut layer = vec![0_u32; tasks.len()];
    for &node in &topological {
        layer[node] = dag
            .parents(node)
            .iter()
            .map(|&p| layer[p] + 1)
            .max()
            .unwrap_or(0);
    }
    let mut sorted: Vec<usize> = (0..tasks.len()).collect();
    sorted.sort_by_key(|&i| (layer[i], tasks[i].priority, i));
    let mut rows = HashMap::new();
    graph.order = sorted
        .into_iter()
        .map(|i| {
            let row = rows.entry(layer[i]).or_insert(0_u32);
            let placed = Placed {
                id: tasks[i].id.clone(),
                layer: layer[i],
                row: *row,
            };
            *row += 1;
            placed
        })
        .collect();
    graph
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(links: &[(&str, &[&str])]) -> Plan {
        Plan {
            deliverables: links
                .iter()
                .map(|(id, deps)| Deliverable {
                    id: (*id).into(),
                    depends_on: deps.iter().map(|d| (*d).into()).collect(),
                    ..Deliverable::default()
                })
                .collect(),
            ..Plan::default()
        }
    }

    #[test]
    fn orders_predecessors_first_and_deterministically() {
        let p = plan(&[("D1", &["D3"]), ("D2", &[]), ("D3", &["D2"])]);
        for _ in 0..20 {
            let g = analyse(&p);
            let ids: Vec<&str> = g.order.iter().map(|o| o.id.as_str()).collect();
            assert_eq!(ids, ["D2", "D3", "D1"]);
            assert!(g.cycles.is_empty());
        }
    }

    #[test]
    fn reports_cycles_self_links_and_missing() {
        let g = analyse(&plan(&[
            ("D1", &["D3"]),
            ("D2", &["D1", "D9"]),
            ("D3", &["D2"]),
            ("D4", &["D4"]),
        ]));
        assert_eq!(g.cycles.len(), 2);
        assert_eq!(g.cycles[0].first(), g.cycles[0].last());
        assert_eq!(g.cycles[0].len(), 4);
        assert_eq!(g.cycles[1], ["D4", "D4"]);
        assert_eq!(g.missing, [("D2".to_string(), "D9".to_string())]);
        assert_eq!(g.order.len(), 4);
    }
}
