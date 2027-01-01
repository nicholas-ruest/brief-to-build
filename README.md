# Brief to Build

Brief to Build gives a coding agent a repository-local development contract. Before editing, the agent requests its assigned deliverable. Before committing, it checks the actual Git index against the committed plan. Both gates produce JSON and a process exit code for agent runners.

## Run it in an agent workspace

Install the CLI from this checkout with `cargo install --locked --path crates/btb-cli`. In the target Git repository, commit an approved plan at `.btb/plan.json`. A runner can generate a draft with `btb draft "Project name" < brief.txt`, edit the versioned JSON directly, or import and export it in the [browser plan editor](https://nicholas-ruest.github.io/brief-to-build/). A draft needs explicit scope, acceptance criteria and allowed paths before work can start.

The [example plan](examples/plan.json) assigns D3 to validate record IDs. Copy that file into a scratch repository as `.btb/plan.json` and commit it to try the complete loop. Merge the [agent instructions](examples/AGENTS.md) into the target repository’s AGENTS.md. For the example assignment, the loop is:

```sh
btb start D3
btb start D3 src/validator.rs tests/validation/empty_id.rs
# Implement the task, run its tests and stage the intended files.
btb check D3
```

The first call returns the assignment. The second checks proposed repository-relative paths before any write. The last inspects what Git would actually commit. The agent returns the report and observed evidence to the assigning runner.

| Exit | Runner action |
| --- | --- |
| 0 | Continue the selected operation. |
| 1 | Stop and report the policy blockers in the JSON response. |
| 2 | Stop and report an input, repository or invocation error. |

For automatic checks on ordinary commits, the runner can install the [pre-commit hook](examples/hooks/pre-commit) in its agent checkout and launch the agent with `BTB_TASK=D3` in its environment. If the checkout already uses a hook, call the check from that hook. Keep contract maintenance in the assigning runner’s checkout.

## What the gates check

Both gates read the plan from Git HEAD, recompute readiness and require an explicit file policy. For dependent tasks the runner records accepted predecessor IDs in a committed JSON array at `.btb/accepted.json` (for example, `["D3"]`). Stage-only edits to either file cannot grant permission. The assigning runner owns both files and decides when evidence merits acceptance.

In `allowed_changes`, use `path:relative/file` for one file and `path:relative/directory/` for descendants. Rules apply across the plan. Globs and traversal are rejected. Existing prose remains visible as instructions and grants no file access. The staged check includes additions, deletions and both sides of renames. An empty index change blocks submission.

These are cooperative local gates. The runner must invoke them and protect the approved baseline. They do not intercept filesystem writes, execute acceptance commands, inspect the meaning of a diff or enforce prose restrictions on tools or network access.

## Integrations

| Ruvnet project | License | Pinned release and revision | Role and location | Without it |
| --- | --- | --- | --- | --- |
| [ruvnet/ruvector](https://github.com/ruvnet/ruvector) `ruvector-dag` | MIT | 2.3.0, [`aed07bd`](https://github.com/ruvnet/ruvector/commit/aed07bd6a61feb28353876296e00049cb9d4bf59), crate checksum in `Cargo.lock` | admits dependency edges and rejects cycles at run time, `crates/btb-graph/src/lib.rs` (tested: valid order, cycle, self-link) | no cycle detection or staged order |

There are **no enterprise runtime integrations** in this release. Other gaps are listed in [delivery gates](docs/delivery-gates.md).

## Browser plan editor

The optional editor provides brief triage, plan editing, dependency review and Markdown export. [Browser architecture](docs/ARCHITECTURE.md) · [Triage benchmark](benchmarks/RESULT.md).

## Run and verify

Needs Rust (pinned in `rust-toolchain.toml`), Node 22, `wasm-pack` 0.15.1 and `cargo-audit`.

```bash
npm ci
npx playwright install chromium
npm run dev      # local app
npm run verify   # the single verification command
```

`verify` runs formatting, warning-denied Clippy, Rust tests, the held-out measurement, release build, docs, RustSec and npm audits, WASM build, typecheck, lint, unit tests and browser journeys on desktop and mobile. It enforces the benchmark's safety rules; the accuracy-gain target was missed and is printed, not enforced. CI runs the same command and deploys `main` to GitHub Pages (repository setting: Pages source **GitHub Actions**).

## License

[MIT](LICENSE). Third-party dependencies keep their own licenses.
