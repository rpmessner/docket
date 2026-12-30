# docket-boo.9 — verification blocked

**Not ready to land.** The owner accepted the check 9 gap in `docket-q-78b3cef9e7cf256d`. That gap is not the current blocker: the window suite still fails, including seven cases that pass on current main with the same Rust toolchain. I left the work uncommitted on `feat/docket-boo.9-home-replaces-board`, based on `0ddc08a461cb2481cebf904759532d6debf44149`. Timeline stays removed; the Home notice layout is unchanged for `docket-boo.16`.

## What ran

- `scripts/gate.sh` passed format, clippy and the no-desktop build on Rust 1.100.1. It stopped in the workspace test step: the window suite had **1,159 passed, 79 failed**. Checks after the test step did not run. The raw gate is `gate-r4.log` in the private scratch directory below. Many failures still reference deleted Board setup or assertions. The count is from that gate run, before the later focused fixes.
- On Rust **1.101.0**, current main passed all 18 selected Pull-card, machine revision and rail-close tests. On the candidate, the same seven failures reproduced: three Pull-card keyboard focus tests, three narrow remote revision tests, and `kit::rail_close`. They are not baseline failures on 1.101.0. The candidate’s combined focused run was **31 passed, 7 failed**; the new Home, footer, Graph keyboard/focus and saved Board history tests in that run passed. I did not roll back Rust or edit main.
- On the frozen eight-project copy, the read-only CLI returned **103 rows**, including **10 Backlog**, with no project read errors. `home::tests::open_ticket_projection_matches_the_passive_report` compared those IDs, states and reasons with Home and the shared window decision using the CLI’s observation timestamp; there were no differences. This exercises the input shared by List, Graph and the ticket reader, but does **not** verify each rendered view for each ticket. Check 1 is not closed.
- In private Sway on the round 2 release binary, a saved remote Board restored as Home. A peer advertising Home data rendered it read-only; omitting `home_version` showed the keep-using-the-other-tabs notice. `board` opened Home from another finder and kept the selected scope. All five Graph filter values worked in project and All projects scope. I did not complete the native local saved-state and footer keyboard cases.

## Check 9 — accepted result

Round 2 paired release medians, in ms. Each build/case had 3 cold starts and 6 warm switches; control and first populated frame were sampled separately. See [the round 2 method](report.md#round-2-shared-window-snapshot) for the fixed project copy, service stubs and limitations.

| Case | Build | Cold control | Warm control | Cold first populated frame | Warm first populated frame |
| --- | --- | ---: | ---: | ---: | ---: |
| Normal | Board | 1,806.26 | 39.06 | 1,777.13 | 91.31 |
| Normal | Home | 1,809.76 | 36.70 | 1,856.59 | 97.74 |
| Outage | Board | 1,548.60 | 28.24 | 1,683.57 | 86.22 |
| Outage | Home | 1,589.27 | 34.30 | 1,603.27 in 1/3; no median | Not detected in 6/6 |

[Warm All projects outage frame, fictional projects](evidence/r2-warm-outage-preview.png). The unchanged notices occupy the ticket pane. This picture illustrates the accepted gap; it is not from the measured project set.

## Pictures and handoff

[Five release preview pairs](evidence/preview-r2/) cover the local tabs, remote tabs, stuck count, open Graph filter and applied filter at 1600 × 1000 in the same fictional Harbor fixture. The before binary was `0ddc08a4`; the after binary was the uncommitted round 2 candidate. These are **previews**, not final captures tied to a committed head. No final manifest was written. No scratch window remains.

Logs and probes: `/var/tmp/docket-boo9-build-private/` (`gate-r4.log`, `main-1101-tests.log`, `candidate-1101-tests.log`, `parity-cli.json`, `parity-window.log`, `benchmark-paired.py`). The next verification work is to fix the reproduced Pull focus and narrow remote regressions, finish migrating the surviving-view test fixtures, then rerun the full gate and the rendered part of check 1 before committing and recapturing at the fresh base.
