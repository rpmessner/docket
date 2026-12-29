# Merge and recapture: Fitted pull request cards

Merged cached `origin/main` at `f8e364126ac4675e58befc9342632ba623d49a88` without conflicts. The clean merge head is `c1c61210135ec5f3186b628a0e32d7b98748e16c`. This round made no feature edits.

## Evidence

Captured: f8e364126ac4675e58befc9342632ba623d49a88 c1c61210135ec5f3186b628a0e32d7b98748e16c

Rebuilt both pins and captured the same native fixture in private headless Sway. The [manifest](evidence/manifest.json) names the refreshed files. The crops exclude tab bars and use the same data, positions, dimensions, and themes as the picks.

Visual change: docket-xg4.35/personal-1198-dark: Waiting and sent-back cards each lose the 29 px band; Copy number sits in the header and the Personal label and chips stay put.

Visual change: docket-xg4.35/personal-658-light: Cards lose the same 29 px band. The review chip still wraps below the gate chip.

Visual change: docket-xg4.35/minimum-pane: The copy icon sits immediately left of Pictures in the minimum-width header, without shifting the Pictures inset.

Visual change: docket-xg4.35/copy-tooltip: Hovering the icon shows Copy number without changing the card height. After only.

### Differences from the picked pictures

None. `magick compare -metric AE` reported **0** differing pixels on each After: `personal-1198-dark`, `personal-658-light`, `minimum-pane`, and `copy-tooltip`. The three Before crops also had **0** differing pixels against their published counterparts.

## Review notes

- **Standards:** `git diff --check f8e36412...HEAD` passed. The fitted header, Copy number component, and Fitted tests are unchanged from `10d59bd5`. No open findings in the ticket diff; unrelated integration changes were not re-reviewed.
- **Spec:** The matched crops and full gate verify the existing picks on the merged head. No new behavior. No live forge action or macOS window check.
- **Risk:** The merge makes no new ticket-side persistence, wire-format, public API, shared-config, or concurrency changes.

## Try it

After the coordinator relaunches the native build, open **Pull requests** and narrow the pane with the split. Hover or tab to the Copy control on a ticket-linked card with Pictures. The icon appears when the text control no longer fits; Enter and Space copy the ticket number. No browser preview, database, seed, walkthrough, or recording applies. Scratch windows exited. Command terminals `t6v0`, `t6vb`, `t6vc`, and `t6vd` exited.

## Final gate

From the main checkout:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.35 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The sole recorded gate command was `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. [gates.json](gates.json) records exit 0 on `c1c61210135ec5f3186b628a0e32d7b98748e16c` against `f8e364126ac4675e58befc9342632ba623d49a88`.

```text
check_gate docket-xg4.35: ok
gates feat/docket-xg4.35-pr-card-fitted: ok
```

`docket check`: valid, zero errors. No push or install by the build. Cached `origin/main` advanced to `789724f3` after this round was pinned; the gate receipt and captures remain at the requested pair. Publication is with the coordinator.
