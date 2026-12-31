# ADR 0008: Patch the DOM in place instead of adopting a framework
Status: accepted

**Context.** Re-rendering on blur must not drop focus or swallow the click that caused the blur.
**Options.** Replace markup on each change; a UI framework; a small keyed patcher.
**Decision.** `web/src/dom.ts` reuses keyed nodes and removes departed ones before moving others.
**Consequences.** No runtime frontend dependency; the patcher is ours to maintain.
**Evidence.** `web/src/dom.test.ts`; "typing then clicking" browser journey.
