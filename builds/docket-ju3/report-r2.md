# docket-ju3 · Notice

Built on `feat/docket-ju3-backlog-refusals`. Clean worktree. Gate exit 0. No push, PR, ticket close, live windows or scratch terminals.

Backlog now explains incomplete proposals above locked buttons. Clicking either lock requests the missing answers through the checkout’s coordinator route instead of writing an approval. Only confirmed delivery says “Coordinator notified”. The receipt distinguishes pending, unreachable and uncertain delivery. Use epic approval appears only for non-epics with an approved ancestor epic. Successful direct approval shows the Approved badge, ticket title and Undo. `park-unmarked` now skips epics with open or in-progress children at the start of that sweep.

## Try it

Open `evidence/before-658/notice.png` and `evidence/refused-658/notice.png` side by side. Compare the second alpha row. The buttons stay locked, the heading changes to “Not approved · Proposal incomplete” and the delivery result appears. The epic below has no Use epic approval. The beta receipt still offers Undo.

Reproduce in this worktree (native headless GPUI; no preview unit, owner, URL, database, browser walkthrough JSON, recording or video applies):

```sh
cd /home/rpmessner/dev/utils/docket-backlogrefusals
shots=$(mktemp -d)
DOCKET_WATCH_SHOTS="$shots" CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 cargo test -p docket-window --lib --locked backlog
ls "$shots"
```

The tests seed isolated Git repos and a recording hc stub. No real approvals or live sends. After coordinator installation, use Tickets → Backlog and click a locked approval only if you intend to request a proposal.

## Evidence

Relative to `/home/rpmessner/dev/utils/docket/builds/docket-ju3/`. Each folder also has the original 2× `window.png`; `notice.png` is the list crop at logical size. Eight parked rows across alpha and beta plus one successful approval. Fixture names and dates differ from the mockups; real rows sort oldest first.

| Change | Capture | Observation |
| --- | --- | --- |
| before-658 | `evidence/before-658/notice.png` | Reason wraps, both locks visible |
| before-1198 | `evidence/before-1198/notice.png` | Reason on one line |
| refused-658 | `evidence/refused-658/notice.png` | Use epic approval sent one request |
| refused-1198 | `evidence/refused-1198/notice.png` | Approve sent one request |

Affordance review: lock icons and text identify unavailable actions independently of colour. Status and next action are visible without hover; the refusal does not move the buttons. Initial plain success receipt was hard to distinguish; fixed with the approved badge, title and right-aligned Undo. Long text wraps without clipping. No remaining major affordance findings. GPUI list heights are 1523/1455 vs static 1486/1423; not a pixel-identical reproduction.

## For skills

`docket show ID --json` now includes `proposal_complete: true|false`. This checks proposal content and design-label agreement, not owner approval. No new verb. Other ticket JSON, including write receipts, remains unchanged.

## Review against 56ab4fdec0c7372bafa587dc414efdf20842f206

- Standards: the Backlog machine declares locked/request/delivery transitions and refusals. Tests check the Notify effect against TABLE. Fixed lint findings including explicit Arc cloning and split route resolution. No protected files changed.
- Spec: replaced an obsolete test expecting the unusable epic action. Headless tests cover approval, undo, inheritance, stale closure, both locks, deduplication across reload, unreachable delivery via Tab/Enter and two projects. Core checks cover all gap classes and the sweep with open, in-progress, parked and closed children. No open Critical or Important findings.
- Risk: prevented a stale locked click from entering a write path. Requests are scoped by checkout, ticket and current gaps; a late response cannot complete a replacement request. Parked routes cannot report false success. No new persistence, shared configuration or wire protocol. Public Rust `Wake` gains a variant. First gate exposed a CLI test equating show JSON to a write receipt; fixed the test to verify only show adds the field, then reran the gate.

## Verification and limits

10 focused Backlog tests passed. Final capture run passed and produced byte-identical full windows to the reviewed captures. `docket check` in the main checkout: valid, no errors, nine unrelated claimed/nothing-running warnings. `git diff --check` clean.

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exit 0. Full log: `/home/rpmessner/dev/utils/docket-backlogrefusals/.pi/gate-final.log`. Selected final output:

```text
test result: ok. 374 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 34.78s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (687 tests, 0 expectations)
Ran 10 tests in 0.262s
OK
```

Not verified: an installed desktop build, real coordinator delivery or owner data. Deduplication is window-local, not durable across restarts. No remaining build work; coordinator owns publication and close-out.

## Commits

- `638d10a0120d17598d9b977abb44902f8900d5e8` readiness, sweep and show JSON
- `59b949f919048df25b37440c7cdb71cf81bc32ca` window and notice routing
- `333fb80367311bd47f41e1ee370d01e199e776ed` show-only JSON contract test
