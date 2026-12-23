# docket-nwi.34: lapsed grants

## What changed

A ticket with unused grants moves to **Stalled** on the Board and List. The footer counts it. The project tab gains a Stalled mark, and the footer shows the project total below capacity. If the launcher recorded a refusal, the total has a second line with the reason.

Counts come from `Lapsed` journal lines since the project's last build start. Seeing the queue or continuing a turn does not reset the count. `docket slot launch-failed TICKET LAUNCH_ID --reason TEXT` records text only when docket accepts the failure. Calls without `--reason` still work. Slot release, requeue, and pause behavior did not change.

Commits: `5b8a4ab89dfc9b7bae387bd88e98c8e3d5c3b7f3`, `84752b108ca4ba5321ae30df9269bda8386824c1`, and the local `.41` merge `bb6eb475961909067239c8c7dd54cdcafaaa9b58`. The worktree is clean. Nothing was pushed.

## Evidence

Captured: 3357f7ebe29c6ac73166ee125180968cb61484cd bb6eb475961909067239c8c7dd54cdcafaaa9b58

`evidence/manifest.json` has all eight cropped pairs: Board, Stalled List, capacity, and project tabs at 1198 dark and 658 light. The dark capacity row includes the footer chip. Both revisions used the same made-up Harbor and Kiln fixtures in private headless Sway. Kiln stayed Building, and its footer had zero changed pixels at both widths. No scratch windows remain.

The base `docket stalled --json` returned `waiting_for_slot` for `harbor-01`. The merged build returned `stalled`, `Grant ran out unused · 3 times`, ticket and project counts of `3`, and `expected an unclaimed ticket.` as the refusal. Both returned `slot_waits: [{"ticket":"harbor-01","job":"new"}]`.

- Core red: `grants_that_lapsed_since_each_projects_last_start` saw 0 instead of 3. Green after replaying lapses and clearing only the project that started.
- CLI red: the two `grant_lapse_*` cases saw `waiting_for_slot` and `unknown option --reason`. Both passed on the merged head, along with the existing lapse, pause, and requeue test and `.41`'s `stalled_slot_waits_name_a_fix_round_without_listing_occupied_slots`.
- Window red: `grant_lapses_share_the_board_list_and_footer_stall` could not find the Stalled card reason. All seven `stalled_display` tests passed, including the healthy project control.
- `docket check` returned `valid: true`. It still reports existing checkout warnings.

## Try it

Run this on the build host. The script seeds a scratch journal and captures the native window without opening a window on your desktop.

```sh
python3 /tmp/nwi34.wO9n11/capture.py after /tmp/nwi34.wO9n11/docket-after-merge 1198 dark
python3 /tmp/nwi34.wO9n11/capture.py probe /tmp/nwi34.wO9n11/docket-after-merge 1198 dark | jq '{tickets, slot_waits, project_grant_lapses}'
```

Open `/tmp/nwi34.wO9n11/after-1198-board.png`. Look for the one stalled ticket, the Harbor tab mark, and the warning under capacity. Use `658 light` for the narrow capture. The CLI probe prints the same counts and refusal. This native Sway check has no browser preview, database, or walkthrough video.

## Review notes

- Standards: fixed the draft's oversized enum and untyped JSON assertions. The final workspace gate ran Clippy with warnings denied. No protected files or lint exceptions changed.
- Spec: the window preserves registered owner waits and handoffs. Checked the approved Board, Stalled List, footer count, capacity warning, and tab mark at both sizes. The warning stays in the existing footer and aligns with capacity.
- Risk: lapse counts do not participate in ranking. The old lapse integration, reason-less release test, and the accepted-and-refused release test cover journal behavior. The merge test confirms a stalled ticket can still report its waiting job kind. The collision model received only the new `reason: None` constructor field. Its scenarios and assertions did not change.
- No Critical or Important findings remain. No macOS window or skills-side launcher was tested.

## For publication

Add these entries to `launcher_fields` for the new optional JSON fields. Keep the existing `stalled.slot_waits[]` job-kind entry separate.

```json
"stalled": ["project_grant_lapses"],
"stalled.project_grant_lapses": ["count", "launch_failure_reason"],
"stalled.tickets[]": ["grant_lapses"],
"stalled.tickets[].grant_lapses": ["count", "launch_failure_reason"]
```

The caller change to pass `--reason` remains in the skills repo's scope. The cached `origin/main` moved again to `f8e364126ac4675e58befc9342632ba623d49a88` during the new gate. Per the merge round, I left the gated and captured head intact for publication.

## Final gates

`gates.json` records both exits as 0 at `bb6eb475961909067239c8c7dd54cdcafaaa9b58`, based on `3357f7ebe29c6ac73166ee125180968cb61484cd`. Ran from the main checkout in t6k6:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.34 --gate-timeout 7200 --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-nwi.34: ok
gates feat/docket-nwi.34-lapsed-grants: ok
```

The first gate terminal, t6j6, exited 143 when stopped at the coordinator's request for the `.41` merge. No interactive test sessions were started.
