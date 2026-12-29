# docket-ism r3: running builds in hidden projects on the Projects button

Partial? No. Every done criterion holds. HEAD `015cf529` on `feat/docket-ism-running-count`, two commits (`0a83b4c7`, `015cf529`) on base `1ddeb1ae`. Nothing pushed.

## Round 3: unranked projects now count

Review item 1 is done. A project the ranking leaves with no tab at all (more than five projects, not pinned, nothing waiting, not open) adds its running builds to `Projects · N running` and sits in the running-first list with its `N running` tag, like a tab dropped for width.

- `shortcuts.rs`: `LocalTabs.untabbed` lists those projects with their running counts. `fit_tabs` takes `Marks { ranked, untabbed_running }`, so their count reserves label room at every width. The header adds them after the width-hidden ones in the list. Remote tabs pass `untabbed_running: 0`.
- Red test, failing for the right reason (precondition asserted: no tab, nothing waiting; button read `Projects`): `projects_without_a_tab_because_they_are_unranked_count_too`. A sixth project `zeta-garage` with a closed ticket and 2 builds gives `Projects · 2 running`, and it is listed above `dockyard` and All projects, tagged `2 running`. Now green.
- Test support: `write_ticket`, `epic_md`, `task_md`, `init_git` in `chips_evidence.rs` and `Shell::needs_you` are now `pub(super)`/`pub(crate)`.
- `cargo test -p docket-window`: 1182 passed; clippy and fmt clean.
- Pictures: the fixture has five projects (all ranked), so this round cannot change them. I re-ran the capture at the new HEAD and the three `after.png` files are byte-identical to the stored ones. Main moved to `159a86c5` (docs only), so the `before` pictures are still current. `manifest.json` is unchanged.
- Gate rerun at `015cf529`, terminal t81t, exit 0: `check_gate docket-ism: ok`, `gates feat/docket-ism-running-count: ok`. Same command as below.

Everything below is the round-2 report, still true except where the round-3 text above overrides it.

## What changed (`crates/docket-window/`)

- `view/picker/shortcuts.rs`
  - `projects_button_with(t, open, running)` draws `Projects · N running`. `projects_button` is the same with 0.
  - `fit_tabs` takes a `Mark { waiting, running }` per ranked tab instead of `&[bool]`. Counting runs only for tabs that stay hidden, so the open project's builds are never in N. The extra width of the longer label is reserved together with `+N more need you`. Showing a tab that holds all the running builds gives the label's room back.
  - `Fit.labelled` is false when even the open tab alone leaves no room for the label. The button then stays `Projects` rather than overrunning the bar (found by the width sweep at 900 px, which overran by 13 px).
  - `Shell::running_in(index)` reads the existing count: `Limits::capacity(prefix, …).repo_running` over `Shell.builds`. `docket-core` is untouched, as is `herdr.rs`.
- `view/picker.rs`
  - `open_running_picker` opens the list with the hidden running projects first and sets `Menu.tag_running`.
  - `running_tag` adds `N running` to those rows only.
  - With nothing hidden and running, the button opens the plain, untagged list as before.
- `machines/view.rs`: remote tabs pass `running: 0`, so they are unchanged.
- Untouched: pinned order, per-tab waiting counts, `+N more need you` and the list it opens, the footer count, the slot limit and its menu.

## Tests (new file `input_tests/topbar/running_hidden.rs`)

Red before the change (4 failed, 2 passed as regression guards), green after:

| Test | Before | After |
|---|---|---|
| `hidden_running_builds_count_on_the_projects_button` | red | green |
| `the_count_follows_the_builds_as_they_finish` | red | green |
| `the_label_reserves_room_so_the_button_never_leaves_the_window` | red | green |
| `the_list_puts_hidden_running_projects_first_each_tagged` | red | green |
| `no_running_builds_in_hidden_projects_leaves_the_button_alone` | green | green |
| `the_plain_button_opens_the_list_untagged` | green | green |

`the_label_reserves_room…` sweeps 900–1300 px and asserts the label costs a tab somewhere and never pushes the button past the bar's gutter. `running_hidden_capture` is env-gated (`DOCKET_ISM_OUT`, `DOCKET_ISM_NAME`) and does nothing otherwise, like `topbar_capture`.

`cargo test -p docket-window`: 1181 passed. `cargo clippy -p docket-window --all-targets` and `cargo fmt` are clean.

## Pictures

Made-up projects and builds (5 running in the hidden project, 1 in the open one). Rendered offscreen at HEAD against base. The before copy was a `git worktree` at `1ddeb1ae` under `/var/tmp`, now deleted. Tightly cropped. Manifest: `~/dev/utils/docket/builds/docket-ism/evidence/manifest.json`.

- `docket-ism/topbar-1087` (1087 dark): `~/dev/utils/docket/builds/docket-ism/evidence/docket-ism/topbar-1087/before.png` → `after.png`. The bar reads `+3 more need you`, `Projects · 5 running`.
- `docket-ism/topbar-658-light` (658 light, wrapped bar): `…/topbar-658-light/before.png` → `after.png`. Before, `skyline` still has a tab; after, the label costs that tab, as the mockup predicted for B.
- Extra, the opened list at 1087 dark: `~/dev/utils/docket/builds/docket-ism/evidence/docket-ism/opens-1087/after.png`. `form-bench` is first, tagged `5 running`, above All projects.

## Gate

Run once from the main checkout in its own terminal (t81p, exit 0):

`cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-ism --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`

Output: `check_gate docket-ism: ok`, `gate: slot 1 of 3 after 0s wait`, `gates feat/docket-ism-running-count: ok`. Passing HEAD `015cf529` (round 2 passed at `0a83b4c7`). The listed gate is only `scripts/gate.sh`, so I did not run the second recording command separately; the gate above already recorded it for this HEAD. Terminal t81p has exited; no test sessions started.

## Review notes

- **Standards:** the diff has no `as` casts, no unchecked arithmetic, and no new dependency. fit_tabs stayed at 7 arguments by bundling `waiting` and `running` into `Mark`. The two cases that differ (local tabs and remote tabs) stay separate, with no shared abstraction.
- **Spec:**
  - N counts running builds in hidden projects only, never the footer total.
  - The wording is `Projects · N running`; the rows are tagged `N running`.
  - There is no separate chip.
  - The footer is unchanged.
- **Risk (concurrency, wire formats, persistence):** none touched. Per-frame cost is one `capacity()` call per ranked project plus two extra button measurements per `fit_tabs` step.
- **Fixed during review:**
  - Overrun at narrow width, via `Fit.labelled`.
  - Clippy arithmetic and too-many-arguments findings.
  - The unlabelled button now opens the plain list too.
- **Open and unverified:**
  1. Closed in round 3 (see above).
  2. The list opened from the button uses the existing short layout, as the `+N more` list does: no ordering arrows or type panel. That matches the design-round prototype. I did not check it against the owner's real window.
  3. `ux-critique` is only my own read of the three captures. The 658 wrapped bar and the 1087 bar both read cleanly with no clipping. The `5 running` tag sits a little loose from the waiting badge; I left it as in the mockup.
