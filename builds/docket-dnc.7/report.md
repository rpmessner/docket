# docket-dnc.7 — shell and Dashboard

Ready for Ryan’s check. `feat/docket-dnc.7-window-dashboard` at `ac88c0eb55655a7c5ed34730718d125e9def0ea6`, clean worktree. No push, PR or ticket edits. All windows started by this build are closed. I left the coordinator’s window alone; it predates the last baseline adjustment.

## Try it

```sh
/home/rpmessner/dev/utils/docket-window/target/debug/docket ui
```

The actual `~/.config/docket/config.toml` lists dotfiles, skills and docket. Switch at top right; epic titles should use the free width, with progress and done counts aligned right. Blue means done in Ryan’s theme. Wheel or use the up/down buttons on each overflowing column to reach every card, one whole row at a time. Click a card for a plain-text preview and Close to dismiss it. Graph and Questions are placeholders; clicking an epic selects its Graph placeholder.

For a disposable redraw check, run in bash from the window checkout:

```sh
cd /home/rpmessner/dev/utils/docket-window
scratch=$(mktemp -d)
mkdir -p "$scratch/docket" "$scratch/example/tickets"
printf 'repos = ["%s/example", "%s/missing"]\n' "$scratch" "$scratch" > "$scratch/docket/config.toml"
XDG_CONFIG_HOME="$scratch" target/debug/docket ui &
```

Expect `Could not read missing: <reason>.` alongside the good repo, with `Nothing is building.`, `Nothing is ready.`, `Nothing is blocked.` in the three columns. Then run:

```sh
cp crates/docket-core/tests/fixtures/canonical.ticket "$scratch/example/tickets/test-1.md"
```

`Read me` appears under Ready next. Edit that scratch ticket’s title and save; the card should change within a second. Change only the scratch config to `repos = []` for `No repos yet. Add one to the config file at <path>.` A slow initial read shows `Reading tickets…` only after 200 ms; local reads usually finish first.

## Acceptance and evidence

- The CLI opens GPUI without repository discovery. The window reads the XDG config (fallback `~/.config`), expands `~`, follows Omarchy’s state theme with dark defaults, and consumes the core projection including parentless tickets. Core shares graph state and unblock counts. Screen/drawer transitions are a `docket_fsm` table.
- Rust tests cover screen/drawer transitions, 200 vs 201 ms, missing config, a broken repo alongside a healthy empty fixture, all three empty columns, blocker copy, whole-card sizing, theme fallback, direct edits and atomic replacement. The core fixture verifies parentless ordering, blockers and live labels.
- Real executable, disposable repo: after a quiet 500 ms, **45.7 ms** from writing the ticket to the next Wayland surface buffer attachment. A separate offscreen GPUI test changed `Read me` to `Edited while open` and compared frames; **673 ms** including GPU readback and test-clock stepping. No display input or screen capture. Temporary Rust harness under `target/dnc7-headless` uses GPUI test support outside the production lockfile. Headless visibility simulation verified the poll task exists when visible, drops on hide and resumes on show.
- Real three-repo debug build at `bb12e8d` (only the metadata line-height changed afterward): Hyprland class/title `docket`, mapped, not hidden, 1233×621. `/proc` user+system 16 ticks at 100 Hz over 60.002 s = **0.267% of one core**, reaped children 0 measured ticks. RSS 211088 → **211212 KiB** (~206 MiB). An earlier two-repo sample changed window dimensions during measurement and used 1.23%; not a stable idle run. Live process had inotify watches for all three ticket directory inodes. Coordinator also confirmed three buttons live. The apparent missing third repo was a different measurement window using a two-repo config.
- Temporary evidence at `/tmp/tmp.YKpXfpRvWQ/`: `real0.png`, `real1.png`, `real2.png` are **offscreen** GPUI renders of dotfiles, skills and docket using the real config. `baseline-before.png` and `baseline-after.png` show the shared line height fix. `before.png`/`after.png` show the scratch edit. `idle-real` contains samples. Ryan’s own visual check remains with the coordinator.

## Review against 6402d759c64930f4f790bf96d6486e0799f00a5f

### Standards — ready

Core projection in `crates/docket-core/src/graph/dashboard.rs` avoids copying domain classification into the window. `navigation.rs` declares all state/event pairs. Fixed the fixture’s erased error and disallowed write in `7505222`; no lint exceptions. Only the two explicitly approved policy commits changed protected files. No open Important/Critical findings.

### Spec — ready for user check

Important, fixed: `view.rs` originally took 12 cards and used one shared scroller. `columns.rs` now measures the available height and gives each column a range, controls and whole-card wheel scrolling without a cap. The prototype (`mod/main.js:148–167`) actually showed epic first and capped at 12; followed coordinator feedback over that detail. ID and open blocker ID/count or positive unblock count come first; only mixed-epic boards show the parent afterward, and the preview lists all open blockers. Fixed duplicate heading, added explicit legend and filled Done colour, set Wayland app ID, widened titles and corrected metadata baselines. Full Markdown/document drawer and real Graph/Questions declined as later tickets.

### Risk — ready

`watch.rs` arms directory watches before reading, so replacements and changes during reads are queued. `lib.rs` serializes reloads, coalesces for 40 ms and keeps the selected repo by path. No periodic file scans. One 15-second Herdr task is scoped to visibility and does not notify on identical results. A query already in flight on hide may complete under core’s 250 ms deadline. Linux inotify/Wayland only; an absent watch directory falls back to its nearest existing ancestor, so unrelated changes there can cause additional reloads. No open Critical/Important findings. Did not test other compositors or other operating systems.

## Commits

- `2d0ad54` Ryan-approved GPUI wrappers, duplicate subtree and initial licence exceptions (`deny-proposal.md`).
- `79d302a` core Dashboard projection.
- `7505222` fixture guard compliance.
- `4816fa9` first runnable native Dashboard and CLI.
- `8f2c6f9` Ryan-approved replacement of per-crate exceptions by the eight-licence allow list; wrapper and subtree rules unchanged.
- `9d4ad02` Omarchy, watches, visibility polling.
- `89117e6` independent scrolling, blocker details, legend, app ID.
- `bb12e8d` responsive titles and narrow details.
- `ac88c0e` shared metadata baseline.

## Final gate

`scripts/gate.sh` exited 0. Format, warnings-denied Clippy, locked workspace tests and doctests passed; `git diff --check` clean. Rebuilt `target/debug/docket` with `cargo build --locked -p docket-cli`. Complete gate log: `/tmp/tmp.YKpXfpRvWQ/final-gate`.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 4 crates)
text guard ok (47 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.231s

OK
```
