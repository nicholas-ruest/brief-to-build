# ADR 0002: Static site, data stays in the browser
Status: accepted

**Context.** Briefs are often confidential.
**Options.** Hosted service with accounts; static site with local storage.
**Decision.** Static files on GitHub Pages under `/brief-to-build/`, a same-origin CSP, drafts in `localStorage`, portability through JSON files.
**Consequences.** No secrets or running costs. No sync or collaboration; clearing browser data loses the draft; two tabs overwrite each other (last write wins).
**Evidence.** CSP in `web/index.html`; reload and restore steps in `e2e/journey.spec.ts`.
