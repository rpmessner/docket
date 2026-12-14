# docket-fow — Waiting on an owner trial

Branch `feat/docket-fow-waiting-on-trial`: `97c98e6` (core and CLI), `53fdb63` (window, tests and docs), `d999283404c968c4b5085fd10d72455217d4c2fd` (merged integration `4cd4dfc`). Not pushed. The pre-existing modified `tickets/docket-fow.md` and untracked `tickets/docket-akf.md` remain untouched here. Claimed docket-fow in the main checkout.

## What changed

A coordinator hands off the trial with `docket hold ID --waits-on owner --reason 'What to do. What to expect.'` The existing step is the only request. A live build still wins. Otherwise even an in-progress claim shows `waiting_on_you` with `hold.reason` in `ready --go --json`, not a stale claim. Plain ready and unclaimed exclude it. The Board counts the wait under Blocked and names who acts. Approved and the ticket reader show the instruction and the step controls. Your steps and the inline cards label the follow-up “Agent's next step”.

`stalled` reports a re-scope hold as `stalled` with the reason strictly after one hour, matching dispatch `go-state.py`. A live build, open question or step still takes precedence. Other targets don't age out. No hold is released by this check. Updated spec 33/33a/39, coordinator close-out and README.

## Evidence

- Scratch `demo-t93`, fake empty Herdr snapshot: before, both CLI and window reported `building`, Board showed Ready and “claimed, nothing running”. After, CLI and `ui state` returned `waiting_on_you` and the instruction; Board showed Ready 0. Full-size captures: `/tmp/docket-fow/before.png`, `/tmp/docket-fow/after.png`.
- Rendered GPUI captures: `/tmp/docket-fow/final/steps-final-trial-{go,ticket}-{658,1198}.png` and `/tmp/docket-fow/final/steps-final-list-{658,1198}.png`. Earlier Approved without inline controls: `/tmp/docket-fow/red/steps-final-trial-go-658.png`. Copy these to pr-assets at close-out. All data is made up. Both scratch windows closed; checked runtime directories. No Herdr terminals started.
- Red then green: fake clock at 60 minutes vs 60 minutes plus one second; scratch stalled JSON with backdated hold and blocked dependants; in-progress pickup with fake Herdr; rendered inline controls, selected text, Done from Approved and Cannot do from the reader. All eight focused step tests passed.

## Review against 9d4d3e0

- Standards: kept the existing ordered pickup projection and step/hold state machines, no new status or transition. Fixed overlong functions flagged by Clippy. No lint exceptions.
- Spec: fixed the in-progress fallback overriding the owner wait and the contradictory “Waiting on None” below a trial. Checked both widths and the full Board/reader capture. Sibling terminal kinds and the wider vocabulary pass are outside this ticket.
- Risk: found that resolving a step left the Board's repository snapshot stale until reload. Added a failing assertion, then updated the snapshot only for the matching ticket and hold timestamp after successful publication. No new disk or wire format or owner privilege. Existing `account` delegates to `account_at` for a consistent observation time.
- Verdict: ready. No open Critical or Important findings. Coordinator owns publication, ticket closure and any conversion of existing prose holds. No automatic migration: only the coordinator knows the expected trial result.

## Try it

Native desktop app. No browser unit, URL, database, walkthrough JSON or video. The isolated demo is already seeded at `/tmp/docket-fow/demo` with `demo-t93` and a fake `hc`. From this worktree run:

```sh
export D=$PWD/target/debug/docket
cd /tmp/docket-fow/demo
env PATH=/tmp/docket-fow/bin:/usr/bin XDG_CONFIG_HOME=/tmp/docket-fow/config "$D" ready --go --json
env PATH=/tmp/docket-fow/bin:/usr/bin XDG_CONFIG_HOME=/tmp/docket-fow/config XDG_STATE_HOME=/tmp/docket-fow/state XDG_RUNTIME_DIR=/tmp/docket-fow/run WAYLAND_DISPLAY=/run/user/1000/wayland-1 "$D" ui
```

Open Go → Approved. Look for “Open Filters and choose Saved. You should see your last search.” Open the ticket: the same action appears there, separate from what the agent does next. Choose Done or Cannot do with a reason. The request should disappear from Your steps. To repeat, in the scratch demo only, run `env PATH=/tmp/docket-fow/bin:/usr/bin XDG_CONFIG_HOME=/tmp/docket-fow/config HC_TERMINAL_ID=t42 "$D" hold demo-t93 --waits-on owner --reason 'Open Filters and choose Saved. You should see your last search.'`.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0 after integration. Full output `/tmp/docket-fow/gate.log`. Rust test summaries total 491 passed, 0 failed, 0 ignored including the repeated boundary check. Main checkout `docket check`: valid, no errors.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (493 tests, 0 expectations)
Ran 10 tests in 0.354s
OK
```
