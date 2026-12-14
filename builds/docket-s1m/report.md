# docket-s1m — One ask per owner action

`fix/docket-s1m-hold-points-at-ask` in `/home/rpmessner/dev/utils/docket-holdask`. HEAD `c4a5e1637a8ce823455e8ee296cd555285c427fd`. Commits `f572f10` core/CLI, `e4aa3ed` window/docs, `16e46ae` merged origin/feat/docket-dnc.37.3-split-desk (`0f1d835`), `9178c62` offline and completion handling, `c4a5e16` strengthened rendered test. Not pushed. Pre-existing untracked tickets/docket-s1m.md untouched here. Claimed in main; coordinator owns closure and publication.

`--waits-on owner` exits 2 naming an existing open question or step. Without one it still creates a step, but refuses notes starting with waits, waiting, blocked or pending. Help, README, coordinator guide and spec 33/33a/39 explain the instruction and `step create --copy` alternative. Targeting an open question or step in a configured repo records a wait without adding an action. A running build still wins. Answer, Done, Cannot do or withdrawal ends the linked hold on confirmed refresh, not Go.

## JSON for skills

- `hold`, `hold --list --json` and `ready --go --json` (nested `hold`) keep `reason` as the coordinator note. `waits_on` also accepts the exact question or step ID. For a resolved link, `ask_text` is the question title or step instruction. Example subset: `{"pickup":"waiting_on_you","hold":{"waits_on":"app-s-0123456789abcdef","reason":"Waiting for hardware","ask_text":"Connect display"}}`. Approved/ui state use the ask text as pickup reason. No new on-disk fields. If lookup becomes inconclusive, keep the hold and show the ID rather than the note.
- List-only optional `other_open_ask` is one other open ask ID on the held ticket, excluding its own projected step and linked target. No automatic migration. Per brief, no real hold commands or real-store inventory from this build. Coordinator: in each main checkout with the new binary, `docket hold --list --json | jq 'to_entries[] | select(.value.waits_on == "owner" and .value.other_open_ask)'`. Confirm coverage before releasing. Scratch duplicate test kept both actions until explicit release.

## Evidence and review against b7c4fcc7fb5684e7d854cc3fe94c9cbf4dc190e4

- Reproduced old CLI exit 0 instead of 2 and GPUI two actions instead of one. Made-up `test-6` before: `/tmp/docket-s1m/before/steps-final-linked-{658,1198}.png`. After: `/tmp/docket-s1m/verified/steps-final-linked-{658,1198}.png` and `/tmp/docket-s1m/verified/steps-final-linked-go-{658,1198}.png`. Use **verified** for after. No Herdr terminals or desktop windows started. No matching scratch runtime.
- Standards: kept retention machine and ordered pickup rules; fixed lint findings, no exceptions. No open findings.
- Spec: verified question and step refusals, four note prefixes, linked text, no extra step, answer/Done/withdrawal, duplicate marker, cross-repo configuration and in-progress pickup. Visual review caught an ambiguous test prefix showing an ID on Approved. Fixed the fixture and asserted the exact wire reason, View step and Done at both widths. No open findings.
- Risk: fixed fallback that displayed the coordinator note when a repo went offline; tested removal/restoration of config and absence of joined text on disk. Fixed stale linked waits after window step completion. Local validation reads records under the writer lock; external reads precede it. No new question transitions or owner authority. Rust `Hold` literals now require `ask_text: None`; old disk records still load. Live duplicate cleanup intentionally left to coordinators. No open Critical or Important issues.

## Try it

Native GPUI, not a browser app. No preview unit, URL, database, walkthrough or recording. From the worktree, run the self-seeding isolated test with fake Herdr:

```sh
shots=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=4 DOCKET_STEP_SHOTS="$shots" cargo test -p docket-window --locked linked_trial
ls "$shots"
```

Open the four PNGs. Your steps should show just one `test-6` action, “Connect the second monitor. You should see the desktop on both screens.” Approved should show that instruction and View step, not “Waiting on the owner's answer”. For the scratch CLI lifecycle run `nice -n 19 env CARGO_BUILD_JOBS=4 cargo test -p docket-cli --no-default-features --locked --test pickup --test steps` (10 passed).

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited **0** after the final capture fix. Full output `/tmp/docket-s1m/final-gate.log`. Test output includes missing evidence/recommendation warnings. Main `docket check`: `{"valid":true,"errors":[]}` (foreign blocker closed).

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (516 tests, 0 expectations)
Ran 10 tests in 0.306s
OK
```
