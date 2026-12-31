# Intake triage benchmark: result

80 held-out sentences in 12 briefs, run once against the protocol.

| Measure | Baseline | Candidate | Gate |
| --- | --- | --- | --- |
| Bucket accuracy | 40.0% | 40.0% | +15 points: **failed** (+0.0) |
| Excluded items drafted as work | 12 | 0 | zero: passed |
| Sentences dropped | n/a | 0 | zero: passed |

What it means: the triage is no more accurate than a naive rule overall. It is
cautious instead: it left 19 of 32 work sentences as unplaced notes, which the
owner must promote by hand. Its advantage is that it did not turn an exclusion
into work, where the baseline did so 12 times. Treat the first draft as a sorting
aid, not an answer. The rules were not changed in response to this set.

Reproduce: `cargo test -p btb-intake --test heldout -- --nocapture`
