# docket-yz6: Ticket mark after integration

An unreadable hold no longer blanks the project. Only the affected ticket moves to Blocked with `Held · state unknown` and `Hold unreadable`. The reader says `Update docket to read it.` below the ticket title. The hold file stays intact. The CLI reports the ticket as held, does not give it another slot, and still counts an independently observed live build.

## Merge commits and resolutions

| Merge commit | Integration parent | Resolution |
| --- | --- | --- |
| `dd4d788b740a2995d45c3788a15355b58c16779a` | `671c40a015c4ab38f7aec37f91845e89d9dcfa1c` | `crates/docket-window/src/board.rs`: kept the five-lane display and the integration's live-claim rules. Passed unreadable records through the display Board and epic tiles. Kept compact stopped-turn details for readable cards and the integration's hidden detail on Done cards. An unreadable record takes precedence and renders its own status and warning. The auto-merged `graph/dashboard.rs` needed the same wait data in both Board projections. `crates/docket-window/src/drawer.rs`: kept normal reader metadata and its status pill. An unreadable record uses the approved plain status instead. |
| `c51901a7d165d521851ebc524e30caa68e91a8ea` | `3abd2c9bd2920d79f2aa452cbf8727119356c74b` | Records-only update, no conflicts. |
| `8c7857372494556e84c23fc28558c8d1bf6e0f03` | `88e64ddc9a5a57ef6fc61a961a9bbc6fe5f72c7d` | Carry-check update, no conflicts. |
| `521185a1726304f1e1ee1fee86a1f57a374865c0` | `c22fcdb2ff331906118d90556d1d5f88254671a4` | Needs you and Foreman removal, no conflicts. The capture script now explicitly opens Questions from the new navigation. |
| `848e74c17225d43d728d8970dfc02b5575675e9c` | `1b77418e4fa020dde62be9b24967378f99176d11` | `crates/docket-window/src/drawer.rs`: keep unreadable status first, then the integration's new epic child-progress row, backlog metadata, and normal status pill. No other conflicts. |

No rebase or push. The worktree is clean.

## Evidence

Captured: 1b77418e4fa020dde62be9b24967378f99176d11 848e74c17225d43d728d8970dfc02b5575675e9c

[evidence/manifest.json](evidence/manifest.json) lists all six before/after pairs. The native Linux captures are 1198×800 and 658×800. Before, an unknown hold field empties both panes and prevents opening the reader. `ready --go --json`, `ready --go --unclaimed --json`, `capacity --json`, and `stalled --json` each exit 2 with no rows. After, the fixture loads, the reader opens, and the unrelated question remains visible. The separate Questions fixture shows the unreadable-question notice while keeping the readable question's answer controls.

The new Board regression failed at `stalled.cards.is_empty()` when the unreadable-record precedence was removed. With it restored, all 12 dashboard tests passed. Both rendered unreadable-record tests also passed during conflict resolution. The final workspace gate reran them and the CLI regression for the outstanding grant and independently running build. `git diff 1b77418e4fa020dde62be9b24967378f99176d11...HEAD --check` passed. `docket check --json` returned `valid: true`, no errors, and five existing warnings.

## Review notes

- **Standards:** Reviewed against the brief's base `9d4c274f` and isolated the ticket diff against the last merged tip. No open findings. Both Board projections use the same wait data. The merge adds no state transition or lint exception.
- **Spec:** Fixed the merge risk that an unreadable record could sort into Stalled. The affected card, update hint, and unaltered readable rows match Ticket mark. The existing Stalled lane and epic reader progress still apply to ordinary tickets. Unreadable step-record parsing remains outside this build.
- **Risk:** The CLI test checks that the affected pickup cannot reuse an existing grant, that its independently running build still counts, and that the exact hold bytes survive. Partial question reads supply display cards, not approval evidence. The installed-hook merge verifier passed at the final SHA. No live GitHub merge was attempted.
- **Rendered UX:** The card mark belongs to the affected ticket, and the update hint sits directly below its title. That grouping follows the approved layout and uses proximity to identify which record failed. There is no clipping at either width. The hint is text, not an update button, and the readable question's controls still fit below the notice. The integration's `Needs you` navigation replaces the old Questions tab in the screenshots. No light theme or macOS capture was run.

## Final gate

Ran in `~/dev/utils/docket` in terminal `t4ks`:

```sh
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-yz6 \
  --gate-timeout 5400 \
  --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' \
  --gate 'python3 -B -m unittest discover -s .agents/skills/verify-merge' \
  --gate 'timeout 1800 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 python3 .agents/skills/verify-merge/verify-merge.py "~/dev/dotfiles/agents/claude-hooks" "~/dev/utils/skills/pi/house-guard/index.ts"'
```

```text
check_gate docket-yz6: ok
gates feat/docket-yz6-unreadable-hold: ok
```

`gates.json` records all three exit codes as 0 at `848e74c17225d43d728d8970dfc02b5575675e9c`, against `1b77418e4fa020dde62be9b24967378f99176d11`. Earlier gate attempts were cancelled while queued on superseded heads (`gate-fail-3.log` and `gate-fail-5.log`), interrupted by reboot, or reached the external verifier's old 600-second limit (`gate-fail-4.log`). The verifier passed under the coordinator's 1,800-second allowance at `8c785737` and again at final HEAD.

## Try it

From `~/dev/utils/holdmark`:

```sh
python3 .pi/yz6/capture.py after .pi/yz6/docket-after-848e74c1
```

The script seeds two scratch Git repos, starts private headless Sway, and writes the six `after.png` files in `evidence/compare/`. In the Board and reader pairs, look for the blocked `tour-1.1` card and the update hint. In the Questions pair, look for the separate unreadable question and the readable route question below it. There is no devserve unit, URL, database, browser walkthrough, or video for this native app.

No scratch window remains. Scratch terminals finished: `t49w`, `t49z`, `t4b0`, `t4b4`, `t4bm`, `t4bp`, `t4bs`, `t4d9`, `t4dq`, `t4hg`, `t4hj`, `t4hn`, `t4kj`, `t4kk`, `t4km`, `t4kq`, `t4ks`. No child agents were started.
