# docket-y88: Inbox or For you

Design only. [Proposal](spec.md) · [State, flow and UI checks](plan.md). I recommend **Inbox** so a long answer can’t bury a request. Keep Waiting on you as links explaining why approved work stopped. The owner chooses in `docket-q-89c27a7be9404517`.

## Evidence

Folder: `~/dev/utils/docket-inboxround/.pi/design/docket-y88/`. In each change, `today.png` is Before, `tab.png` is **Inbox** (list above reader), `feed.png` is **For you** (inline answer among links to questions and steps). Before shows Questions for inbox and Your steps for saved. There is no Saved view on the base. Compared all 12 distinct files byte for byte with the coordinator’s pr-assets commit.

### inbox-658

Image: https://github.com/rpmessner/docket/blob/f369733f3921b6bdb1d63662f131eca106d21895/docket-y88/inbox-658/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f369733f3921b6bdb1d63662f131eca106d21895/docket-y88/inbox-658/tab.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f369733f3921b6bdb1d63662f131eca106d21895/docket-y88/inbox-658/feed.png?raw=true

### inbox-1198

Image: https://github.com/rpmessner/docket/blob/f369733f3921b6bdb1d63662f131eca106d21895/docket-y88/inbox-1198/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f369733f3921b6bdb1d63662f131eca106d21895/docket-y88/inbox-1198/tab.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f369733f3921b6bdb1d63662f131eca106d21895/docket-y88/inbox-1198/feed.png?raw=true

### inbox-saved-658

Image: https://github.com/rpmessner/docket/blob/f369733f3921b6bdb1d63662f131eca106d21895/docket-y88/inbox-saved-658/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f369733f3921b6bdb1d63662f131eca106d21895/docket-y88/inbox-saved-658/tab.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f369733f3921b6bdb1d63662f131eca106d21895/docket-y88/inbox-saved-658/feed.png?raw=true

### inbox-saved-1198

Image: https://github.com/rpmessner/docket/blob/f369733f3921b6bdb1d63662f131eca106d21895/docket-y88/inbox-saved-1198/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f369733f3921b6bdb1d63662f131eca106d21895/docket-y88/inbox-saved-1198/tab.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f369733f3921b6bdb1d63662f131eca106d21895/docket-y88/inbox-saved-1198/feed.png?raw=true

## Capture and critique

Real offscreen GPUI, 1×, 658×960 and 1198×960. `capture_round` uses `Request::Shot` with the `server.rs` capture_motion guard. Same 37 synthetic tickets including six epics, 160-character title, 90-character epic and docket-dnc.37.17. Four agents, 30 messages, six replies, five unread, three saved. The two open examples show the first part of 30 lines with a table, code and link. The other 28 have three lines.

- Composition (3/4): first viewport cut the bottom List row. Reduced height from 970 to 960. Inspected all twelve at full size. No overlap, mid-glyph cut or spill. List uses its normal ellipses. ImageMagick: all six wide gutters x559–566, y58–915 were solid #101019. Bottom strips had only background: 510×22 at +28+893 and 580×22 at +585+893 wide, 590×20 at +24+894 narrow.
- Colour (2/4): selected time contrast went from 4.33:1 to 7.56:1 with foreground ink. Dots, pins, labels and the selection chevron supplement colour.
- Hierarchy and affordance (2/4): filled Save separates it from outlined Dismiss. Typography (1/4): body increased to 16/24. Density and status visibility (2/4): named the unread unit and replaced More with Read full message. The feed card keeps actions with their answer (Law of Common Region). No further visible issues. Brand lens skipped: no mood, voice or tokens document. Static frames don’t verify interaction or recovery.

## Standards

Reviewed against 1ac434d970db6621fd9838393bb47fb98e8b1997. Test-only changes in `crates/docket-window/src/desk.rs`, `view/panes.rs` and `view/panes/round.rs`. Fixed disallowed fixture writes and shared mutable mode. First gate rejected an ignored test. The normal test now captures into a temporary directory and compares the reviewed PNGs when present. No guard change or outstanding finding.

## Spec

Fixed fixture lengths and added count assertions. Both options and both Before views verified. No outstanding requirement. Coordinator confirmed keeping the pinned base. Throwaway commits `e3fc45f` and `d17e62b`. Do not merge.

## Risk

No product persistence, wire, API, configuration or concurrency changes. All hooks are `cfg(test)`, default off. Risk of disturbing the real window avoided: no live window or scratch terminal launched. Product behaviour, including storage and controls, intentionally not implemented or tested. TLC checked the proposed model only. No open critical or important findings.

## Final gate

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0. Worktree log `.pi/final-gate.log`. Window: 533 passed, 0 failed, 0 ignored, including `capture_round`. CLI fixture emitted missing evidence and recommendation notices. No compiler warnings.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (911 tests, 0 expectations)
Ran 10 tests in 0.248s
OK
```

Main-checkout `docket check`: valid, no errors, unrelated warnings. Remaining: owner pick, then a separate build. No Try it for this round.
