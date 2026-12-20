# docket-ynu — phone inbox spec, round 2

## Ready for owner spec approval

- Spec: `~/dev/utils/phoneinbox/docs/specs/phone-inbox.md`
- Design pack: `~/dev/utils/phoneinbox/docs/specs/phone-inbox.design.md`

Both drafts record the owner's two answers. Phone writes stay off on today's shared setup until the account and Herdr environment are proved owner-only. Pictured design questions still count as needs-you and say “Review in Docket on desktop”, with no phone pick. Other supported questions and step outcomes remain actionable in the verified owner setup. Pull requests still pass the window's checks, with the phone's confirmation and live recheck pinned to the exact displayed head. The phone notification check gave no usable result: neither foreground nor background notices are assumed; open Herdr's Inbox to see the queue.

No product code, receipt format, desktop window, or Herdr changes. Owner spec approval is next; the text captures are not approval of the terminal design. No preview or walkthrough applies to this round.

## Evidence and review

- **Standards:** The two docs are the only changes against integration tip `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc`. Both reciprocal links resolve, fences are balanced, and four Mermaid blocks are present and syntax-reviewed by inspection (`mmdc` is not installed). `git diff --check 9d4c274f...HEAD` passed. The raw diff against the brief's older base `c314d2df61865feccc134c2da6867d15e3f8397c` includes two inherited blank-lines-at-EOF warnings in `builds/docket-6wr/brief-r3.md` and `builds/docket-nwi.14/brief-r3.md`; the scoped doc diff against that base passes. Main-checkout `docket check --json` returned `valid: true`, no errors, with unrelated warnings.
- **Spec:** Both decisions are marked `(user)` in the spec and pack, with no pending-decision language. The flow and acceptance checks distinguish safe read-only display from write eligibility, list pictured designs without an action, and do not wait for a phone notice. No Critical or Important findings remain in the docs.
- **Risk:** Docs only; `git diff --name-status 9d4c274f...HEAD` listed only the two Markdown files. Reviewed existing question and step snapshot writes, the window's approval checks and locked publication, and the exact-head verdict policy. The spec's statechart rerun passed all six rules at 212 distinct states / 1,378 steps. Ran `nice -n 19 timeout 600 ~/.claude/skills/statechart/scripts/statechart Inbox.tla --config Inbox.cfg --view view.ts --out rerun-r2` from `/tmp/docket-ynu-statechart.eUHHfM/`. The model does not prove real account isolation, forge-to-disk races, or phone behavior. Verify isolation, exact-head writes, Inbox placement, and compose behavior before rollout. Phone notices remain unverified and are not a rollout criterion.

## Commits and final gate

- `4ef9805fe0c37fdb7f23fde26907f99d3c7702ca`: merged the requested integration tip.
- `ff3c2f21eb0198d5f30bc576804f0954c4b0a864`: recorded the owner's decisions. Clean worktree; no push.

From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-ynu --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Recorded gate command list, in order: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. Exit 0. Output: `check_gate docket-ynu: ok`; `gates feat/docket-ynu-phone-inbox-spec: ok`. `builds/docket-ynu/gates.json` records passing HEAD `ff3c2f21eb0198d5f30bc576804f0954c4b0a864` at base `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc`.

Scratch terminal for coordinator removal: `t46k` (gate, exited 0). No scratch windows or agent sessions started in this round.
