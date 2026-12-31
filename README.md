# 📐 Brief to Build

**For product owners, before coding starts:** paste a messy project brief, turn it into scope you can review, close the open questions, and hand a coding agent a packet that says what to build, what to leave alone, in what order, and how each piece is proven.

[Live demo](https://nicholas-ruest.github.io/brief-to-build/) (available once the Pages deployment on `main` has succeeded)

![Intake screen with an example handoff](docs/screenshots/desktop-intake.png)

## What you do with it

1. Paste your own brief, or load the example.
2. Correct the draft: goals, in scope, out of scope, open decisions, deliverables.
3. Give every deliverable a priority, predecessors and measurable acceptance evidence.
4. Clear the blockers: unanswered blocking questions, cycles, missing predecessors, uncovered or excluded scope, weak evidence.
5. Optionally write what the agent may change, must not do, and when it must ask.
6. Download the Markdown handoff, or the versioned JSON to reopen later.

The first draft comes from plain wording rules, not AI. It only sorts your sentences and invents no criteria or dependencies. It is a sorting aid: on unseen briefs it left many work sentences as notes for you to promote ([measured result](benchmarks/RESULT.md)).

## Integrations

| Ruvnet project | License | Pinned release and revision | Role and location | Without it |
| --- | --- | --- | --- | --- |
| [ruvnet/ruvector](https://github.com/ruvnet/ruvector) `ruvector-dag` | MIT | 2.3.0, [`aed07bd`](https://github.com/ruvnet/ruvector/commit/aed07bd6a61feb28353876296e00049cb9d4bf59), crate checksum in `Cargo.lock` | admits dependency edges and rejects cycles at run time, `crates/btb-graph/src/lib.rs` (tested: valid order, cycle, self-link) | no cycle detection or staged order |

There are **no enterprise runtime integrations** in this release. Other gaps are listed in [delivery gates](docs/delivery-gates.md).

## Screens

![Reviewing a drafted plan with its blockers](docs/screenshots/desktop-review.png)

| Deliverable with acceptance evidence | Dependency map |
| --- | --- |
| ![Deliverable card](docs/screenshots/desktop-card.png) | ![Dependency map](docs/screenshots/desktop-map.png) |

On a narrow screen:

<img src="docs/screenshots/mobile-intake.png" alt="Mobile intake" width="200"> <img src="docs/screenshots/mobile-review.png" alt="Mobile plan review" width="200"> <img src="docs/screenshots/mobile-card.png" alt="Mobile deliverable" width="200"> <img src="docs/screenshots/mobile-map.png" alt="Mobile dependency map" width="200">

## How it works

![Brief sentences sorted into sections](docs/diagrams/triage.svg)
![Blockers locking the handoff](docs/diagrams/gates.svg)
![Deliverables lighting up in dependency order](docs/diagrams/order.svg)
![Plan saved to JSON and restored](docs/diagrams/roundtrip.svg)

Rust, compiled to WebAssembly, owns triage, editing, ordering, review, persistence format and export. TypeScript only presents it. See [architecture](docs/ARCHITECTURE.md) and [decisions](docs/adr/).

```mermaid
flowchart LR
  Brief --> Triage --> Review[Editable plan and blockers] --> Handoff[Markdown and JSON]
```

## Run and verify

Needs Rust (pinned in `rust-toolchain.toml`), Node 22, `wasm-pack` 0.15.1 and `cargo-audit`.

```bash
npm ci
npx playwright install chromium
npm run dev      # local app
npm run verify   # the single verification command
```

`verify` runs formatting, warning-denied Clippy, Rust tests, the held-out measurement, release build, docs, RustSec and npm audits, WASM build, typecheck, lint, unit tests and browser journeys on desktop and mobile. It enforces the benchmark's safety rules; the accuracy-gain target was missed and is printed, not enforced. CI runs the same command and deploys `main` to GitHub Pages (repository setting: Pages source **GitHub Actions**).

## Privacy and security

- No server, account, analytics or third-party requests; a same-origin Content Security Policy is set.
- Drafts live in this browser's `localStorage`. Export JSON to keep them; clearing site data deletes them.
- Imported files are size-limited, version-checked and validated. A rejected file leaves the open plan unchanged.
- Your text is shown as text, escaped in the packet, and never executed.

## Limits

- English cues only. Review every line of the draft.
- "Measurable" is a wording heuristic (a number, or a word such as *test*, *log* or *demo*). It cannot tell whether evidence is good.
- Delegation boundaries are instructions, not a sandbox.
- Single user; two open tabs overwrite each other's draft. Undo history is lost on reload.
- Escaping protects the document's structure; it cannot stop persuasive prose from influencing an agent. Read the packet before you hand it over.
- `cargo audit` reports two unmaintained transitive crates (`bincode`, `chrono`) from the dependency tree; no known vulnerabilities at the time of writing.

## Code inventory

Handwritten lines, counted by newline:

| Kind | Lines |
| --- | --- |
| Rust, production | 2012 |
| Rust, tests | 706 |
| TypeScript, presentation | 917 |
| TypeScript, tests | 314 |
| CSS | 151 |
| Generated TypeScript contract | 233 |

There is no handwritten application JavaScript (`eslint.config.js` is tool configuration). No code is vendored.

## License

[MIT](LICENSE). Third-party dependencies keep their own licenses.
