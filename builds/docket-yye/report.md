# docket-yye · Context menus

Local head `0c3b617674782db7e93218cb6eaf6ddbd9f60eff` on `feat/docket-yye-context-menus`, including `fix/docket-jei-colours-back` at `a5a5a3687be66985c669b0c048190787a13ae26a`. No push, PR, ticket close, installation or restart.

Tickets: docket-yye
Design: docket-yye docket-q-bbfec99f856f8332 9a1b26877f6c168f2b11285039e2cb02945ac85184a8dd29b1caa85f18dac16a Icons and shortcut hints

Visual change: docket-yye/board: Open the clicked ticket or its waiting question from the card.

Visual change: docket-yye/list: Open the clicked list row without first changing selection.

Visual change: docket-yye/chip: Switch to a project or pin/unpin its chip.

Visual change: docket-yye/disabled: Omit unavailable actions. This failing PR has no screenshots; the menu offers navigation and Send back, not View screenshots or Approve.

Visual change: docket-yye/edges: Flip above and left near the bottom-right corner and shorten long evidence names in the middle.

## Try it

Open [design.html](design.html) for the original inventory and comparison. The coordinator can run the locally built desktop window after integration. Right-click a card with a waiting question, press ↓ then Enter to open that question. Escape dismisses; Shift+F10 or Menu reopens on a focused/selected target. Select prose and right-click within the selection: Copy with Ctrl+C replaces the card menu. No owner actions are in menus. Check a command step for Copy command and a linked ticket for Preview ticket. Try an inactive tab and a project chip. Right-clicking an empty target produces no menu.

For a reproducible offscreen check in this worktree: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 /usr/sbin/mise exec -- cargo test -p docket-window --lib --locked menu`. Set `DOCKET_MENU_SHOTS` to a **new absolute folder** to regenerate the 20 images (capture refuses existing paths). Native GPUI, not a registered web app: no preview unit, URL, DB, seed, walkthrough or video. No scratch terminals or desktop windows launched; only headless test contexts and headless Chromium for design review.

## Evidence

The following files are from the final head, captured by `input_tests::menu::menu_pairs_at_both_widths` in a single run after the second merge. Before = same fixture with menu closed; After = real right-button down/up, menu open. These are paired states on the same revision as requested, not screenshots of an earlier commit. Use `evidence/`, not the earlier `evidence-891f5b6/` or proposal images. Checked all dimensions, distinct before/after data, and inspected the rendered output.

| Change | Before | After |
| --- | --- | --- |
| docket-yye/board | [658](evidence/board/658-before.png) | [658](evidence/board/658-after.png) |
| docket-yye/board | [1198](evidence/board/1198-before.png) | [1198](evidence/board/1198-after.png) |
| docket-yye/list | [658](evidence/list/658-before.png) | [658](evidence/list/658-after.png) |
| docket-yye/list | [1198](evidence/list/1198-before.png) | [1198](evidence/list/1198-after.png) |
| docket-yye/chip | [658](evidence/chip/658-before.png) | [658](evidence/chip/658-after.png) |
| docket-yye/chip | [1198](evidence/chip/1198-before.png) | [1198](evidence/chip/1198-after.png) |
| docket-yye/disabled | [658](evidence/disabled/658-before.png) | [658](evidence/disabled/658-after.png) |
| docket-yye/disabled | [1198](evidence/disabled/1198-before.png) | [1198](evidence/disabled/1198-after.png) |
| docket-yye/edges | [658](evidence/edges/658-before.png) | [658](evidence/edges/658-after.png) |
| docket-yye/edges | [1198](evidence/edges/1198-before.png) | [1198](evidence/edges/1198-after.png) |

## Review

Reviewed in-session against `00fe07caac52172bc8091f0d4cc8638d4731b88c`, isolating the menu changes against `a5a5a36` after the authorized merges. `git diff --check` clean.

- **Standards:** Fixed three overlength functions after the merge; shared the PR card opener and used shorter imports for marker bindings. The menu uses `docket_fsm::machine!`, table coverage, and effects outside `step`. No new dependencies, asset copies, lint exceptions or protected-file edits in the menu diff. No open findings.
- **Spec:** Fixed an empty replacement retaining an open menu, loss of blur dismissal when root focus returned, horizontal edge flipping, screenshot retry wording and snapshot dismissal on initial sizing. All 18 menu tests passed (6 model, 12 rendered). Tests cover real right presses, keyboard open/move/activate, focus loss, outside press, scroll, selection precedence, missing controls, stale evidence, screenshot retry, one send-back and copying without completing a step. No open Critical/Important findings. Affordance review: first row highlighted, actions have text plus 14 px bundled icons, and a divider separates sending from opening. Herdr conventions guided row geometry and key hints (Jakob’s law).
- **Risk:** No new persistence, wire schema, shared config, or approval paths. Dispatch rechecks the painted subject against current controls, including checkout, PR head, evidence list and step content. The stale-evidence test proves a changed link is not followed. Approval, answers and completion stay off the action list. No open findings. Native macOS and live desktop interaction were not run here; Linux headless GPUI exercised the merged code. The upstream branch’s unrelated changes were not independently audited.

## Commits and remaining work

- `03e9545` model and tests
- `29aae00` live handlers and rendered input tests
- `5845198` merge `4ebd53e`, adapt approval cache lookup
- `891f5b6` bundled icons, edge placement, retry and evidence tests
- `0c3b617` merge `a5a5a36`, portable fixture output

Coordinator owns publication and installation. Tracked files clean. [Scratch cleanup refusal](cleanup-blocker.md) records the exact blocked command and guard response. Untracked render scratch files and the Chromium profile were left alone; two pre-existing untracked ticket files were untouched. No scratch terminal addresses. `docket check` in main returned valid with no errors; 30 unrelated warnings.

## Final gate

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited **0**. [Full final output](final-gate.txt). Two CLI fixture diagnostics about missing recommendation/evidence, not compiler warnings. Selected output:

```text
test result: ok. 362 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 26.87s
advisories ok, bans ok, licenses ok, sources ok
test tests::platform_names_stay_in_platform ... ok
text guard ok (646 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.258s

OK
```
