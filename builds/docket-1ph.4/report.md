# docket-1ph.4 — Phone inbox mockups

**Recommendation: Full-screen detail mockup.** Both options show the same grouped queue. At 40 columns, even the short example PR nearly fills the inline view once the queue is included. A separate detail view leaves room for URLs, the full head and longer review references. Keep the same row selected when Esc returns to the queue.

**Question draft:** When you open an item in Herdr on your phone, would you rather see the item on its own screen and use Esc to return (**Full-screen detail mockup**), or keep the list visible and expand the item below its row (**Inline detail mockup**)? Compare the queue at both widths, the partial list, the PR head, the owner-only message and the desktop-only design question. Loading, complete-empty, total failure and partial-with-nothing-confirmed are the same for both.

No existing phone inbox, so omit `before` for every change. Captures: `~/dev/utils/phoneinbox/.pi/design/docket-1ph.4/`. Local evidence and [design pack](evidence/design-pack.md): `~/dev/utils/docket/builds/docket-1ph.4/evidence/`. Coordinator-published `pr-assets` pin: `c9d788fe760901b2a062b7dd01224598a9c8ecb6`.

## Option and evidence mapping

**Full-screen detail mockup** — `queue`, `queue-wide`, `partial`, `pr-detail`, `owner-refusal`, `desktop-handoff`, in that order:

Image: https://github.com/rpmessner/docket/blob/c9d788fe760901b2a062b7dd01224598a9c8ecb6/docket-1ph.4/queue/full-screen.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c9d788fe760901b2a062b7dd01224598a9c8ecb6/docket-1ph.4/queue-wide/full-screen.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c9d788fe760901b2a062b7dd01224598a9c8ecb6/docket-1ph.4/partial/full-screen.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c9d788fe760901b2a062b7dd01224598a9c8ecb6/docket-1ph.4/pr-detail/full-screen.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c9d788fe760901b2a062b7dd01224598a9c8ecb6/docket-1ph.4/owner-refusal/full-screen.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c9d788fe760901b2a062b7dd01224598a9c8ecb6/docket-1ph.4/desktop-handoff/full-screen.png?raw=true

**Inline detail mockup** — same six change keys and order:

Image: https://github.com/rpmessner/docket/blob/c9d788fe760901b2a062b7dd01224598a9c8ecb6/docket-1ph.4/queue/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c9d788fe760901b2a062b7dd01224598a9c8ecb6/docket-1ph.4/queue-wide/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c9d788fe760901b2a062b7dd01224598a9c8ecb6/docket-1ph.4/partial/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c9d788fe760901b2a062b7dd01224598a9c8ecb6/docket-1ph.4/pr-detail/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c9d788fe760901b2a062b7dd01224598a9c8ecb6/docket-1ph.4/owner-refusal/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c9d788fe760901b2a062b7dd01224598a9c8ecb6/docket-1ph.4/desktop-handoff/inline.png?raw=true

**Shared evidence, not option-specific changes** — `loading`, `empty`, `error`, `partial-zero`, after both options:

Image: https://github.com/rpmessner/docket/blob/c9d788fe760901b2a062b7dd01224598a9c8ecb6/docket-1ph.4/loading/shared.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c9d788fe760901b2a062b7dd01224598a9c8ecb6/docket-1ph.4/empty/shared.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c9d788fe760901b2a062b7dd01224598a9c8ecb6/docket-1ph.4/error/shared.png?raw=true
Image: https://github.com/rpmessner/docket/blob/c9d788fe760901b2a062b7dd01224598a9c8ecb6/docket-1ph.4/partial-zero/shared.png?raw=true

## Evidence and gate

- Throwaway commit `a392f4a4d3ebdb996372fc503ac6730392cb12b8` contains only the Python renderer and private capture harness in `prototypes/`. No Docket/Herdr code, records or configuration changed. Nothing pushed from the build.
- `nice -n 19 python3 -B prototypes/capture_phone_inbox_prototype.py` exited 0 in `t4s4`: 16 distinct PNGs of Foot rendering ANSI in a private headless Sway session, 40×36 dark (464×888 px) and 60×36 light (684×888 px), using the same fictional projects in each pair. Image review caught blank captures caused by compositor title delivery preceding paint; capture now waits for rendered pixels. All 16 final PNGs were reviewed and passed `tesseract <png> stdout --psm 11` title and state-marker checks (and Refresh for all settled states). Both full-head lines were visually checked. Each PNG matches the main-checkout evidence copy and its blob in the published commit byte for byte.
- Scoped statechart: TLC checked 80 states and 1,815 steps; the compact chart, model sources, command and rules are in `evidence/`. This checks the modeled read-only flow, not the real owner boundary or terminal input.
- `git diff --check 40833877aa09603d4933ec455ff2bb578aa23583...HEAD` passed; main-checkout `docket check` had `valid: true`, zero errors and unrelated work-branch and unpublished-ticket warnings. No closeout gate for this design round, as confirmed by the coordinator.
- Scratch terminals `t4rw`, `t4ry`, `t4s1`, `t4s4`, `t4s6`, `t4s7`, `t4s9`, `t4sc` exited. No Pi test sessions or desktop scratch windows were opened.

## Review notes

- **Standards — Ready.** Against `40833877`: no critical or important findings. Prototype is marked throwaway, fixtures are isolated, and there is no installed command or live input state machine. The private Sway config is standalone and does not change shared config. Declined to judge production TUI architecture.
- **Spec — Ready for a pictured pick.** No critical or important findings in the mockup scope. Both use project and item identity, the three required groups, a distinct warning for incomplete reads, full PR details, and refusals with no editor or pick. Do not implement PR eligibility by copying desktop `Pull::waiting`: it includes Checking, Send back and Retry; the spec wants only an available Approve action under the current readable verdict and evidence. Declined to judge actual refresh, OSC 7501, compose safety, Unicode width, and selection retention because no runtime behavior was built.
- **Risk — Not triggered.** No production persistence, wire format, public API, shared config or concurrency changes. The fixture displays no private data and makes no service calls.

## What remains

The owner picks one layout before the implementation. The pictures also expose a discoverability question: on a known read-only session, show “Owner access required” as soon as the user opens an otherwise actionable detail, or wait until an attempted write? I recommend immediate copy with no dead Write button; this is not an implemented decision. Verify the real Herdr key-bar reach, short viewport and scroll/return behavior, and permission boundary in the later build. No phone-device claim is made by these captures.
