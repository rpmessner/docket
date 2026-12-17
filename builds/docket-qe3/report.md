# docket-qe3 — Remote Focus starts a missing project chat

Focus rechecks the reviewed store, version and live pair. For a project with a live coordinator, missing chat and enabled launcher, it sends one `start_chat` action with the expected coordinator address. The far action book reserves the request before launch. The far docket verifies both roles and addresses against Herdr and returns the chat address in the confirmation. Only a matching receipt can redirect Focus here to that chat. Refusal or uncertainty keeps the coordinator target and existing snapshot warning, without retry. Local Focus, remote Start, global sessions, notices and views are unchanged.

## Launcher contract and remaining work

The installed launcher rejects headless `--expect`. As agreed with t1fx, the separate skills change is required before rollout. Until then, launch fails closed and Focus falls back.

- Exact argv: `coordinator-start --pair --headless --json --expect ADDRESS PROJECT`. ADDRESS is the unqualified live coordinator ID. PROJECT is one absolute project path argument. No `--focus`, no interaction on the far desktop.
- Under the launcher lock, require the same unambiguous live project coordinator. Refuse missing, ended, ambiguous, wrong-role, wrong-project or changed coordinators before starting anything. Never start, replace or resume a coordinator. Start only the missing owner chat; never duplicate a chat that appeared concurrently. Refuse if the pair cannot be verified.
- Exit 0 only for a verified pair. Stdout must contain just one JSON object, no extra fields: `{"coordinator":{"address":"t8","role":"coordinator"},"chat":{"address":"t6","role":"owner-chat"}}`. Coordinator must equal ADDRESS; chat must be a distinct local terminal ID. Nonzero for refusal/failure (no particular code required); diagnostics on stderr. Docket bounds execution to 10 seconds and 4096 bytes. A lost or malformed result never causes an automatic second launch.

## Evidence

Before implementation the fake far CLI returned `Coordinator action unavailable`; Focus sent zero actions instead of one. Afterward all nine focused CLI coordinator tests and both Focus tests passed. The full gate also passed these tests:

```text
test tests::coordinators::start_chat_cannot_create_or_replace_a_coordinator ... ok
test tests::coordinators::start_chat_pins_the_reviewed_coordinator_and_receipts_the_chat_once ... ok
test machines::focus::paired::missing_chat_starts_once_and_focus_uses_only_a_confirmed_chat ... ok
```

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. `/tmp/qe3-final.log`: 1021 Rust passes including boundary rerun, 0 failed, 0 ignored. Final checks:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (1029 tests, 0 expectations)
Ran 10 tests in 0.786s
OK
Ran 20 tests in 0.011s
OK
```

`git diff --check` clean. Main `docket check` valid, no errors, unrelated docket-lqi.14 warning. No scratch terminals, windows, real far machines or live agents used.

## Review notes

Against `ce55984ce362691a0f1a5d536718399997d6301d`:

- Standards: `machines/focus.rs` reuses the Focus → Sent navigation transition for the whole operation, including the write. No new state or retry path. Fixed two disallowed `.ok()` calls found by the first gate. No open findings.
- Spec: double press while Sent is refused. The fake transport checks the reviewed fields and local Herdr command for success, refusal, lost receipt and wrong ID. The far tests cover stale and mismatched coordinators, including a replacement that matches both launcher output and the final snapshot. No open docket findings.
- Risk: existing v1 `Args::Address`, record and receipt formats. The new op alone receipts the chat rather than the coordinator. Replaying the same ID returned the original receipt without a second launch; an already paired project refused another start. Kept the replacement fixture separate after changing the existing t9 fixture broke global coverage. No open Critical or Important code findings. Live launcher compatibility depends on the skills update above.

## Try it

Not run or requested of the owner. A work_mac check would need updated docket here and there, the compatible skills launcher there, a connected Herdr route, and a configured project with just its labelled coordinator live. Refresh, press Focus twice while busy, and verify one chat opens here as `work_mac/<chat>` with the original coordinator unchanged there. A refused launch should show the coordinator here with the existing warning. No browser preview applies.

## Commits

- `7c620977043d02359e0596c80aea9e6f51eaaf79` — far action and fake launcher tests
- `e1fa854ba42d188ef240269687766b2dc3885b44` — Focus execution and fake transport tests
