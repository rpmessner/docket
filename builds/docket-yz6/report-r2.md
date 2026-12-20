# docket-yz6: Ticket mark

## Summary

- An unreadable hold blocks only its ticket. Board shows `Held · state unknown` and `Hold unreadable`. The reader says `Update docket to read it.` and does not show the approval footer or `No blockers`.
- `ready --go` reports the affected pickup as held. `--unclaimed` and capacity grants exclude it. Capacity still counts a live build that Herdr reports independently. `stalled` reports the unreadable hold in JSON and text without calling it stalled. Reads and cleanup leave the file untouched.
- Questions shows a per-record warning above the readable questions. The unreadable file has no answer controls. The strict question list still refuses partial data; the window does not use a partial list as pull, design, or research approval evidence. Go marks, owner approvals, merge receipts, and step record parsing are unchanged.

## Evidence

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc 11ed7e6050b1ac2cb94e4e696724baeeaef46643

- `evidence/manifest.json` lists all six before/after pairs in `evidence/compare/`. Captured the native window at 1198×800 and 658×800 in private headless Sway. Before, the hold breaks both panes and prevents opening the reader. The Questions pair uses a separate fixture with one unreadable question.
- Red: the focused core test failed at `Repository::load` on `unknown field future_field`. On the integration-tip binary, `ready --go --json`, `ready --go --unclaimed --json`, `capacity --json`, and `stalled --json` all exited 2 with no rows. After isolating the record read, the CLI test still failed with `unclaimed` instead of `held`. The two rendered tests initially failed on the missing Board mark and Questions warning.
- Green: `cargo test -p docket-core --locked --test slot_holds --test questions` passed 14 tests. `cargo test -p docket-cli --no-default-features --locked --test stalled unreadable_hold_blocks_only_its_ticket_without_hiding_a_live_build` passed, including an existing grant, the unaffected ticket, and the held ticket's independently running build. `cargo test -p docket-window --locked input_tests::unreadable_records` passed at both widths. `cargo test -p docket-core --locked --test go` passed all 31 tests.
- The `verify-merge.py` run against the local Claude hooks and Pi guard passed: 0 discrepancies across 441 file sets, 137 command checks, and the linked and records-only models. `docket check --json` in the ticket checkout returned `valid: true`, no errors, and five existing warnings. `git diff 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc...HEAD --check` passed.

## Review notes

- **Standards:** No open findings. The store still decodes and validates records strictly. The repository snapshot distinguishes a bad hold from no hold. The Board and reader share the warning style. No state-machine transitions or lint exceptions were added.
- **Spec:** No open findings in the approved scope. The first gate exposed a test that expected a corrupt hold to reject the entire project. The replacement assertion keeps the original protection: a file cannot grant itself `clearable`, and the ticket stays held. The next gate flagged the test's length; splitting it fixed Clippy without changing product code.
- **Risk:** No open findings. The safety fact is that unreadable evidence cannot make a ticket startable or approve anything. The CLI regression proves the held pickup cannot reuse an outstanding grant, still counts independently running work, and preserves the exact hold bytes. The question-store regression refuses a new pull approval and a reply to the bad record, while a readable ordinary question still accepts a reply. The existing merge verifier passed. No live GitHub merge was attempted.
- **Rendered UX:** The Board mark sits on the affected card, the reader places recovery text below its title, and Questions puts the warning below its heading. That proximity matches the approved pictures. No clipping at either width, no update-button affordance, and the question's existing `Accept` and answer controls fit below the warning. Integration-tip chrome (`Pairing` instead of `+`) and generated question IDs differ from the mockups. Native captures cover the dark theme on Linux, not other themes or macOS rendering.

## Open list

- An unreadable step record: outside this build, for the coordinator to file.

## Final gate

From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-yz6 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Output: `check_gate docket-yz6: ok` and `gates feat/docket-yz6-unreadable-hold: ok`. `gates.json` records exit 0 for `11ed7e6050b1ac2cb94e4e696724baeeaef46643` against `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc`, the cached integration tip. The earlier two gate failures were the outdated test assertion and its Clippy length warning, respectively.

Commits: `9f41f36e8902e96ec805bcfea94a1751d200ce0c`, `9ff5eae23f82665251232b0b52a31905e30e8c39`, `11ed7e6050b1ac2cb94e4e696724baeeaef46643`. Worktree clean. No push, PR, or merge.

## Try it

From `~/dev/utils/holdmark`, run `python3 .pi/yz6/capture.py after target/debug/docket`. The script seeds two scratch Git repos and runs the native window on private Wayland. Check the resulting `after.png` files: `tour-1.1` is marked in Blocked, its reader displays the update hint, and the separate Questions case keeps the readable route question answerable. The six captures succeeded. The native app has no devserve unit, URL, database, browser walkthrough JSON, or video; the brief specifies no browser checks.

No scratch window remains. All scratch command terminals exited: `t3rj`, `t3rn`, `t3rv`, `t3s0`, `t3sb`, `t3sh`, `t3sn`, `t3sq`, `t3sx`, `t3t0`, `t3t4`, `t3t6`, `t3td`, `t3tq`, `t3tv`. No child agents were started.
