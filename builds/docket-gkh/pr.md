## Summary

Design approval slice 4, docket's side. The skills launcher and close-out now decide whether a design change may start or be published by reading docket. This pins what they read, so a docket change cannot quietly break that gate, and fixes one defect found on the way.

```text
pinned by tests (crates/docket-cli/tests/tests/design/launcher.rs), listed in docs/specs/design-approval.md
  docket question show ID --json   ticket, kind, status, design_approved, proposal, approved_option
  cases: unanswered · Neither · a written "Blue" (not approval) · a pictured pick (approval)
         a question on another ticket · evidence changed after the pick (new fingerprint)
         a superseded pick · a tampered picture (refused, no JSON) · an ordinary choice question (unchanged)

new checker  .agents/skills/verify-launcher/verify-launcher.py <skills dispatch scripts>
  runs the real skills checks against a scratch docket store and prints each decision

fix
- docket hold T --waits-on <design question id>   refused: "expected an open question or step"
+ accepted, and the hold retires when you pick     (the lookup was taking the same lock twice)
```

## Evidence

Nothing to try: no command you use changes, apart from the hold fix, which only coordinators run.

- The checker against today's skills scripts, scratch store only:

```text
launch without pick:      refused: no matching current approval ... the owner must pick a pictured option on the design question
launch allowed:           test-5by test-q-… 636c530c… Blue
launch wrong ticket:      refused: no matching current approval
launch unmarked allowed:  test-50o
publish missing Tickets / Design / Visual change lines: each refused with its own message
```

- **Before:** the hold on a design question failed in a scratch repo with the message above. **After:** the test passes, including the hold retiring after the pick; eight existing hold tests still pass.
- `scripts/gate.sh` exits 0 at this head (on 179).

**Not verified:** a real launch or publish (no terminal was started, nothing pushed); those are exercised by the first real design ticket taken end to end (docket-2jf).

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Tests, a spec section, one checker script, and the hold lookup for design questions.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
