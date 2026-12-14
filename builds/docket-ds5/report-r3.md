# docket-ds5 — Split desk integration

Resolved the in-progress merge and committed `785d562d893a4de0125539f433f4fd2501ce8cce` (parents `d9ca9e3`, `afcdaab`). Clean branch, no push or install.

- `coordinator.rs`: route and link discovery now share the Git common-directory scope check. An unlisted repo returns `Route::NotConfigured` and no `Link`, including with a launcher, a live labelled terminal, a sole agent, a fallback, empty Herdr or offline Herdr. Linked checkouts retain the matching repo hint. No missing link can offer Start or Use this one. Late reads cannot insert a removed repo.
- `view.rs` and `connection.rs`: kept the single footer message. The footer uses `Pane::Status.plain`; Go sentences, session rows and program names use `Pane::Go.plain`. Buttons stay buttons. Kept the incoming click path, Answered and Go count behavior.
- Added `unconfigured_repo_has_no_link_even_with_a_launcher`, extended scope/linked tests and the unlisted wake test. GPUI tests drag and copy the status, candidate name, explanation and launcher line, verify neither button is selectable, then exercise the buttons.

**Try it:** run `target/debug/docket ui`. Select text in the footer or Go and copy it. Dragging a session name does not choose it. The action beside the row remains a button.

**Captures:** retook all 14 `cl-*` views (Connected, Choose, None, unset, Offline, Starting and timeout at 658 and 1198). ImageMagick `compare -metric AE` reported zero differing pixels for each, so the existing PNGs stand. Used the approved temporary probe against the orchard fixture on silent workspace 15. No real agents. The slow launcher exited normally after release at 68 seconds. Closed scratch PID 1668140; final client check found only PID 1508034 with the real runtime. Removed probe controls before the final gate and rebuilt the ordinary binary.

**Verification:** `scripts/gate.sh` exited 0; 202 window tests passed. `git diff --check` against both parents clean. `docket check` valid, only the pre-existing stale closed docket-b1n Go warning.

```
text guard ok (338 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.500s

OK
```
