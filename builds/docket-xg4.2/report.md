# Report: docket-xg4.2 (Scrolled content is hidden under fixed bars)

Status: complete. The build was continued in Claude Code after the pi session stopped when its model quota ran out.

Worktree `~/dev/utils/docket-scrollpad`, branch `fix/docket-xg4.2-scroll-padding`. Commits on top of d879aed5:
- `38d0c41f` fix(docket-xg4.2): add bottom scroll padding to evidence and message readers (from the pi build)
- `21f951b2` test(docket-xg4.2): explain document viewport bottom in scroll padding test

## Cause
I tested every scroll area that sits directly above a fixed bar by scrolling it to its maximum offset in a window input test. Each test used made-up data, real layout at scale 1, and both widths, 658 and 1198:

| Pane | Renderer | Bottom padding at base | Result at base |
|---|---|---|---|
| Ticket reader, above the approval footer | `drawer.rs` `details` | `pb_4`, present since docket-dnc.9 | clears the footer |
| Build document drawer (brief.md, loop.md, report.md), above the document dock | `details` again, through `Event::OpenDocument` | `pb_4` | clears the dock (about 20px) |
| Linked evidence document (any non-build path, for example `docs/spec.md`), above the document dock | `evidence.rs` `render_page` | none | last line 4px above the viewport edge |
| Inbox message reader, above Mark unread / Dismiss / Save | `view/messages/reader.rs` content stack | none | "Show less" 1px above the viewport edge |
| Remote (work_mac) ticket reader, above the approval bar | machines reader | already padded | clears the bar |

The two panes the ticket names already scroll their last line clear of the bar at the end of the scroll. The clipped lines in critique captures 10 and 11 were taken partway through a scroll, so the viewport edge cuts through a line under the bar. That is ordinary viewport clipping, and padding cannot remove it. F7's suggested fade and scrollbar thumb would address it, but they change the look, so I left them out of scope.

The actual missing padding was in two renderers: `render_page` and the message reader's content stack. Neither had a bottom inset, so their last line sat flush against the bar. `render_page` is shared by the document drawer's evidence view, the Decisions evidence preview and the step document preview, so one `.pb_4()` there fixes all three.

## What changed
- `crates/docket-window/src/evidence.rs`: `.pb_4()` on the `render_page` column. This is the same 16px the ticket reader's `details` already uses.
- `crates/docket-window/src/view/messages/reader.rs`: `.pb_4()` on the message content stack inside `message-reader`.
- `crates/docket-window/src/input_tests/scroll_padding.rs`: three tests, registered in `input_tests.rs`:
  - `reader_and_document_scroll_clear_fixed_bottom_bars` covers the ticket reader, the brief.md drawer and a linked evidence document at 658 and 1198.
  - `message_reader_scroll_clears_action_bar` covers 658 and 1198.
  - `remote_reader_scroll_clears_approval_bar` covers 1198.

  Each test asserts that the last line's bottom plus 16px fits inside the scroll viewport and that the viewport ends above the bar.

## Evidence
- Red at base: I reverted the two padding lines and kept the tests. `reader_and_document…` failed with `evidence 658/1198: last=567px vp_bot=571px dock_top=579px`, and `message_reader…` failed with `message 658/1198: last=553px show_less_bot=586px reader_bot=587px`. The ticket reader, brief.md and remote tests passed at base, which is the finding above.
- Green with the fix: 3 of 3 pass. Evidence now shows last=551px against vp_bot=571px.
- Captures come from `Request::Shot` with made-up data. I set `DOCKET_SCROLL_SHOTS` so the tests write them. Each folder has ticket, doc, evidence and message shots at 658 and 1198:
  - Before: `~/dev/utils/docket/builds/docket-xg4.2/shots/before/{ticket,doc,evidence,message}-{658,1198}.png`
  - After: `~/dev/utils/docket/builds/docket-xg4.2/shots/after/{ticket,doc,evidence,message}-{658,1198}.png`
  - The clearest pairs are `before/evidence-1198.png` against `after/evidence-1198.png`, and `before/message-658.png` against `after/message-658.png`. In the message pair, "Show less" now sits 16px above the action row instead of touching it.
  - `~/dev/utils/docket/builds/docket-xg4.2/captures/` holds the pi build's earlier copies of the same shots. `shots/` is the set regenerated at HEAD.

## Review notes
**Standards.** The change is two one-line additions that reuse the spacing token `details` already uses (`pb_4`). They add no new abstraction. The test uses the existing `Session` helpers and made-up data, with no personal data. `cargo fmt --check` is clean, and the gate covers clippy. One fix: the document-viewport arithmetic in the test (`origin.y + max.y + height`) looked wrong at first glance. The recorded scroll-container origin moves with the scroll offset, and I confirmed that from measured values. I added a comment saying so in `21f951b2`. No open findings.

**Spec.** The fix meets the ticket: the last line of every scroll area above a fixed bar scrolls fully clear of the bar, at both widths. I searched all 33 `overflow_y_scroll` sites. Apart from the five panes above, none sits above a fixed bar inside its pane: Go's `go_bar` is inside its scroll list, and the questions, pulls and steps lists end at the panel edge. Visual change: none beyond the inset.

**Risk.** Nothing touches persistence, wire formats, public APIs, shared config or concurrency.

**Unverified.** A message shown collapsed (not expanded) also gets the 16px inset under "Read full message", because the padding sits on the content stack in both states. I did not capture that state. It adds space between the message and its actions but no new element.

## Discovered work (not filed)
- F4's other half: the document drawer shows the Decisions tab bar with a stale active tab. That is visible in `shots/before/doc-1198.png` and is out of scope here.
- F7's overflow cue (scrollbar thumb or fade) for clipping partway through a scroll. This is a visual change, so it needs a mockup round.

## Final gate
Command, run from `~/dev/utils/docket` under the shared gate lock:
`python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.2 --gate "nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh"`

Output:
```
check_gate docket-xg4.2: ok
gates fix/docket-xg4.2-scroll-padding: ok
```
The record is at `~/dev/utils/docket/builds/docket-xg4.2/gates.json`: tip `21f951b274af54dcdc1cf6713f336e12e31a516b`, base `f7692f28`, exit 0. HEAD that passed: `21f951b274af54dcdc1cf6713f336e12e31a516b`.

No test terminals were started. There is nothing to kill, and no preview was started because the brief lists no browser checks.
