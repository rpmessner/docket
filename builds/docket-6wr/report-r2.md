# Report: docket-6wr round 2 (build, complete)

Branch `feat/docket-6wr-pair-screens`, worktree `~/dev/utils/docket-pairbuild`.
Passing HEAD: `01298f287db01ad6bfc1f53ed4e7c9eada413f2d` (merge of integration tip `cb517707`, as asked).

## What changed

Commits on top of 3a91024e:

- `a19ac1ff` fix(docket-6wr): reserve Pairing once, put it first in the top bar's tab order, show its words only when the bar has room to spare
- `180636aa` test(docket-6wr): projects the Pairing icon leaves off the 1198 bar open from +N more; update the names those tests expect
- `01298f28` merge of `cb517707` (clean, no conflicts)

### Root causes (found with bounds dumps before any change)

Gate-fail-8 had nine failures, not eight: `projects::grouped_finders` failed too. It is fixed by cause 1, with no test change.

1. **Double reservation.** `pairing_button` is rendered inside `machine_bar`, so `width(machine_row)` in the project budget already counted it. `project_room` then subtracted it a second time. It also subtracted it in the wrapped bar, where Pairing sits on a different row from the projects. Dump at 658 (`arrows658`): with the reservation the Project scroller was 250 px wide; without it, 342 px.
   - Fix: `project_room` no longer subtracts it.
   - Fixed with no test change: `grouped_finders`, `narrow_project_badges` and `all_projects_chip_is_pinned_first_with_divider_and_stable_coordinates`. The last keeps its exact coordinates.
2. **Tab order.** Pairing was a new tab stop between Add machine and the selected project tab. Dumps showed the machine focus reached only at Shift-Tab #3 and the project focus only at Tab #3.
   - Fix: Pairing is now `tab_index(-1)`, first in the top bar group. Add machine stays next to the project tabs, and Projects stays next to the footer.
   - I first tried putting it last, but that broke `kit::footer::footer_tab_order`.
   - Fixed with no test change: `arrows_change_project_and_tab_reaches_picker` and `request_button_fits_with_many_projects_and_opens_by_keyboard`.
   - Pairing is still reachable: Shift-Tab from Local, then Enter, opens it. The new test `pairing_button_opens_by_keyboard` covers this.
3. **Collapse rule.** The old rule only collapsed when zero project room was left, so it never fired. At 1198 the words left 170 px of slack, which was not enough for project 0.
   - New `fit_top_bar` rule: wrap the bar as if Pairing were its icon (its narrowest form). Then show the words only when no project waits behind "+N more" and the row has spare width for the extra 32 px.
   - On a wrapped bar, the spare width is the gap before the requests. On an unwrapped bar, it is the tab room left after `fit_tabs`, which now returns `Fit {shown, width, hidden}`.
   - This matches both approved pictures. The top bar region is pixel-identical to approved A at 1198 and at 658.
   - Fixed with no test change: `six_waiting_projects_keep_the_last_selection`.
4. **Clipped request border at 1198.** It was clipped because of cause 1. The Review button is now 208 px (cap 210) with its right border intact. Compare after-bar-1198-dark with approved A: 0 px differ in the top 10% of the image.

### Tests whose expectation changed

Each hidden name is checked first by a new test. It opens the "+N more" chip, checks the project is listed (ahead of All projects when it is waiting) with its mark inside the row, chooses it, and checks the project opens. The checks use the `Session::opens_from_more` helper.

| Test | Old expectation | New expectation | Why | Hidden-name check |
| --- | --- | --- | --- | --- |
| `projects::project_marks_leave_room_for_overflow_and_shorten_long_names` | at 1198, 2 pinned tabs shown | at 1198, 1 shown (analytics-console); build-automation not on the bar | The 36 px icon + gap takes build-automation's room; the 658 row and all other assertions are unchanged | `projects::pinned_project_opens_from_more`: listed under "+3 more" after the waiting projects (it waits on nobody) and opens |
| `topbar::selected_in_place` | at 1198, skills, herdr, docket, form-engine-next, jazz in place | skills, herdr, docket at both widths | The icon pushes form-engine-next and jazz into "+2 more" | `topbar::hidden_tabs_open_from_more`: both listed ahead of All projects and open |
| `topbar::arrows_traverse_pinned_all_projects_tab` | Left from All wraps to form-bench | wraps to herald | Coordinator answer A: the contract is "wraps to the last visible tab", and that still holds. At 1198 the row is full (19 to 1180 px) and the icon pushes form-bench into "+1 more" | `topbar::hidden_tabs_open_from_more`: form-bench listed ahead of All projects and opens |

I checked that `opens_from_more` can fail: with `waits` flipped for build-automation, it fails on the order assertion.

The other tests named in the brief (`narrow_project_badges`, `all_projects_chip…`, `arrows_change…`, `request_button_fits…` and `six_waiting…`) pass with no change. So does `grouped_finders`.

### New tests

- `projects::pinned_project_opens_from_more`
- `topbar::hidden_tabs_open_from_more`
- `pairing::pairing_button_opens_by_keyboard`
- `pairing::pairing_button_collapses_only_when_projects_overflow`: words (68 px) with room to spare; icon (36 px) once "+3 more" appears.

## Evidence

Whole-window `Request::Shot` captures with made-up data are in `~/dev/utils/docket/builds/docket-6wr/evidence/`. `manifest.json` has 9 views, each with a before and an after:

- the seven sheet views
- `bar-1198-dark` and `bar-658-light`, both with the request open

The befores were retaken at f538a2dc in a scratch detached worktree, since removed. The capture fixture there is a port of the after fixtures without pairing, which f538a2dc lacks.

- Six far sheet afters are byte-identical to the previous captures. All seven retaken befores are identical too.
- `after-compare-recording-658-light` changed only in its top bar. Before the fix, beta was hidden behind "+1 more" because of the double reservation. Now alpha and beta both show, as at f538.
- `after-bar-1198-dark` and `after-bar-658-light`: the top bar is 0 px different from approved pictures A. The rest of the window differs only in the random temp path and question id.

## Review findings

- **Standards:** fmt and clippy (`-D warnings`) are clean, with no `allow` or `expect` added. The `measure` function in `sheet.rs` duplicated `view::width`, so I removed it and used `width`. The `⇆` literal is now the named constant `PAIRING_ICON`. Open (Minor): `local_tabs` now runs twice per frame, once to decide the collapse and once to render. This doubles the top bar's text measuring on local screens. I left it uncached to keep the change small.
- **Spec:** matches approved option A (`docket-q-238ab94e4228bfdc`). The "Centered sheet" is unchanged, and so is its copy. One keyboard behaviour is not pictured: Pairing comes first in the top bar's tab order, ahead of Local, although it sits to the right of +. Forward Tab into the top bar therefore lands on Pairing first. It is the only order that keeps both existing tab-order contracts.
- **Risk:** no persistence, wire, protocol (docket-vbl) or public API change. On far screens Pairing is not shown, and `fit_tabs` only returns more data, so the far shortcut layout is unchanged.

## Remaining work

None for this round. I filed no new tickets.

## Gates

- Final gate under the shared lock, run from the main checkout: `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-6wr --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
  - Result: `check_gate docket-6wr: ok` and `gates feat/docket-6wr-pair-screens: ok` at `01298f28`.
- The first attempt failed in `docket-core` `herdr_snapshot::mac_snapshots_probe_once_and_recheck_on_refresh` with `TimedOut` (`gate-fail-9.log`). That test has a 3 s budget, and the load average was 54 on 16 cores. It passed 3 of 3 times on its own. This branch does not touch docket-core. The rerun passed.
- `docket-window` lib: 837 tests pass at a19ac1ff/180636aa, plus the full gate at the merge.

## Try it

Not applicable: this is a Rust window change with no devserve app. The evidence above is from window captures. I left no scratch windows or child terminals open, because I started none.
