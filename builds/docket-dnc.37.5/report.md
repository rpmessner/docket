# docket-dnc.37.5 — Project picker and All projects

Clean `feat/docket-dnc.37.5-project-picker` in `/home/rpmessner/dev/utils/docket-picker`, based on `74c9b7de4f52a27d1a8f25822cfdbd03d098fe3b`. Both commit hooks passed. No push, PR or merge.

- `220694ad56887ea42a4f5b45e6ee2d973337d20c` — picker, scope, queues, wire and CLI
- `6bad9bc32036284fff1735ae6ec572aae963c96b` — rendered tests, README and decision 44

## Try it

Run `target/debug/docket ui` from this checkout with a test config. In the top-right picker type part of a project name, Pin it, press Escape and click its shortcut. Open the picker again and use ↑, ↓ and Enter. With five projects or fewer, the original buttons and clickable counts are also present.

Start a draft, switch to another project and open a pull. Choose All projects. The ticket heading names the project you left; the decision rows name their own projects. Open a question or pull to read it. Choose each original project again: its tab, card, scroll and draft should return. The CLI equivalents are `docket ui send all-projects`, `docket ui state` (`all_projects` plus ticket `repo`) and `docket ui send repo NAME`. For a self-contained run without a window or real decisions: `cargo test --locked -p docket-window input_tests::projects` and `cargo test --locked -p docket-window combined_send_back`.

## Scope and rules

The ticket project remains the non-null `Shell.repo` in both states. `scope.rs` declares the table; the parked decision view belongs only to All. No project selection is inferred from a pull number.

| From | Combine | Choose project |
| --- | --- | --- |
| Project | All: park decision view, retain ticket project | Project: existing checkout switch |
| All | All: keep view | Project: restore parked view before checkout switch |

- All projects comes first, then pinned projects, then the rest, alphabetical within groups. Filter is a case-insensitive substring. Pins use checkout paths in `pinned-projects.json` alongside the window journal. Above five projects, the first two pins at 658 and first four at 1198 have shortcuts (breakpoint 860). Additional pins stay first in the scrollable menu. The picker shows nonzero Questions, Your steps, Pull requests and Go counts in that order. All shows combined Questions and Pull requests counts only.
- Questions and Pull requests combine by creation time, oldest first, with checkout path and ID/number ties. Your steps, Go and Answered remain available by choosing a single project. The ticket pane stays on the last project with its name in the header. A combined decision doesn't switch it.
- Acceptance box 3 follows the owner's round 4 correction: restoration, not a floating card, pin or Dismiss. The base already kept project views and used the navigation table to close readers. This build parks the decision desk and its scroll handles for All, separates inboxes by checkout so drafts travel with their questions, and reuses the existing receipt and delivery paths. Combined readings don't enter single-project navigation history.

## Verification and review

- **Standards:** `docket_fsm::machine!` with TABLE test, window-only state, theme colors, no protected changes. Top-bar implementation in `crates/docket-window/src/view/picker.rs`; integration touch points in `view.rs` and `view/panes.rs`. `git diff --check` against base clean. `docket check` valid with the existing stale Go mark warning for closed `docket-b1n`; not cleared.
- **Spec:** rendered tests started red on missing picker. `twenty_projects` at both widths covers real filter keys, pin, preference reload, Escape, shortcut, unpin, arrows, Enter and the last row. `control_keeps_the_ticket_project_until_repo_selection` checks both wire actions. `all_projects_restores_the_project_card_and_draft` checks five projects, a typed answer, a pull card and its −60 px scroll. Existing checkout restoration tests remain green.
- **Risk:** `all_projects_keeps_ticket_project_and_routes_decisions` answers alpha while beta owns Tickets, then approves beta #7 while alpha #7 is also listed. `combined_send_back` at 658 verifies beta's saved failure record and coordinator message, no alpha record. Row identity binds path plus question ID or pull URL. Review caught and fixed the Review in Questions link, evidence ticket lookup and delayed answer clicks to keep their original checkout. Forge and coordinator fixtures, not real pull requests.
- **Critique:** the old strip cut off project names at both widths. Hick's law informed the five-project cutoff and filter; Fitts's law informed the 40 px rows and separate Pin hit areas. Reduced repeated Pin emphasis, added total project count to the filter prompt and aligned the picker with the menu. No overflow seen in the final captures. Checks used GPUI headless windows, not a live Wayland session. No scratch window opened or left behind. Hyprland showed only unrelated PID 3536518 on the normal runtime directory.

`RUST_TEST_THREADS=4 scripts/gate.sh` exit 0 with `DOCKET_PICKER_SHOTS` enabled, 257 window tests passed. Log: `/home/rpmessner/dev/utils/docket-picker/target/gate-verified.log`.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (421 tests, 0 expectations)
Ran 10 tests in 0.259s
OK
```

## Captures

Under `/home/rpmessner/dev/utils/docket-picker/target/` (copy before retiring this worktree). Made-up data, 689 logical px high, 2× render scale. The base only had the strip, no open picker state.

| Width | Before | After |
| --- | --- | --- |
| 658 | `before/658-closed.png` | `final-shots/658-{closed,open,filtered,pinned}.png` |
| 1198 | `before/1198-closed.png` | `final-shots/1198-{closed,open,filtered,pinned}.png` |

Also `final-shots/all-questions.png`, `final-shots/all-pulls.png`, `final-shots/beta-pull.png`, and `final-review.png` (picker detail comparison).
