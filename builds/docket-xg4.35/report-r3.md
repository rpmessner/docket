# Parked: Fitted pull request cards

**Partial — awaiting a new pictured decision.** The owner did not pick the pictures and objected to the two tab bars. That chrome is separate from the card spacing and is tracked in docket-1ph.9. This build did not change the tabs, Review desk, or inline actions.

The clean branch `feat/docket-xg4.35-pr-card-fitted` is committed at `4ad99cb88c3a6f5d48ccb40898a65a681242fd84`, with integration tip `87e8c8a9b6f5daa20a41e661927cf232ca594e51` merged. Both current card layouts fit their content and reveal Copy number in the header on hover or focus. All 38 PR-button tests passed, including the five Fitted regressions. Focused Clippy passed. The narrow light capture measured 42 px below the blocker note before and 13 px after (12 px layout padding plus the gap below the last painted pixel).

Ten native before/proposal pairs are in the worktree at `.pi/design/docket-xg4.35/<change>/{before,fitted-current}.png`, published by the coordinator at pr-assets `a7f43955`. All projects uses full inline-action cards for waiting and sent-back PRs; the compact other-target card remains. This proposal has no final gate or manifest. No build step is running.

## Review notes

- **Standards:** Focused Clippy and the PR-button suite passed. No new lint exemptions or changes to action logic.
- **Spec:** Both card layouts were verified at the two pictured widths; the surrounding tab bars were not accepted. Do not use these images as final approval evidence.
- **Risk:** No persistence, public API, wire-format, shared-config or concurrency changes.

## Try it

No preview unit, URL, walkthrough, seed database, or recording: this was a native proposal captured in private headless Sway. The capture windows and command terminals (`t5dv`, `t5dw`, `t5f0`, `t5f1`, `t5f4`, `t5f6`, `t5f8`) exited; no owner window or live forge actions were used.

**Resume after docket-1ph.9 lands:** reconcile with the new tab layout, refresh the comparisons for a new pictured decision, and only after the owner's pick write the manifest and run the final gate.
