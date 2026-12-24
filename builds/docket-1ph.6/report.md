# docket-1ph.6 report: phone Approve at the exact head shown

Passing HEAD: `2f67554d20e909395f7f714ee417a1dc5057241b` on `feat/docket-1ph.6-phone-approve` (4 commits on base `dff287d4`). Not pushed.

## What changed

- `docket inbox` gains Approve for pull requests, through the shared operation (`owner_ops::pull::Approval`), not a new writer.
  - Detail shows project, title, URL, review references and the full head (existing).
  - **`a`** (lowercase) opens a Review screen; **`A`** (capital) is the only confirm. Enter is never a confirm, so a compose submission (paste then Enter) cannot approve. Bracketed paste is consumed, so pasted `A` does nothing. Keys that arrive in the same read as the one opening Review are dropped.
  - Review and Saving join the inbox state machine (`Detail + Prepare => Review`, `Review + Confirm => Saving`, `Saving + Saved/Refused => Queue`). Confirm, Prepare, Open, Back and Refresh are all refused during Saving.
  - The owner boundary (`docket_platform::owner_boundary::check`, docket-1ph.2) is checked on open, on `a`, on `A`, and again inside the save. Unproved means "Owner access required", no Review, no write.
  - The save pins a clone of the displayed pull (checkout, URL, full head, review inputs) and calls `Approval::reviewed(..).live().publish(..)` once on a background thread. It rereads the live pull under the existing checkout and per-pull locks.
  - A moved head gives exactly "Pull request changed. Nothing approved. Review the new head." and the redraw shows the new head. A changed input with the same head says "Pull request details changed. Nothing approved. Review it again." Any other refusal says "Nothing approved. <reason>". A saved approval shows "Approved for this head", plus "Notice not delivered: <reason>" if the coordinator notice failed. The receipt is never retried.
  - A refresh that lands during Review and changes the pull drops the review to the queue with the same wording.
- Core (`docket-core`, `owner_ops/pull.rs`): new `Approval::live()` makes the recheck always read the live pull, even in an unmarked project (the window keeps its shortcut, so window behaviour is unchanged). The "changed" refusal is now a typed marker with the same text, and `ApprovalError::moved()` reads it.
- `data/pulls.rs`: `Details` keeps the listing metadata, readiness state and evidence kind, and compares by the pinned review inputs. `read_with` takes a search path so tests can use a fake forge.
- Help text for `docket inbox` no longer says "read-only".

Shared lines I touched that docket-1ph.5 is likely editing: the inbox FSM table, `View` (new fields and `apply`), `Effect::Bind`, `detail()`'s trailing "Owner access required" block and its signature, the `terminal.rs` key match (`a`, `A`), `catalog.rs` inbox help text, and the `inbox_pty.py` test list. New code lives in `inbox/approve.rs` and `inbox/approve/tests.rs`. Expect a merge round: both builds want `a`/`A`-style Prepare and Confirm events.

## Evidence

- `cargo test -p docket-cli inbox`: 17 unit tests plus the PTY test. Fake forge, head A to B:
  - Approve A: `Store::check(A)` is `OwnerApproved`, B is `Stale`.
  - Advance to B before confirm: `Outcome::Moved`, exact refusal text, no receipt for A or B, and the redraw reads B.
  - Closed pull: refused as moved. Unreadable listing: a plain refusal that does not say "changed".
  - Unproved owner: refused, no receipt. A second save for the same head: refused, one receipt.
  - View transitions: Enter in Review does nothing, one save only, Back cancels, owner lost at `a` or `A` writes nothing, refresh invalidation, Esc/compose keys.
  - PTY on the real binary (boundary unproved): `a` gives "Owner access required. Nothing approved.", `A` and a pasted `A` plus Enter do nothing, and no receipt file exists.
- Real binary against the kept fixture after the phone-path save at A:
  `docket pull show URL --json` returned `{"head":"aaaa…","approved":true,"reason":"owner_approved"}`.
  The real `merge-approval.py` `require_approval` accepted pin A and refused pin B ("Wrong head pin"). No merge was run.
- `verify-merge`: unit tests OK; `verify-merge.py` exit 0, 441 file sets, 137 command checks, 0 discrepancies. (Run before the last two small commits, which touch only the inbox text and a marker-detection line, nothing in the verdict.)
- Gate: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.6 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `gates feat/docket-1ph.6-phone-approve: ok` at HEAD above. The first two runs caught the forge host-string test and the "erased error" text guard; both fixed.

## Try it (no preview or browser; terminal only)

No devserve app and no walkthrough: the change is terminal-only and the owner boundary can't be proved in a scratch setup, so the proved path is tested with a fake forge through a stub owner.

```
cd ~/dev/utils/docket-worktrees/docket-1ph.6-phone-approve
DOCKET_PHONE_APPROVE_KEEP=/tmp/phone-approve-note nice -n 19 cargo test -p docket-cli --bin docket approving_a_saves
cat /tmp/phone-approve-note        # fixture dir, then its PATH
# F=<fixture dir>; then:
env -i HOME=$F XDG_CONFIG_HOME=$F/config XDG_DATA_HOME=$F PATH=$F/bin:/usr/bin:/bin \
  ~/dev/utils/docket-worktrees/docket-1ph.6-phone-approve/target/debug/docket pull show https://github.com/example/atlas/pull/42 --json
```
Expect head `aaaa…`, `approved: true`, `reason: "owner_approved"`. On a real owner-only host you would run `docket inbox`, open the pull, press `a`, read the head, then press capital `A`.

## Review notes

- **Standards:** clippy (pedantic, deny) and fmt clean; no wildcard enum arms; tests avoid `fs::write`; host strings only under `tests.rs`; no `dyn Error` in source. Fixed: three gate catches above.
- **Spec (decision 5 and table):** Details, separate confirmation, never-default, live recheck passing only the displayed head, no silent switch, no retry, receipt-only meaning, carries untouched, exact refusal text, `Review`/`Saving` rows and "ignore input during save". Met.
- **Risk:** the window path is unchanged (`live` defaults off; recheck text identical). The merge verdict, receipt format and carries are not edited, and `verify-merge` passes. Remaining and accepted: (1) a GitHub push after the last live read yields a receipt for the old head only (spec-documented); (2) the "moved" wording is also used when the live recheck sees a body or design change; (3) the coordinator notice picks a ticket only when the branch or `Tickets:` line names exactly one, which is simpler than the window's hint, so a multi-ticket pull sends the repo-level notice; (4) Ctrl+C during Saving exits and may leave the notice unsent (the receipt write is atomic); (5) Linux-only boundary: elsewhere Approve stays refused.
- **Unverified:** the proved-owner path on a real owner-only deployment and a phone walkthrough (needs owner setup); only the stub-owner and fake-forge paths ran.

## Remaining

Nothing in scope. Owner acceptance after a phone walkthrough on the real setup is the ticket's last step.
