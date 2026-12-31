// Generated from Rust by ts-rs. Do not edit: run `npm run contract`.
export type Item = { 
/**
 * Stable identifier such as `G1` or `S3`.
 */
id: string, 
/**
 * Product-owner text.
 */
text: string, };
export type Decision = { 
/**
 * Stable identifier such as `Q1`.
 */
id: string, 
/**
 * The question that needs an owner's call.
 */
question: string, 
/**
 * Whether work cannot start until it is answered.
 */
blocking: boolean, 
/**
 * The recorded answer; empty while open.
 */
answer: string, };
export type Priority = "must" | "should" | "could";
export type Criterion = { 
/**
 * Observable condition that must be true.
 */
statement: string, 
/**
 * Measurable evidence: what is checked, and the pass threshold.
 */
evidence: string, };
export type Deliverable = { 
/**
 * Stable identifier such as `D2`.
 */
id: string, 
/**
 * Short name.
 */
title: string, 
/**
 * Delivery priority.
 */
priority: Priority, 
/**
 * Identifiers of deliverables that must finish first.
 */
depends_on: Array<string>, 
/**
 * Identifiers of in-scope items this delivers.
 */
covers: Array<string>, 
/**
 * Acceptance criteria.
 */
criteria: Array<Criterion>, 
/**
 * Optional agent role or owner; empty when unassigned.
 */
agent_role: string, };
export type AgentBoundaries = { 
/**
 * Paths or resources the agent may change.
 */
allowed_changes: Array<string>, 
/**
 * Actions the agent must not take.
 */
forbidden_actions: Array<string>, 
/**
 * Conditions under which the agent must stop and ask.
 */
stop_and_ask: Array<string>, };
export type ScopeChange = { 
/**
 * Scope item identifier.
 */
item: string, 
/**
 * Item text at the time of the change.
 */
text: string, 
/**
 * `added`, `removed`, `moved in` or `moved out`.
 */
action: string, 
/**
 * The owner's reason, possibly empty.
 */
reason: string, };
export type Plan = { 
/**
 * Project name.
 */
title: string, 
/**
 * The original brief, kept verbatim.
 */
brief: string, 
/**
 * Outcomes the project exists to achieve.
 */
goals: Array<Item>, 
/**
 * Work explicitly included.
 */
scope_in: Array<Item>, 
/**
 * Work explicitly excluded.
 */
scope_out: Array<Item>, 
/**
 * Brief lines that were not confidently placed.
 */
notes: Array<Item>, 
/**
 * Open and answered decisions.
 */
decisions: Array<Decision>, 
/**
 * Deliverables.
 */
deliverables: Array<Deliverable>, 
/**
 * Scope history, oldest first.
 */
changes: Array<ScopeChange>, 
/**
 * Counter that keeps identifiers from being reused.
 */
next_id: number, 
/**
 * Optional delegation boundaries for a coding agent.
 */
agent_boundaries: AgentBoundaries, };
export type Placed = { 
/**
 * Deliverable identifier.
 */
id: string, 
/**
 * Dependency depth: 0 can start immediately.
 */
layer: number, 
/**
 * Row within the layer.
 */
row: number, };
export type Edge = { 
/**
 * Predecessor identifier.
 */
from: string, 
/**
 * Dependent identifier.
 */
to: string, 
/**
 * True when this link closes a cycle.
 */
cyclic: boolean, };
export type Graph = { 
/**
 * Deliverables in build order (acyclic links only when cycles exist).
 */
order: Array<Placed>, 
/**
 * All resolvable links.
 */
edges: Array<Edge>, 
/**
 * Each cycle as a closed path, e.g. `[D1, D2, D1]`.
 */
cycles: Array<Array<string>>, 
/**
 * `(dependent, missing predecessor)` pairs.
 */
missing: Array<[string, string]>, };
export type Area = "goals" | "scope" | "decisions" | "deliverables";
export type Issue = { 
/**
 * Blocking issues prevent the handoff packet.
 */
blocking: boolean, 
/**
 * Editor section.
 */
area: Area, 
/**
 * Entry to focus, or empty.
 */
target: string, 
/**
 * What is wrong and what to do.
 */
message: string, };
export type List = "goals" | "scope_in" | "scope_out" | "notes";
export type Command = { "type": "from_brief", title: string, brief: string, } | { "type": "blank" } | { "type": "import", json: string, } | { "type": "set_title", title: string, } | { "type": "add_item", list: List, text: string, } | { "type": "edit_item", id: string, text: string, } | { "type": "remove_item", id: string, reason: string, } | { "type": "move_item", id: string, to: List, reason: string, } | { "type": "add_decision", question: string, } | { "type": "edit_decision", id: string, question: string, blocking: boolean, answer: string, } | { "type": "remove_decision", id: string, } | { "type": "add_deliverable", title: string, covers: Array<string>, } | { "type": "edit_deliverable", id: string, title: string, priority: Priority, depends_on: Array<string>, covers: Array<string>, } | { "type": "remove_deliverable", id: string, } | { "type": "set_agent_role", id: string, role: string, } | { "type": "set_boundaries", boundaries: AgentBoundaries, } | { "type": "add_criterion", id: string, } | { "type": "edit_criterion", id: string, index: number, statement: string, evidence: string, } | { "type": "remove_criterion", id: string, index: number, } | { "type": "undo" };
export type View = { 
/**
 * The plan, if one is open.
 */
plan: Plan | null, 
/**
 * Dependency analysis.
 */
graph: Graph, 
/**
 * Review findings, blocking first.
 */
issues: Array<Issue>, 
/**
 * True when the handoff packet can be exported.
 */
ready: boolean, 
/**
 * Whether undo is available.
 */
can_undo: boolean, 
/**
 * A realistic optional example.
 */
example_title: string, 
/**
 * The example brief text.
 */
example_brief: string, };
