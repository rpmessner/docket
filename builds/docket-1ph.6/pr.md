## Summary

Tickets: docket-1ph.6

Approve a pull request from the phone inbox for exactly the head shown, behind the owner check. Merged with docket-1ph.5's inbox writes: one state machine, keys per item kind (`a` on a pull opens the approval review; only capital `A` approves).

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

## Try it

Terminal only, no preview. Same fake-forge steps as round 1:
```
DOCKET_PHONE_APPROVE_KEEP=/tmp/phone-approve-note nice -n 19 cargo test -p docket-cli --bin docket approving_a_saves
```
then run `docket pull show URL --json` with the fixture's env from the note file. Expect head `aaaa…`, `approved: true`, `reason: "owner_approved"`.

## Evidence

- `cargo test -p docket-cli inbox`: 32 unit tests (1ph.5 scenarios and my approve tests). The PTY test passes.
- Fake forge, head A to B, rerun on the merged code through `Job`/`execute_with`:
  - Approve A: `Store::check(A)` is `OwnerApproved`, B is `Stale`.
  - Advance to B before confirm: `Done::Moved`, banner exactly "Pull request changed. Nothing approved. Review the new head.", no receipt for A or B, and B on redraw.
  - Capital `A` is the only confirm: `s`, `a`, Enter and a repeated `A` during Saving send nothing.
  - Owner lost at `a` or at `A`: refused, no job.
  - A refresh during Review that changes only readiness: the "details changed" text, not "head moved".
- Round-1 evidence for the real binary still applies: `docket pull show` reported A and `owner_approved`, and the real merge-approval check accepted pin A and refused pin B. Nothing there changed.
- `verify-merge`: unit tests OK; `verify-merge.py` exit 0, 441 file sets, 137 command checks, 0 discrepancies, on the merged tree.
- Gate: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.6 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `gates feat/docket-1ph.6-phone-approve: ok` at the HEAD below.

## Merge Danger

**Door:** two-way

**Blast Radius:** approvals

Approve feeds merges. The phone never merges; it approves only through the shared `owner_ops` Approval with a live recheck at the displayed head, and refuses a moved head without writing a receipt. verify-merge found 0 discrepancies. `Approval::live()` is new in docket-core; the window keeps its existing path.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
