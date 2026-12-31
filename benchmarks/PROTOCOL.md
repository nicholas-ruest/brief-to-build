# Intake triage benchmark: protocol (written before the held-out set existed)

- Question: does section- and cue-aware triage place brief sentences in the right
  bucket more often than a three-rule baseline?
- Baseline: ends with `?` → question; starts with `No ` or contains
  `out of scope` → out; everything else → work.
- Held-out set: `heldout.json`, authored by a separate writer who was told not to
  read the classifier. It is not used to change the rules.
- Selection data: the unit tests and the in-app example. Disjoint from held-out.
- Thresholds: (1) candidate accuracy at least 15 points above baseline;
  (2) zero sentences labelled `out` placed as work.
- A miss is reported as a miss. If rules are changed after seeing held-out
  results, the set is no longer held-out and must be relabelled as regression data.
