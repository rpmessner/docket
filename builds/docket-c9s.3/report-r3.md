# Work approvals: Origin wording

Origin now reads **From `relay-1.2` · Review the webhook incident · Filed Dec 18** in the fixture. Only the source ID uses the same mono font and muted color as the row ID. The value remains one selectable, wrapping line of text. Tickets without a recorded source still show the filing date without an empty source field.

Wording commit: `7ebe351e26ca6dc2c4faa09232f5ab873053bc69`, on top of `dbf044311dfa0cf7b4eea04e3de6a020ca0a66c1`. The worktree is clean. Nothing was pushed.

## Evidence

Captured: f8e364126ac4675e58befc9342632ba623d49a88 7ebe351e26ca6dc2c4faa09232f5ab873053bc69

Refreshed the four After crops and both long-value extras in `builds/docket-c9s.3/evidence/manifest.json` from the committed binary in private headless Sway. The fixture, Before images, and capture widths and themes are unchanged. The new ID leads the title in all four crops. Long Origin values wrap below their label without clipping at both widths. No scratch window remains.

- RED: the updated origin test failed because the rendered text lacked `relay-3` before the source title.
- GREEN: all five context tests passed, including both-width bounds checks for long Origin text. Strict window Clippy and formatting passed. `docket check` was valid with no errors.

## Review notes

- **Standards:** Uses the existing selectable-text runs and row-ID font. The Origin row shares the same layout as the plain facts. No new lint exceptions.
- **Spec:** Source ID, title, and filing date appear in that order. The ID alone is monospace; layout and actions are unchanged. The native crops verify the style, and the input test pins the wording. No open findings.
- **Risk:** No persistence, wire format, public API, shared config, or concurrency changes. No live paired-machine check; this round uses the existing read-only rendering path.

The earlier follow-ups are unchanged: a read-only queue forecast and an explicit record of who raised work, when, and from what source.

## Try it

From the build worktree, run the native fixture to open the narrow proposal, capture it, and close the scratch window:

```sh
python3 .pi/capture-context.py target/debug/docket after 658 .pi/click --tab 510 136 --tab 440 337 --tab 575 185 --proposal 39 428
```

Open `.pi/capture/proposal-658-light-after.png` and look for the mono source ID between **From** and the first separator. The script seeds a temporary ticket repo; there is no preview service, URL, database, browser walkthrough, or video.

## Final gate

Ran from the main checkout in Herdr `t6tb`:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-c9s.3 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-c9s.3: ok
gates feat/docket-c9s.3-work-context: ok
```

Exit 0. `builds/docket-c9s.3/gates.json` records `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` passing at HEAD `7ebe351e26ca6dc2c4faa09232f5ab873053bc69` against the brief base. Cached `origin/main` was current at the pre-gate local merge and read `789724f366defaddba99ff5bf38ef57c21681bc4` at close-out. The captures and gate are pinned to the brief base, not that later tip. No test-agent sessions were launched.
