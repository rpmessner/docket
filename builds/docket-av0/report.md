# docket-av0 — ready for coordinator verification

`fix/docket-av0-one-needs-you` in `/home/rpmessner/dev/utils/docket-oneneedsyou`. Implementation `da5cd01c9f11c125999eb2d18ce9bd158293be53`; clean merge of `origin/feat/docket-dnc.37.3-split-desk` (`ea9ef12`) at `06d198bd170b5d2f482e01cdaddc1bb2211d6f00`. No push, PR or close. Main ticket in progress. The pre-existing untracked worktree ticket was left alone.

## What changed and what was already fixed

Fresh offscreen GPUI captures confirmed four unlabelled dots on alpha and the picker, repeated on narrow Decisions. Each sub-tab actually had **one** dot, not four. At 1198 the Go count was behind a chevron. Hick’s law informed the split: one neutral total outside, labelled plain counts inside. All four now fit at both test widths. No second total on the picker trigger beside a direct button. The tooltip gives the uncapped number. Zero hidden, above nine displayed as 9+.

The sum uses existing waiting questions + open owner steps + pulls awaiting action + Go. Keep **both New and legacy unmarked rows** in Go so the four tabs reconcile. No Answered, finished epics, stalled notices or stored counter. Watched projects count pulls only. Parked projects stay out of project totals. All projects in the picker still counts active questions and pulls only; the combined pull list still includes parked pulls per decision 48.

Click the number on a local direct button, shortcut or picker row to reveal Decisions. Pulls first preserves two-click approval; then questions, steps, Go. Project names still switch normally. Remote project totals use the same display, with the existing remote tab navigation.

## Colour audit

Spec §44 and README updated. Red/pink = Blocked (including open blocking edges), green = Ready, yellow = Building, closed tone = Done. The Backlog **tab** was already neutral and the Board progress bar already used Done, not green. List still coloured Backlog by underlying state. Timeline already muted Backlog but used Building yellow for idle and stale claims. The pull and Go colour collisions were real.

Changed to text or neutral tones:

- Project, shortcut, picker, Decisions, Show decisions, hidden-tab totals and local/remote tab counts; project warning marks, unavailable project styling and picker errors.
- List Backlog and Waiting on you; Timeline last note, status since, idle, owner holds, stale claims, triage close/confirmation and outcome text.
- Pull queue warnings, remote approval state, local status text/borders (mergeable, approved, pending, draft, failing, conflicts, sent back), action errors and receipts.
- Question recommendations, highlights, marked options, receipts/borders, errors and delivery notices; step delivery states and action errors.
- Go build-limit notice, stalled and pickup warnings, stale claim, errors and batch preview border. Build-limit control and feedback, local/global coordinator warnings and routing errors, dashboard/outage, drawer, evidence and graph batch errors. Diff additions/deletions retain +/- with foreground/muted text.

No edits to theme.rs or PR 154’s secondary/closed tone work. Theme roles are semantic; custom palettes can still assign identical RGB values (the current fallback accent and closed blue coincide).

## Evidence and review

Relative to the worktree: `target/av0/{before,after}/{658,1198}-{dark,light}{,-details}.png` (16 PNGs; retain before retiring worktree). `target/av0/final.jpg` compares the four final headers. Only made-up data, no live window driven. No scratch terminal or window left; the sole docket PID had the normal runtime directory.

Test-first: total absent in all four original renders; narrow pull screen still painted status pixels; a follow-up test caught the repeated picker total. All now pass. Review against `68ab017d58866f901ab37867f985d455f2f91b4b`:

- Standards: existing navigation events and queue readers, no new state/persistence, lint exceptions or dependency changes in the implementation. The merge alone brought the macOS font-kit manifest and Menlo fallback. No open findings.
- Spec: fixed repeated trigger total and the wide hidden Go breakdown. Verified direct and picker clicks, parked exclusions, watch-only, remote and narrow/expanded tabs. No open acceptance gaps.
- Risk: an early nested click intercepted opening the picker; fixed by leaving the trigger dedicated to the menu. History, combined scope, two-click approval, remote machine and strip resize/scroll tests pass. No wire, shared config, public API or concurrency changes. Did not test macOS or judge neighbouring Board/Go copy.

`docket check` in main: valid, no errors. `git diff --check` clean. Final `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0 at merge HEAD. Full output `target/av0/gate.log`:

```text
test result: ok. 317 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 24.40s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
test tests::platform_names_stay_in_platform ... ok
text guard ok (536 tests, 0 expectations)
Ran 10 tests in 0.383s
OK
```

## Try it

Native GPUI, not a browser app. No preview unit, URL, database, walkthrough JSON or video. From the worktree, reproduce the offscreen trial with fresh output:

```sh
shots=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 DOCKET_PICKER_SHOTS="$shots" cargo test --locked -p docket-window one_needs_you
echo "$shots"
```

Compare `658-dark.png` with `658-dark-details.png`, then the 1198 and light pairs. In the installed build, click a project’s number rather than its name. Decisions should open even from Tickets alone. In the fixture alpha’s 4 resolves to Questions 1, Your steps 1, Pull requests 1 and Go 1. No need to approve anything. Remaining: coordinator verification and publication.
