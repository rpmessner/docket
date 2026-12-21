# docket-xg4.26: Recapture on #460

Merged `88e64ddc9a5a57ef6fc61a961a9bbc6fe5f72c7d` into the feature branch without conflicts. Merge HEAD is `3550ca9a1f56431559986acbbafeef7fbf5c6d43`. The worktree is clean; nothing was pushed.

## Evidence

Captured: 88e64ddc9a5a57ef6fc61a961a9bbc6fe5f72c7d 3550ca9a1f56431559986acbbafeef7fbf5c6d43

Built both revisions and recaptured `open-658`, `open-1198`, `fit-658`, `fit-1198`, `small-658`, and `small-1198` in the private headless Sway fixture. All 12 new PNGs matched their round 3 counterpart byte for byte (`cmp`, terminal `t4hw`, exit 0). The new captures are in `builds/docket-xg4.26/evidence/compare/<change>/{before,after}.png`. Opening reads 65% at both widths, Fit reads 39% and 47%, and the small epic opens at 100%. The visual comparison and caveats in `report-r3.md` still apply.

## Review

- **Standards:** No conflicts or new Graph changes. The `crates/docket-window` tree is unchanged from round 3. `git diff --check 88e64ddc...HEAD` passed.
- **Spec:** The 12 byte-identical captures and passing rendered tests confirm the approved Graph behavior is unchanged. No open Critical or Important findings.
- **Risk:** #460 came in unchanged from integration; this merge adds no custom resolution to its gate-carry code. The workspace gate covers both its receipt tests and the Graph input and wire tests. No open Critical or Important findings.

## Gate

From `~/dev/utils/docket`:

```sh
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.26 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-xg4.26: ok
gates feat/docket-xg4.26-graph-large-epics: ok
```

Exit 0 in `t4hx`. `gates.json` records base `88e64ddc9a5a57ef6fc61a961a9bbc6fe5f72c7d` and passing HEAD `3550ca9a1f56431559986acbbafeef7fbf5c6d43`. Offline `docket check` returned `valid: true`, zero errors. Capture and gate terminals exited. No scratch windows or child agents remain.

## Try it

From a Wayland terminal, run `python3 ~/dev/utils/graphbig/.pi/try-graph-fit.py`. It seeds the fictional Harbor repo in an isolated native window. Check the full title and the two Building/Blocked pairs at 65%, click **Fit** for the 40 IDs and lighter edges, then click **Next epic** for the single card at 100%. Close the window to clean up. Browser preview, database, walkthrough, and recording are not applicable.
