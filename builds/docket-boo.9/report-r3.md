# docket-boo.9 round 3

Home replaces local and remote Board. Remote Home is read-only. Saved Board sessions and `docket ui send board` open Home. The local stuck count opens Home at the top and keeps the project scope. Graph keeps the five Epic status choices in the approved menu. Timeline stays removed, as on main. Home uses the installed window snapshot and reads supplemental Landed data in the background. The outage notices are unchanged.

Head: `4e0266708b3a2a9a59c963ad409524d689e6002b` on `feat/docket-boo.9-home-replaces-board`. No push, PR, merge, or ticket status change.

## Verification on Rust 1.101.0

- All seven round 2 regressions passed: three Pull-card focus tests, three narrow remote revision tests, and `kit::rail_close`. The focused rerun also covered the Home build shortcut, Graph filter focus, reader and coordinator controls.
- In private Sway, a saved local Board opened Home with All projects and the saved Decisions tab intact. A saved remote Board opened read-only Home without clicking Home. Enter on the local stuck count worked in project scope, and Space worked in All projects. Both kept their scope. The final binary also passed the alias and all five Graph filter values in both scopes. The round 2 old-peer test showed the compatibility notice when the peer omitted Home data.
- `scripts/gate.sh` passed format and stopped at clippy. A fresh main run and the final branch run reported the same seven errors plus one warning promoted by `CARGO_BUILD_WARNINGS=deny` in `docket-cli/src/connect.rs`. The seven errors are tracked as `docket-cc1`. The branch adds no clippy diagnostic.
- I ran the remaining checks separately on the final head. The workspace suite passed 2,796 tests, including 1,236 window tests. The no-desktop build, `cargo deny`, lint floor, platform boundary, text guard, and all 116 Python script tests passed. The final commit moved the unchanged menu row into the shared control kit.
- `docket check` reported no errors. There are existing ticket and coordination warnings.

## Check 1: 103 open tickets, no state or reason differences

`home::tests::open_ticket_projection_matches_the_passive_report` compared the view models with the passive CLI JSON for eight frozen projects at `2026-12-29T16:41:13.91693943Z`. Herdr was unavailable and there were no live forge rows. Every CLI ticket matched where its view presents an individual status.

| View model | Rows compared |
| --- | ---: |
| Home | 93 |
| List | 103 |
| Graph | 63 |
| Triage | 103 |
| Backlog | 10 |
| Ticket reader | 82 |

The 10 Backlog rows have no active state or reason in the CLI. The Graph count is for tickets that have a node. The reader shows child progress in place of a single-ticket state on 21 epic readers. No required row was missing from Home, List, Triage, or Backlog. The test uses the data that feeds the views, not screenshot text.

## Check 9: accepted performance gap

These are the round 2 release measurements the owner accepted in `docket-q-78b3cef9e7cf256d`. Each build and case used three cold starts and six warm scope switches. Times are medians in ms unless noted. See [setup and method](report.md#round-2-shared-window-snapshot).

| Case | Build | Cold control | Warm control | Cold first populated frame | Warm first populated frame |
| --- | --- | ---: | ---: | ---: | ---: |
| Normal | Board | 1,806.26 | 39.06 | 1,777.13 | 91.31 |
| Normal | Home | 1,809.76 | 36.70 | 1,856.59 | 97.74 |
| Outage | Board | 1,548.60 | 28.24 | 1,683.57 | 86.22 |
| Outage | Home | 1,589.27 | 34.30 | 1,603.27 in 1 of 3, no median | Not detected in 6 of 6 |

The normal populated frame was 79.46 ms later cold and 6.43 ms later warm. At 1280 × 720, the unchanged notices fill the ticket pane in the [warm outage capture](evidence/r3/warm-outage.png). The picture uses fictional projects, not the measured project set. Notice layout stays with `docket-boo.16`.

## Pictures and how to try it

Captured: 0ddc08a461cb2481cebf904759532d6debf44149 4e0266708b3a2a9a59c963ad409524d689e6002b

[Capture manifest](evidence/manifest.json) and [five matched pairs](evidence/r3/) from private Sway at 1600 × 1000. Both binaries use the normal dev profile, fictional Harbor tickets, and the same isolated Herdr and forge. The warm outage frame is the extra. No scratch window remains.

From the worktree, run `mise exec -- cargo +1.101.0 run -p docket-cli -- ui`. Home should be the first ticket tab. Open **Graph**, go to **Epic map**, and use **Epic status** to select **Cross-blocked**. The menu closes, the selected value remains on the trigger, and the grid keeps only cross-blocked epics. If the local footer shows stuck work, activate the count from Graph to return to the top of Home without changing scope.

Raw logs, CLI parity input, and view counts are in `/var/tmp/docket-boo9-build-private/`. See `r3-main-clippy.log`, `r3-final-gate.log`, and `r3-final-workspace.log`.
