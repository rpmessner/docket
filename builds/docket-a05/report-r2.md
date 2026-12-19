# docket-a05 report (round 2): partial

Status: **partial**. Code, unit tests and the final gate pass. Visual evidence (Shot captures, manifest, ux-critique) and a live relaunch check are not done.

## Summary
- Local-tab revision mark (option C, "Marker"): amber dot only when the installed CLI is newer; muted grey for window-newer and unknown; a new copy state for "different revisions" with a muted dot (per coordinator).
- Card: both revisions (short SHAs), the sentence for the case, and "Relaunch to update" where the case allows it. Outside press and Escape close it. A relaunch that succeeds quits this window and runs `docket ui` once it exits; a failed launch keeps the dot and shows the error in the card.
- CLI: one `warning:` line on stderr only when the running window is older than the command. Exit codes and stdout unchanged.
- Shared pure logic in `docket-wire`: `relation()`, `read_install_receipt()`, `short_sha()`, and `WindowState.generation` (additive, serde default).

## Evidence
- Commits on feat/docket-a05-revision-marker:
  - 6e2dd37c feat: wire relation, receipt reader, generation
  - 1514f7f2 feat: Local-tab mark and card
  - 3c1c9bf8 feat: CLI stderr warning
  - (refactor commits) run() helper; relaunch spawn moved to docket-platform (772d36e9)
  - merges of origin/feat/docket-dnc.37.3-split-desk (d0e72d6d, then 1486605f)
- Tests: wire relation and receipt (2); CLI warning line (2); window mark rules (2), press bounds (1), card open/close and clear (2). `docket-cli` full suite passes.
- Final gate: `closeout.py gate docket-a05 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` at HEAD **1486605f**: `check_gate ok`, `gates ... ok`, exit 0. Earlier failures (gate-fail-2, gate-fail-3) were clippy too_many_lines in docket-cli main.rs and the platform boundary test; both fixed.

## Not done
- **Shot captures / manifest / ux-critique**: no whole-window captures with made-up data; `evidence/manifest.json` not written. No pictures for the new "different revisions" state.
- **Live relaunch**: `relaunch_installed_window` is unverified in a running window. It assumes `docket` is on PATH and that `docket ui` starts the installed build.
- **Unknown state**: only the rule (window SHA absent) is unit-tested; no build without `DOCKET_SOURCE_SHA` was tried.
- **Card placement**: the card is absolutely positioned under the Local tab group; not checked against the top bar's clipping.
- **Walkthrough / devserve**: not applicable (desktop window; brief says no browser checks).
- **code-review pass**: applied the standards and boundary checks through clippy and the boundary test, not a written three-axis review. Risk note: the CLI now probes the window before most repo commands (skipped for ui, check, pull show, and needs_window commands). That is an extra local socket request per command.

## Risks
- Wire: `WindowState.generation` is a new optional field; older windows omit it and read as unknown.
- Generation for the window is captured once at startup from the install receipt; a receipt that matched at start is what orders it.

## Try it
- Not run. Needs a built window and an install receipt; the preview is not started.

## Review notes
- Standards: clippy clean (`-D warnings`) on wire, cli, window, platform; the state rules are a plain bool/option, not an FSM (small; noted as a possible follow-up).
- Spec: follows the approved pictures for dot colour and copy; the "different revisions" copy is the coordinator's, unpictured.
- Risk: see Risks above.
