# docket-el0 round 2: capture the Dock comparisons

## What changed

Commit `f3500b7bf68195810d55b5e305c08ee57b371ce2` adds `scripts/mac/capture-dock-badge.py`, its Swift capture helper, and manifest tests. It does not change the badge implementation from round 1.

The script builds baseline `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc` and the checkout into separate target directories. Each app runs with its own scratch HOME, control socket, and two invented projects. The script waits for the scratch window to observe 3, 120, then 0 open questions. The helper reads the appearance without changing it. It verifies the foreground scratch PID, resolves its uniquely named Dock item, and limits ScreenCaptureKit to that icon rectangle in one Dock-owned window. It stops without publishing pictures if the scratch window or icon cannot be identified.

The receiving manifest is `builds/docket-el0/evidence/manifest.json` in the main checkout. It lists `dock-badge-3`, `dock-badge-99-plus`, and `dock-badge-cleared`. It points to the expected files under `compare/<key>/{before,after}.png`; those files are not present yet. The Mac script writes its own manifest and adds `command-tab-3` only if both tight crops exist and the operator confirms that only the after crop shows the badge.

## Evidence and review

- The round 1 report records the failing-first runs for the label mapping and all-project background count. The round 2 replay, `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-platform -p docket-window --features docket-platform/window --locked dock_badge`, passed both tests.
- `python3 -B -m unittest discover -s scripts/mac` passed all 33 tests, including four capture manifest tests. A separate scratch run against `target/debug/docket` used `fixture`, `set_count`, and the real `docket question ls --json` to assert exactly `3`, `120`, and `0` open questions.
- Standards: No blocking findings against base `9d4c274f`. The new scripts are separate from the product and follow the scratch setup and cleanup used for the menu-bar capture. `docket check` returned `valid: true` with existing repo warnings.
- Spec: The three required Dock pairs have manifest rows. The Command-Tab check needs a person at the keyboard and produces no pair if the helper cannot identify the selected icon or the badge is not confirmed. `capture-notes.txt` distinguishes missing badge confirmation from an unobserved switcher.
- Risk: The scratch fixture and the rule that missing pictures do not publish a manifest have executable Linux coverage. The Swift helper and the OS's actual Dock or switcher geometry have not been compiled or exercised on macOS. Inspect all returned crops before publishing; reject any crop that shows another app or more than Docket's icon. A missing AX switcher target is not evidence that the badge is absent.

## Final gate

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-el0 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-el0 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh')
```

Both commands exited 0 with `check_gate docket-el0: ok` and `gates feat/docket-el0-dock-badge: ok`. Earlier runs passed at `f3500b7b` and `8624fa81`. I merged cached tips `671c40a0` and `3abd2c9b` without conflicts. I stopped `t48z` while it waited for a slot after the newer tip arrived, and the reboot interrupted `t4c3`. The post-reboot gate in `t4d7` passed at HEAD `b8f251f266cd8f76fe31237878355b5446494118` against base `3abd2c9bd2920d79f2aa452cbf8727119356c74b`. The second command reused that receipt. The merges did not change the capture scripts or badge code. Command terminals `t45d`, `t483`, `t48z`, `t4c3`, and `t4d7` have exited. No child agents or scratch windows ran here.

### Integration tip `5ee53984`

The merge was clean. With the new base, Clippy counted 103 lines in `Shell::new` against its limit of 100. Commit `26011a2b50baac8a1ef648bccedbed4fe2085231` moves registration to the window-launch closure immediately before `Shell::new`. The callback, native setter, and capture scripts are unchanged. The merged Needs you tab uses the same `all_counts()` sum as the badge. Focused Clippy and both badge tests passed before the full gate.

The full gate and receipt lookup above both exited 0 at HEAD `26011a2b50baac8a1ef648bccedbed4fe2085231` against base `5ee53984cd9ed73f99097125717a324c31678642`. The initial failed gate log is `gate-fail-5.log`. Gate terminals `t556` and `t55y` have exited.

## Try it

Run in a clean checkout of the proposed head on work_mac with existing Accessibility and Screen Recording access and a visible Dock:

```sh
python3 scripts/mac/capture-dock-badge.py
```

Add `--command-tab` if someone is at the keyboard. Follow the prompt for both revisions. The default output is `builds/docket-el0/evidence/` in the capture checkout. Inspect the three pairs for an unbadged baseline and for `3`, `99+`, then no badge after the change. Report any Command-Tab difference before adding another mechanism. Transfer only the reviewed icon crops and sanitized observations to the coordinator. Use the receiving manifest, not the Mac manifest's absolute paths. If the optional pair is accepted, add the `docket-el0/command-tab-3` row with the receiving paths.

There is no browser preview, seed database, walkthrough, or recording; the script seeds its own native fixture. The remaining step is the work_mac capture and review. No PNGs or native visual results were produced on Linux.
