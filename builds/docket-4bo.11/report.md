# docket-4bo.11: far owner steps

Ready for coordinator verification. `feat/docket-4bo.11-far-steps` is clean at `d0ff412c5d9c813da5f9d0fdbc744210f2dfc87c`. Commits: `8eb3538` CLI, storage and wire examples; `8ab5b2c` window; `49554d2` merge of integration `0f1d835`; `d0ff412` review fixes and crash tests. No push or PR. Ticket in progress. No child agents, scratch terminals or desktop windows. No contact with work_mac.

The far Your steps tab uses the local input, copy and history controls. Done accepts an optional result. Cannot do requires a reason. Both use the existing reservation, receipt lookup and retirement protocol. The CLI rechecks the reviewed record under the step writer lock, publishes the outcome, then retires the matching owner hold. Both steps and questions show the confirmation time in the window’s local date/time format. Pull requests and Go remain read-only.

## Try it

1. Upgrade all readers on work_mac first: old strict readers may reject the new optional `remote_id` on completed steps. In the matching docket checkout run `cargo install --locked --path crates/docket-cli --no-default-features --force`. Use a disposable configured `repos` project in its main checkout, from a Herdr terminal. No far window is needed.
2. In that project, use `docket new 'Export trial'` and substitute its ID for `TICKET`. As owner run `docket go TICKET --owner`, then `docket hold TICKET --reason 'Check both pages' --waits-on owner`. Run `docket step create 'Check access' --then 'Publish report' --copy 'whoami'`. Note both IDs from `docket step list`.
3. Here, with the coordinator’s matching default-feature build, open `docket ui`, choose work_mac, the project and Your steps. Choose Add result on Check both pages. Type “Both pages look good.” Disconnect the link, not Herdr. Expect Draft kept here and no send button. Restart and reconnect. Check the draft, then Done & send. Confirm the formatted time and result in history. On work_mac check `docket step show STEP_ID` and `docket ready --go`: the owner hold should no longer block pickup.
4. On Check access, try Copy, then Cannot do. Enter “No access” and Send reason. Check history and `docket step show STEP_ID` for the reason. If the link drops mid-send, expect Sent, not confirmed. Retry refreshes; Send again is offered only after checked absence on an unchanged step. A failed notice is separate from the saved outcome.

Native GPUI: no web preview unit, owner, URL, database, walkthrough JSON, recording or video applies. The real owner trial, network timing and live notice delivery remain unverified by design.

## Evidence

- `cargo test --locked -p docket-cli --no-default-features --test remote`: `tests::overview_and_owner_actions ... ok`. Scratch Git checkout and isolated config. Both operations, optional result, blank reason, duplicate, changed payload, stale version, lookup, retire and late request, hold removal. Crash tests restore reservation and record states on disk and restart the CLI, not a process kill. A valid reservation before publication stays pending, as does a published step with the matching hold still present. After retirement, exact post-image and request ID recover confirmation with unknown notice delivery.
- `DOCKET_MACHINE_SHOTS=/tmp/docket11-final cargo test --locked -p docket-window --lib machines::`: 8 passed. Rendered fixture tests save and reopen drafts and requests, check the serialized retry, compare changed steps, and exercise an older snapshot. `herdr::tests::far_client_enumerates_only_three_verbs ... ok` in the gate. No live transport.
- Captures: `/tmp/docket11-final/{658,1198}-step-{draft,sent,unconfirmed,confirmed,refused,changed}.png`. Question equivalents omit `step-`. Inspected the step montage `/tmp/docket11-grid.png` and final question and step confirmations `/tmp/docket11-times.png` (fixture 15:00:03Z displayed as 2026-12-14 10:00 here).
- `docket check` in the main checkout: valid, no errors. `git diff --check` clean.

## Standards

Reviewed in-session against `b7c4fcc7fb5684e7d854cc3fe94c9cbf4dc190e4` before integration, then checked the merged diff. Fixed overlong tests and restored editor reuse before cloning reviewed cards. The existing action table now covers Cancel, with all 88 pairs checked. No lint or protected-file changes. No open findings.

## Spec

Fixed an important click failure caught at 658: the remote pane does not initialize Local’s selection origin. Far step sends now use the same click path as far answers. Fixed clipped reason input and retained drafts when a cancel cannot be saved. The missing version map means update required, not empty. No open implementation findings. Live trial deferred to owner.

## Risk

Important recovery gap fixed: matching history ID and hash alone could have confirmed a hold step after publication but before hold removal. `Steps::remote_outcome` now requires the matching hold to be gone. Scratch CLI proof above exercises both sides of this boundary. A crash without provable completion may stay pending indefinitely; do not replay automatically. Older strict checkout readers need upgrading. No changes to approval policy or question transitions. External hook parity and sibling work were not evaluated.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0 at `d0ff412`. Full log `/tmp/docket11-gate.log`. Selected output:

```text
test tests::overview_and_owner_actions ... ok
test herdr::tests::far_client_enumerates_only_three_verbs ... ok
test input_tests::machines::far_answers ... ok
test input_tests::machines::far_steps ... ok
test machines::action::tests::only_owner_clicks_send_and_retry_needs_a_checked_absence ... ok
test result: ok. 307 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 18.24s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (512 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.280s

OK
```
