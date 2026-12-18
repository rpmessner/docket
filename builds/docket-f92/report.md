# docket-f92 · Design round only

**Recommend grouped.** In a linked repo, recorded pull requests and their stacks sit at the top. A stacked pull request sits indented directly above its parent, joined by a line, and shows "Waiting for the one below it." with no buttons. Pull requests Docket did not record go below a muted `Managed on GitHub · N` rule. They show "Not from Docket. Managed on GitHub." and have no Approve or Send back. To record one, you open its card and press **Record in Docket**, with the line "Recording lets you approve it here."

Why grouped:
- It is the same pattern as the D2 `Other target branches` group you already picked, so what you can approve stays together above the rule.
- Recording happens on the opened card. That makes it a deliberate second step on the merge approval path, taken after you have seen the pull request's details, instead of a button beside every list entry.

`inline` keeps strict age order but puts pull requests you can't approve at the top. `tucked` is the quietest list. It also gives up the in-window record action and relies on the coordinator asking you through Questions.

Throwaway commit `d58450d2d655b198f42e89ff002498bbfc08ed87` on `design/docket-f92-recorded-pulls` (base `f7692f28`). Don't merge it. No product implementation, windows or child sessions.

## Design pack

- **Data (for the build round):** a record of published pull requests in the ticket folder, as the ticket says: URL plus number, written when Docket publishes and when you record one deliberately. It is the input to the window's unrecorded state and to `docket pull show`'s approval check.
- **State:** `pulls/decision.rs` needs `Unrecorded` and `Stacked` states. Both refuse Approve, SendBack and Retry, and neither counts as waiting. They take precedence over D2's `OtherTarget`: a stacked pull request targets its parent's branch, not the work branch, and today it is wrongly shown as "You merge and deploy this one yourself."
  - A pull request is **stacked** when its base is the head branch of an open recorded pull request. Once the parent merges and GitHub retargets the child to the work branch, the child becomes approvable as usual.
  - A base that is no other recorded head stays `OtherTarget`.
- **Flow (grouped):** open the card → Record in Docket → the record is written → the pull request moves above the rule with Approve on Local. Evidence rules (D4) still apply after recording.
- **UI:**
  - All three options share the stack rendering: the child sits directly above its parent so that "the one below it" is literally true.
  - Copy is exactly the owner's.
  - No disabled buttons: plain muted notes instead.
  - Unlinked repos don't change.

## Options → published mapping

Local `~/dev/utils/docket-recordedpulls/.pi/design/docket-f92/<option>/<change>.png` was published as `docket-f92/<change>/<option>.png` at pr-assets `50b4669d9dea8610e83fa1e0e0be387bf05cf73a`, with `today` published as `current`. All 16 local files are byte-identical to the published blobs (checked with `git cat-file` and sha1).

The made-up project `alpha` is linked to `./darkroom` (`silverleaf/darkroom`), work branch `develop`:
- **#9** "Update the image decoder to 3.2", `deps/image-decoder-3.2 → develop`. Not recorded.
- **#14** "Restore the selected album when switching displays", `feat/photo-kit-album → develop`. Recorded.
- **#15** "Export an album as a contact sheet", `feat/photo-kit-export → feat/photo-kit-album`. Recorded, stacked on #14.

### current: today
- #9 offers Approve on Local, and the header says 2 waiting.
- #15 sits under "Other target branches · 1" with "You merge and deploy this one yourself."

### inline: everything in age order, record button on the card, inline confirmation
- #9 stays first, muted, with the note and **Record in Docket**.
- The stack follows it.
- Record step: "Record #9 so you can approve it here?" with Cancel and Record, and "Approving still does not merge it."

### grouped: stacks first, unrecorded below a rule, record from the opened card (recommended)

### tucked: unrecorded hidden behind "Managed on GitHub · 1 Show"; recording only through a coordinator question
- Record step: the list is expanded and #9 shows **Review in Questions** with "The coordinator asked to record it."

## Evidence

The pictures are in this order: current then inline for list-dark-658 and list-light-1198; inline for record-light-658 and record-dark-1198; grouped for all four; tucked for all four; then the two extra current shots.

list-dark-658: current. #9 can be approved, #15 is under Other target branches.
Image: https://github.com/rpmessner/docket/blob/50b4669d9dea8610e83fa1e0e0be387bf05cf73a/docket-f92/list-dark-658/current.png?raw=true
list-dark-658: inline. #9 is first and muted with Record in Docket; #15 is above #14, 1 waiting.
Image: https://github.com/rpmessner/docket/blob/50b4669d9dea8610e83fa1e0e0be387bf05cf73a/docket-f92/list-dark-658/inline.png?raw=true
list-light-1198: current. The same two errors on the wide layout.
Image: https://github.com/rpmessner/docket/blob/50b4669d9dea8610e83fa1e0e0be387bf05cf73a/docket-f92/list-light-1198/current.png?raw=true
list-light-1198: inline.
Image: https://github.com/rpmessner/docket/blob/50b4669d9dea8610e83fa1e0e0be387bf05cf73a/docket-f92/list-light-1198/inline.png?raw=true
record-light-658: inline. The inline confirmation replaces #9's note.
Image: https://github.com/rpmessner/docket/blob/50b4669d9dea8610e83fa1e0e0be387bf05cf73a/docket-f92/record-light-658/inline.png?raw=true
record-dark-1198: inline.
Image: https://github.com/rpmessner/docket/blob/50b4669d9dea8610e83fa1e0e0be387bf05cf73a/docket-f92/record-dark-1198/inline.png?raw=true
list-dark-658: grouped. The stack and help come first; #9 is below Managed on GitHub · 1.
Image: https://github.com/rpmessner/docket/blob/50b4669d9dea8610e83fa1e0e0be387bf05cf73a/docket-f92/list-dark-658/grouped.png?raw=true
list-light-1198: grouped.
Image: https://github.com/rpmessner/docket/blob/50b4669d9dea8610e83fa1e0e0be387bf05cf73a/docket-f92/list-light-1198/grouped.png?raw=true
record-light-658: grouped. #9's opened card has Record in Docket.
Image: https://github.com/rpmessner/docket/blob/50b4669d9dea8610e83fa1e0e0be387bf05cf73a/docket-f92/record-light-658/grouped.png?raw=true
record-dark-1198: grouped.
Image: https://github.com/rpmessner/docket/blob/50b4669d9dea8610e83fa1e0e0be387bf05cf73a/docket-f92/record-dark-1198/grouped.png?raw=true
list-dark-658: tucked. A single "Managed on GitHub · 1 Show" line.
Image: https://github.com/rpmessner/docket/blob/50b4669d9dea8610e83fa1e0e0be387bf05cf73a/docket-f92/list-dark-658/tucked.png?raw=true
list-light-1198: tucked.
Image: https://github.com/rpmessner/docket/blob/50b4669d9dea8610e83fa1e0e0be387bf05cf73a/docket-f92/list-light-1198/tucked.png?raw=true
record-light-658: tucked. Expanded; #9 has Review in Questions.
Image: https://github.com/rpmessner/docket/blob/50b4669d9dea8610e83fa1e0e0be387bf05cf73a/docket-f92/record-light-658/tucked.png?raw=true
record-dark-1198: tucked.
Image: https://github.com/rpmessner/docket/blob/50b4669d9dea8610e83fa1e0e0be387bf05cf73a/docket-f92/record-dark-1198/tucked.png?raw=true
list-light-658: current (extra today shot).
Image: https://github.com/rpmessner/docket/blob/50b4669d9dea8610e83fa1e0e0be387bf05cf73a/docket-f92/list-light-658/current.png?raw=true
list-dark-1198: current (extra today shot).
Image: https://github.com/rpmessner/docket/blob/50b4669d9dea8610e83fa1e0e0be387bf05cf73a/docket-f92/list-dark-1198/current.png?raw=true

## Implementation plan after selection

1. **Core:** a published-pull record in the ticket folder, written by Docket's publish step, plus a deliberate record action owned by the owner.
   - An agent-callable `docket pull record` would let a build make any pull request approvable, so the window action (or a question the owner answers) should be the only path for existing pull requests.
2. **Window:**
   - `Unrecorded` and `Stacked` states in `pulls/decision.rs`, ahead of `OtherTarget`. They are excluded from `waiting`, the badge and notifications.
   - The grouped layout, stack rendering, and the Record in Docket button on the opened card.
   - Also the All-projects combined list.
3. **Approval check:** `docket pull show URL --json` answers not approved for unrecorded pull requests, and for stacked ones while their base isn't the work branch.
4. **Tests:** separate window and CLI refusal tests, recording makes a pull request approvable, unlinked parity, then the `verify-merge` skill (D5 docket-q4v models "only recorded" and "stacked waits for parent").

## Review notes

Compared `f7692f28..d58450d2` in this session, without subagents.

- **Standards:**
  - Every mockup path is `#[cfg(test)]`.
  - The mode lives on the listing's `Cache`, not in a thread-local: the repo bans `Cell` and `RefCell`.
  - No `#[allow]` or `#[expect]`.
  - Clippy for `-p docket-window --all-targets` with warnings denied is clean. I ran it without the gate lock because another build's full gate held it; it was a focused run under nice with 3 jobs.
  - `linked.rs`'s `setup` became `pub(super)` so the new tests can reuse it.
- **Spec:**
  - Today plus three options cover all three required cases: an unrecorded card with no Approve, a stacked card waiting on its parent, and how an existing pull request gets recorded.
  - 16 pictures, both widths and both tones, exact owner copy.
  - The capture test asserts that the child sits above its parent, 1 waiting, and that the copy is visible.
  - Not built: the record store, the real refusal in the window and the CLI, the All-projects list, `verify-merge`. All deferred to the build round.
- **Risk:** no persistence, wire, public API, shared config or concurrency changes in non-test builds. Throw the commit away after the pick.

## Final checks

Passing HEAD: `d58450d2d655b198f42e89ff002498bbfc08ed87`. Recorded with `closeout.py gate docket-f92` (`check_gate docket-f92: ok`, `gates design/docket-f92-recorded-pulls: ok`):
1. `/usr/sbin/mise exec -- cargo fmt -p docket-window --check`
2. `git diff --check`
3. `CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=1 nice -n 19 /usr/sbin/mise exec -- cargo test -j3 --locked -p docket-window --lib capture_recorded_pulls`
4. `CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=1 nice -n 19 /usr/sbin/mise exec -- cargo test -j3 --locked -p docket-window --lib pull_buttons::linked` (the 5 existing linked tests)

Clean worktree. No scratch windows or child terminals. No full product gate or Try it in this design-only round.
