## What changed

- `docket new --picture REF` and `docket attach ID --picture REF` save an ordered `## Pictures` list before `## Notes`. Both accept repeatable references and reject invalid explicit references before saving. A visual bug without an attachment still files and prints its repair command on stderr.
- The Go approval card shows the first picture in a 252 × 140 px frame. The preview and count open the ordered viewer. A prose-only path gets an attachment hint; a visual bug with no picture asks for one. Approve and Keep in Backlog are unchanged.
- The project host serves local pictures to paired windows. The client never opens a host-relative path on its own machine. Only same-origin, commit-pinned PNG URLs are accepted in `pr-assets` mode. Local mode uses readable, git-ignored PNGs under the host checkout and never uploads them.

Tickets: docket-1ph.12
Design: docket-1ph.12 docket-q-f0fd27278cc8d041 f3d8741af2d94ae4c7929bf34b1e9032d86bfd51e6e8f71f4310bc3819214df7 Lead picture
Visual change: docket-1ph.12/one-picture: Show the attached defect picture and its viewer link.
Visual change: docket-1ph.12/several-pictures: Show the first defect picture and a link to all attachments.

## Try it

In a project with a visual bug waiting for Go, run `docket attach ID --picture REF` with the updated CLI. Use a pinned same-project URL in `pr-assets` mode or an ignored, checkout-relative PNG in local mode. Repeat `--picture` to add a second picture. Open the ticket under Review desk → Go approvals. Click the lead picture, then close the viewer and open it from the count. For several pictures, use the right arrow to see the second attachment. On a paired tab, repeat the check with no local copy of the PNG on the viewing machine.

This is a native desktop build. No browser preview, unit, URL, database seed, walkthrough or recording was left running. The private Sway captures below are the visual evidence.

## Evidence

Captured: f8e364126ac4675e58befc9342632ba623d49a88 5e9f9d2262bf45f5c68b88967abc85e53742768e

- `evidence/manifest.json` lists the before/after pairs and the prose-only and no-picture extras. Each pair uses the same fabricated Harbour Reports data: the 409 px dark sidebar in a 1198 px window on the left, the 658 px light window on the right.
- Native before and after ran in private headless Sway, terminals `t6pk` and `t6s7`. The after run opened the viewer from both controls at both widths and advanced to the second picture in the several-picture case. The named PNGs all read back as 1063 × 521. All scratch windows exited. No interactive test agents were started.
- Red: `cargo test --locked -p docket-cli --test write filing_pictures` first failed on unrecognized `--picture` (`t6mz`). The baseline CLI also had no `attach` command and gave no repair hint for a prose-only visual bug. The window tests failed on missing picture controls and missing guidance. The paired snapshot test failed to return PNG bytes (`t6np`).
- Green: `cargo test --locked -p docket-cli --test write filing_pictures` passed 4 tests; `cargo test --locked -p docket-cli --test remote far_defect_picture` passed 1; `cargo test --locked -p docket-window defect_pictures` passed 3. The final workspace gate reran these and the rest of the suite.

## Review notes

- Standards: Reviewed the diff against the brief's base. The new local fetch uses a `docket_fsm` table and reuses the picture queue; the paired gallery reuses its existing fetch table. Fixed the attach catalog coverage, missing second help example and fixture length lint. `scripts/guard-text.sh` initially reported `crates/docket-core/src/ticket_pictures.rs: unsafe code` for the two doc comments that said “unsafe path.” Reworded the comments to say which paths are rejected. No guard, lint baseline or protected file changed. No open Critical or Important findings.
- Spec: The one- and several-picture captures match the picked layout. Both openers work. The prose-only and empty cases use distinct hints and leave the approval rail in place. Fixed the frame's focus target to cover the full 252 × 140 px. Question evidence and pull request pictures were not redesigned. No open Critical or Important findings.
- Risk: The host requires the current attachment-list version and exact attachment membership before reading a ticket picture. The snapshot integration test got the PNG bytes, refused a file named only in prose and refused an attachment after removing its list entry. The paired UI fixture rendered those host bytes with neither PNG on the viewer's filesystem. The optional `image_version` field leaves older snapshots readable. Paired reads retain the existing 4,000,000-byte transport cap. No open Critical or Important findings.
- Not verified: A physical second machine was not used. `local_design_pictures = true` for an unlinked project depends on `docket-e7x.5`; it was not merged into this build. Ticket pictures call `evidence::Source::for_repo`, so they use that setting when it lands. No separate visibility lookup or setting was added.

## Follow-up for the skills repo

Suggested wording: “When filing a bug about how the product looks, set Visual change correctly. Capture the defect when possible and pass `--picture REF` in the order you want the reviewer to see the pictures. A path in prose is not an attachment. If a capture is not available yet, file the bug and use `docket attach ID --picture REF` later. Keep local evidence in the host checkout's git-ignored evidence and never upload it. In `pr-assets` mode, use a same-project URL pinned to a full commit. Preserve `## Pictures` when replacing a ticket body.” No skills files were edited.

## Final gate

`origin/main` remained at the brief's base and was already an ancestor. The branch is clean. No push, PR or merge was performed.

Commits:
- `449f61c8226254ad172ffec889c5724fd80b651b` Show defect pictures on Go approval cards
- `747519afe9ccbcacf14131b28b7d571077759621` Cover attach in the command and help catalog
- `e61379b4fbb4a5dd470efa2b6e75cf36d5248c06` Keep the attach route fixture within the lint limit
- `5e9f9d2262bf45f5c68b88967abc85e53742768e` Describe rejected attachment paths explicitly

From `~/dev/utils/docket`, terminal `t6s6` ran one recorded gate command on the final HEAD:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.12 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-1ph.12: ok
gates feat/docket-1ph.12-defect-pictures: ok
```

`gates.json` records exit 0 at `5e9f9d2262bf45f5c68b88967abc85e53742768e`. Earlier failures and their checks are recorded in `gate-fail-1.log` through `gate-fail-3.log`. The last `docket check --json` in the main checkout returned `valid: true`, 0 errors and 50 warnings. No ticket records changed in the build.
