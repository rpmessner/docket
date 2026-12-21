# docket-4kb.5 — Timeline design round

**Recommendation: History by day** if the goal is to see what changed today and why. All six of today's events fit at either width. Pick the idle chart if the goal remains finding unattended open tickets without a new projection. History by ticket makes a single decision easier to trace but shows fewer tickets at once.

## Design pack: UI and evidence

Folder: `~/dev/utils/docket-timeline2/.pi/design/docket-4kb.5/`. Changes in order: `timeline-658`, `timeline-1198`. Each pair below maps the same option to those two changes. Both local `today-<width>.png` files are references only, not options. I verified each of the six PNGs against the Git blob at the coordinator's pin.

### Idle chart, clearer (no new recording)

Open tickets, longest idle first. One cell per local day, with date-aligned marks and idle duration at right. Uses today's chart facts; no history of approvals or closes.

Image: https://github.com/rpmessner/docket/blob/6a7ff2b272ea88b9fdcf4994c9f8a139ecfa0178/docket-4kb.5/timeline-658/idle-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/6a7ff2b272ea88b9fdcf4994c9f8a139ecfa0178/docket-4kb.5/timeline-1198/idle-1198.png?raw=true

### History by day (new event projection)

Local day headers, counts and labelled Lucide icons, with notes and reasons under the ticket. Best for scanning today's work across tickets.

Image: https://github.com/rpmessner/docket/blob/6a7ff2b272ea88b9fdcf4994c9f8a139ecfa0178/docket-4kb.5/timeline-658/day-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/6a7ff2b272ea88b9fdcf4994c9f8a139ecfa0178/docket-4kb.5/timeline-1198/day-1198.png?raw=true

### History by ticket (new event projection)

Most recently updated tickets first. Each card groups its dates, events and notes beneath one ticket link.

Image: https://github.com/rpmessner/docket/blob/6a7ff2b272ea88b9fdcf4994c9f8a139ecfa0178/docket-4kb.5/timeline-658/ticket-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/6a7ff2b272ea88b9fdcf4994c9f8a139ecfa0178/docket-4kb.5/timeline-1198/ticket-1198.png?raw=true

## Data, state and flows

Data: skipped — no table or column changed. State: skipped — no state machine or transition changes. Flows: skipped — both data and state skipped. Mockups only, not a product implementation.

At `e8a700d4`, `crates/docket-core/src/ages.rs::triage_order` removes closed tickets. `crates/docket-window/src/timeline.rs::Timeline::layout` retains creation age, idle, last commit, last note and status-since offsets, not a sequence of events or note text. Neither history is a regrouping of those rows.

Both histories need the same proposed read model: project, ticket ID/title, local date, stable order within date, kind and optional note/reason. Include closed tickets. Project creation and close dates/reasons, dated note bodies, owner Go approvals, build starts and parking decisions from authoritative records or historical transitions where available. Distinguish actual starts from claims. Do not infer past approvals or starts from current status, or fabricate times for date-only records. Check retention and gaps before building: if a transition isn't recoverable, omit it or ask the owner about new recording separately. Group by local day or by ticket then latest activity. The prototype uses fictional events only.

UI states: populated views pictured. Existing idle empty/error copy: “No open tickets.” / “Timeline unavailable.” A history would need “No events in this period.” rather than an open-ticket count. Loading and partial states not introduced in this synchronous fixture. Preserve ticket opening, parking on eligible open tickets and current controls in a real build; hover, parking, zoom and the proposed histories' interactions are not acceptance-tested by pictures.

## Visual checks

Real GPUI `Shell::shot()` at 1×, offscreen only. Dec 2–15, 2026; 78 events, 30 child tickets across six epics, three closed, several long notes, `docket-dnc.37.17`, a 160-character title and 90-character epic. Inspected all eight whole windows at native size. No mid-glyph cuts, overlapping text or escaped content. Long titles use the native ellipsis. Heights chosen at complete row boundaries, not cropped.

Measured PNGs with ImageMagick RGB scan, red channel >128 inside the Timeline, excluding the outer 22 px for footer clearance (edge rules). Minimum side gutters 16 px. Clear rows before the 32 px footer at 658 / 1198: idle 19 / 19, day 18 / 20, ticket 23 / 20, baseline 6 / 6. Idle axis and cells start at x=276; day details start at x=146; ticket notes start at x=243.

UX critique: hierarchy/typography (minor) increased titles to base and section headings to large; composition (minor) top-aligned icons with multiline notes. Law of Common Region: a shared card encloses each ticket's history, not each event. Colour/density (important) fixed invisible idle tint with theme idle colour at 75% and added a matching legend. Labels and silhouettes distinguish event types. Affordance: accent IDs and ticket chevrons; no competing new buttons. No remaining visual blockers. Brand lens skipped: no mood.md, voice.md or tokens.md. No multi-step flow.

## Review against e8a700d4fa678c1c11b7b86f750b441e4fdb7342

- Standards: fixed disallowed Cell and file writer, split long render function, removed ignored test after first gate rejected it. Capture now follows the repo's opt-in environment pattern. No lint changes or suppressions. No open findings.
- Spec: resolved incorrect assumption about current history with t1fx. One chart plus two explicitly new projections as directed. No open mockup findings. Production behaviour is outside this round.
- Risk: test-only layout and fixture; no product persistence, shared config, wire, public API or concurrency changes. Normal Timeline tests passed. Do not merge either prototype commit.

## Verification and handoff

Throwaway commits `9a3232ba50901ba73b8e6ad739b5594b02eb43de`, `9f3837319efa36d2b95bc214293782faefe17126`. Clean worktree. No child sessions, scratch terminals or desktop windows. No push, PR or ticket close.

`DOCKET_TIMELINE_SHOTS=<fresh directory> cargo test -p docket-window --locked timeline_pictures`: 1 passed. Re-rendered all eight byte-identically after the test change. `git diff --check` clean. Main-checkout `docket check`: valid; unrelated claimed/nothing-running warnings for docket-4bo.13 and docket-4kb.6.

Final `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exit 0 (`.pi/design/gate-final.log`). Workspace tests passed; CLI test output includes missing evidence/recommendation warnings. Final excerpts:

```text
test result: ok. 462 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (812 tests, 0 expectations)
Ran 10 tests in 0.279s
OK
```

Next: coordinator presents the three pictured choices. Wait for owner selection before a separate real build.
