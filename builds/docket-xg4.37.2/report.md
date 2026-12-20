# Build report: docket-xg4.37.2

The Local footer counts Stalled Board tickets in the selected project. In Atlas it now says `1 stalled` with pause bars; Work approvals still has two Stuck entries. The chip is absent at zero or when Herdr build state is unknown. Hovering points to **Tickets → Board → Stalled**.

The Board puts a claimed ticket with an unreadable hold or question in Blocked, so the chip excludes it. The List can still say Stalled for that ticket. Neither view's rules changed. The Machines and far-ticket `stuck` chips are unchanged.

## Evidence

Captured: 40833877aa09603d4933ec455ff2bb578aa23583 10ff5699ff93833904b2e521577d47ee586f14ce

- [Capture manifest](evidence/manifest.json). Native Docket at 1198 × 900 dark and 658 × 900 light, using the same fictional Atlas repo and private headless Sway on both revisions. The combined pictures are [before](evidence/local-footer/before.png) and [after](evidence/local-footer/after.png). The after window reported its embedded HEAD SHA.
- `magick compare -metric AE` found **zero differing pixels** in the 74 × 26 px chip crop against the approved design at both widths, after aligning the chip. The shared pause bars and Stalled color tie the chip to the ticket mark (Law of Similarity). The 4 px gap keeps the mark with its label (Law of Proximity). The chip has no button outline or chevron, and the text carries the meaning without color. The matched chip colors retain the approved contrast: 6.12:1 dark and 4.55:1 light.
- RED: `cargo test -p docket-window --locked local_footer_counts_stalled_tickets_not_the_work_approvals_ledger` failed on `one stalled claim at 1198px`. `cargo test -p docket-window --locked footer_excludes_the_boards_unreadable_claims` failed on `only the readable claim counts`. Both already saw the expected ticket state in the rendered view.
- GREEN: 12 focused rendered tests passed, including zero and unknown counts, the tooltip, both unreadable records, the ledger, and the remote footer. The final full workspace gate passed. `docket check` returned valid with no errors and 15 warnings.

## Differs from the pictures

| BASE, 658 light | HEAD, 658 light |
| --- | --- |
| ![Baseline footer at 658 px](evidence/local-footer/before-footer-658-light.png) | ![New footer at 658 px](evidence/local-footer/after-footer-658-light.png) |

- The live fixture shows **No coordinator** and **Start coordinator** at both revisions. The approved mockup did not show those controls. At 658 px the first label is shortened to `No coordi…`.
- The approved chip is 12 px wider and makes the existing Builds clipping start **12 px sooner as the window narrows**. In the light Atlas sweep, the button's right border is cut below **693 px** at BASE and below **705 px** at HEAD. At 658 px BASE shows `Builds: 1` without the chevron or right border. HEAD shows only `Builds`, with the colon, value, chevron, and right border cut. See the [BASE sweep](evidence/local-footer/before-builds-threshold.png) and [HEAD sweep](evidence/local-footer/after-builds-threshold.png). The coordinator filed docket-xg4.42 for this. No coordinator or Builds layout change is included here.
- The live List retains the already-merged epic progress display. The mockup predates it.

## Review

- **Standards:** The footer uses the existing ticket-state and unreadable-record rules rather than pickup or ledger rules. No lane code changed. The first gate caught one Clippy warning in the fixture; `10ff5699` fixes it. No open Critical or Important standards findings.
- **Spec:** The Local chip, zero and unknown behavior, tooltip, and unreadable-record edge match the approved choice and follow-up decision. Both native chip crops match the picked picture. The existing Board/List disagreement and footer clipping stay separate, as directed.
- **Risk:** No changes to persistence, wire data, public APIs, configuration, or concurrency. The rendered ledger and remote tests pass with the changed Local chip. The width sweep confirms the known clipping described above. Screen readers and forced colors were not checked.

## Final gate

Passing HEAD: `10ff5699ff93833904b2e521577d47ee586f14ce`. Commits: `0ca812ba` and `10ff5699`. The cached integration tip is the capture BASE and an ancestor of HEAD.

The recorded gate command list contains one command. Ran it through closeout from `~/dev/utils/docket` in Herdr terminal `t4y5`:

```sh
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.37.2 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-xg4.37.2: ok
gates feat/docket-xg4.37.2-stalled-chip: ok
```

Exit 0. [Gate receipt](gates.json). [Earlier Clippy failure](gate-fail-1.log). No child agents were started. Finished command terminals: `t4x4`, `t4x6`, `t4x7`, `t4xb`, `t4xh`, `t4xn`, `t4xs`, `t4xw`, `t4y0`, `t4y2`, `t4y5`. All scratch Docket and Sway PIDs exited. The only Docket window in Hyprland belonged to the regular session.

## Try it

Open the [native pair](evidence/local-footer/after.png). In both views, find **Record the Atlas walkthrough** marked Stalled, then read `1 stalled` with pause bars in the footer. Compare the 658 px crops above to see the Builds trade-off before approving.

For a native replay, run `python3 target/stallchip-capture.py target/debug/docket after "$(mktemp -d)"` from the build worktree with its compiled binary. The script seeds a disposable Atlas Git repo, starts private Sway, captures both sizes, and exits. No preview unit, owner, URL, database, browser walkthrough, recording, or video applies to this native app.
