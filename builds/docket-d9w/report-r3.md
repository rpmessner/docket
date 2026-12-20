# docket-d9w: Needs you integration

HEAD is `55ff48c85722127360fe872e76dc3f933a1811fd` on `feat/docket-d9w-needs-you`. The worktree is clean. Nothing was pushed.

## Merge and conflict resolution

- `9c5858add9ba2a972a1eba1ff798d071eae88f20` merged integration tip `3abd2c9bd2920d79f2aa452cbf8727119356c74b`. The only Git conflict was in `crates/docket-window/src/list/view.rs`: kept the integration branch's compact List filter padding and the branch's dedicated List hit target, using the integration branch's `State::label()`.
- The first merged window run found four failures. Moved the withdrawn-question assertions to the visible Open and Done routes, scoped the List vocabulary test to List's own controls, and moved the pointer off the PR queue before checking resting order. The PR queue still defers reordering under the pointer. Scoped the Needs you control IDs so its Done button and the List Done filter can coexist.
- `55ff48c85722127360fe872e76dc3f933a1811fd` merged the announced tip `88e64ddc9a5a57ef6fc61a961a9bbc6fe5f72c7d` without conflicts. That merge brought in `docket-p9m.16` and did not change window or platform files.

## Review notes

**Standards.** No critical or important findings remain in the docket-d9w diff. The resolution keeps both sides' List behavior, adds no lint exemptions, and shares the named-map lookup between the overview and the detailed Go ledger.

**Spec.** `docket-xg4.27` is reachable through **Done → Questions → Browse question history**, with Withdrawn searchable and filterable there. Withdrawn records do not count as answered or waiting. `docket-3gh` is reachable through **Done → Go approvals → Review work approvals**. The overview marks named Map work as **Map**, and its reader shows the map name. The rendered regression also checks Remove Go. The updated PR queue remains reachable through **Open → Pull requests → Review pull requests**. Results stays separate. `docket-2tn` was not on either integration tip.

**Risk.** The diff against the merged integration tip changes no core, CLI, or wire code. The rendered checkout-isolation tests confirm Go and step writes affect only the selected repo when two projects are open. The PR reader test checks the receipt for the displayed head. These tests use scratch stores and a stub forge, not a live GitHub or remote session.

## Pictures

Captured: 88e64ddc9a5a57ef6fc61a961a9bbc6fe5f72c7d 55ff48c85722127360fe872e76dc3f933a1811fd

[evidence/manifest.json](evidence/manifest.json) points to six new captures: [compact light](evidence/compare/compact-light/after.png), [Done dark](evidence/compare/done-dark/after.png), and [wide dark](evidence/compare/wide-dark/after.png), each paired with `before.png`. Before uses the pinned integration tip and the same fixture, with Inbox for Open and Answered for Done. After uses the pinned merge head. The After PNGs match the first merge's After PNGs byte for byte.

The live split and real Shell chrome differ from the mockup stand-ins. All seven waiting decisions and the separate unread dot are visible at both widths. The compact toolbar wraps to four rows, and the last read mail row sits below the fold with a scroll cue. Wide rows wrap titles rather than clipping them. If the wide pane needs more title room, narrow the project column before changing row height. Sampled title and metadata text against the ledger background range from 6.45:1 to 11.34:1. Forced colors and the macOS Dock badge were not checked.

## Verification

I ran `timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-d9w` from `~/dev/utils/docket`, with one `--gate` per command below. All three exited 0 at `55ff48c85722127360fe872e76dc3f933a1811fd`. The first merge passed the same sequence against `3abd2c9b`.

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
git diff --check 88e64ddc9a5a57ef6fc61a961a9bbc6fe5f72c7d...HEAD
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 DOCKET_NEEDS_YOU_SHOTS=~/dev/utils/docket/builds/docket-d9w/evidence/compare /usr/sbin/mise exec -- cargo test --locked -p docket-window input_tests::needs_you
```

```text
check_gate docket-d9w: ok
gates feat/docket-d9w-needs-you: ok
```

The standalone Before capture test passed at both integration tips. The old-base `git diff --check` found Markdown hard breaks in the incoming `docket-xg4.34` and `docket-xsb` reports. Its output matched the integration tip alone, so the recorded diff check uses the new base. `docket check` returned valid with zero errors and four existing warnings.

## Try it

Once the coordinator launches this branch, open **Local → Needs you**. In **Open**, switch from **By kind** to **By age**, open an item, and return with **Back to list**. In **Done**, use **Questions → Browse question history → Withdrawn** or **Go approvals → Review work approvals**. The Done outcomes do not raise the waiting badge. The old Work approvals wording outside the tab remains as noted in [report-r2.md](report-r2.md).

This is a native window. There is no preview unit, URL, database, browser walkthrough, or recording. No scratch window or test agent was started. Exited command terminals for the coordinator to retire: `t4f2`, `t4f7`, `t4g3`, `t4g5`, `t4g7`, `t4g8`, `t4g9`, `t4gc`, `t4gd`, `t4h4`, and `t4h5`.
