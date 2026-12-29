# docket-c9s.4 — Open builds from ticket cards

The terminal button opens an existing local build from Board, Work approvals, and readable Graph cards. It checks the painted terminal and its ticket label before calling `agent.focus`. If that build ended, the card shows **This build ended.** instead. The ticket reader is unchanged.

Known remote builds show **Runs on <machine>** and count in the card-facing Building lane. Routing, slot counts, and the capacity footer still count only local builds.

- Product commit: `adc040f86769bb16d2025c3f327f0142ee31a4c1`
- Captured: `789724f366defaddba99ff5bf38ef57c21681bc4` `23427b5cbeeea3547201c61e763c565e621a933b`
- Visual evidence: [manifest.json](evidence/manifest.json), all six approved before/after pairs. Private headless Sway, made-up Atlas data: 1198 px dark and 658 px light. `t6wn` and `t6wr` exited 0. No scratch window remains.

## Evidence

- **Red:** The base Board issued no focus call on the same click. The original core test got `{}` instead of the expected shortcut map, and the first Board test showed no `Building (1)` for the remote build.
- **Green:** The merged native window sent exactly `do agent.focus --terminal t7` from each of the three surfaces without opening the reader. A stale click in each palette showed the notice and made no focus call. Offline Board and compact Graph showed no shortcut. The window tests also cover preview Graph, notice expiry, and unchanged footer counts. `docket check` reported no errors, with existing repository warnings.

## Try it

In the reviewed Docket build, open Board on a ticket with a live local build. Click its trailing terminal icon: Herdr should focus that session and Docket should not open the reader. Try the same icon in Work approvals and on the Graph card at 100% zoom. A known remote build shows the machine name instead of a button. No browser preview, unit, URL, database, walkthrough, or video: these checks used a native window with a disposable fixture.

## Review notes

- **Standards:** The press uses the declared idle/focusing/focused/ended machine. Shared command construction stays in `docket-platform`; no protected files or lint exceptions changed. No open findings in the retained diff.
- **Spec:** Pointer behavior and the approved card placements were verified. **Keyboard reach is not done.** The scoped tab-group attempt failed the Graph Shift+Tab/Tab return check (focused handle 28, expected 20); earlier native probes did not reach the shortcut through the normal Tab cycle. All follow-up keyboard changes were reverted. The coordinator filed `docket-c9s.9`.
- **Risk:** The remote projection does not feed local build authority. The core fixture excludes the remote label from its authoritative snapshot, and the live-window regression verifies that the Building lane changes while running, granted, and waiting totals do not. The press path reads and focuses only; it cannot launch a build. Focus was recorded with a fake Herdr, not driven against the owner's desktop.

## Final gate

From `~/dev/utils/docket`:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-c9s.4 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The recorded command list is one entry: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. Herdr terminal `t6wq` exited 0: `check_gate docket-c9s.4: ok` and `gates feat/docket-c9s.4-open-build: ok`. [gates.json](gates.json) pins passing HEAD `23427b5cbeeea3547201c61e763c565e621a933b`. The earlier gate (`t6v6`) was canceled before the now-reverted keyboard attempt. No test agents were started; nothing was pushed or published.
