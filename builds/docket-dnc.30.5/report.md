# docket-dnc.30.5 — Pull freshness and click feedback

`fix/docket-dnc.30.5-pulls-refresh`, clean. No install, push or PR. The supplied `ae735a0` lacked Pulls. With t1's approval I merged `0481240` into the ticket branch; the review base is `0e5c37abcdd7e9a5b0033a89359ae35ffa5f3b3f`.

- `2c782941a319ad8c90949c2076c0e2bd5e32f067` — per-checkout reads, backoff, badges, age, hit logging, receipts and regression tests.
- `d54dc3d3d3d424a82db7f943e8fb2db2d315b335` — distinct hover, press and selected-hover states.
- `fd4fdeb22e828c452df7f157e56bdd34e8bc4ad3` — explicit epic step, background approval write and immediate saving state.

## What happened

Switching repos did not request a read. In the original scratch window I changed Harbor's stub from #18 to `[]` and switched to Harbor. It still showed #18, with no further invocation. After the change, switching after changing Harbor #48 to `[]` cleared Harbor without clearing Atlas. A later malformed response kept Atlas #48 and its count, marked stale. Returning `[]` removed the row, not its accepted question.

The log for PID 2739717 has resize 1158×689 but **no click coordinates**. The successful #48 click also emitted `hit:null` at 1797187071660. Pull controls never marked the release handled. Scratch GPUI dispatch at (1057,138), (1090,149) and (1127,157) succeeded on the first click for matched branches, including a redraw between down and up. No evidence of a displaced hitbox or a gh/hc gate. The log alone cannot tell us where those earlier clicks landed.

With `chore/notify-tickets`, repeatedly clicking the center of Approve reproduced no write: the first click opened an epic chooser far left, with same-color buttons and an unchanged Approve on the right. Repeated clicks only reopened it. Now the button becomes **Choose an epic below ↓** immediately. An explicit **Approve #49 on atlas-dqa** records the answer. No epic is guessed. Matched tickets and existing confirmations still take one click. Git and the store now run off the UI thread; I held the scratch git process and the hc stub separately to capture saving, saved/pending and sent. One click logs `Approve #49`, the choice logs `Approve #49 on atlas-dqa`, publication logs `approved`, no extra empty click.

## Refresh policy

| Trigger | Scope | Timing |
|---|---|---|
| Startup/config | New checkouts | On model install |
| Enter Pull requests | All | On entry |
| Switch on Pull requests | Destination | On switch |
| Approval saved | Original checkout | Immediately, one follow-up if already reading |
| Refresh | All | Immediately |
| GPUI activation | All | On focus gain, skip reads started <10 s ago |
| Background timer | All, any screen | Due 60 s from last start; 1 s clock also updates age |

One reader per root, 12 s timeout. Automatic retries after any failure wait 120, 240, then 480 s from start; success resets. Explicit Refresh and publication bypass cooldown, not single-flight. Failures retain last good rows and age. Busy and stale status stay in the heading.

## Captures for the PR

Scratch data only. Button grids: columns rest, hover, pressed, selected while hovered. Rows Pull requests, Harbor, Mark go, Close, Refresh, Approve. Blank cells are actions without selection; Approve is primary, not a toggle. These are crops from GPUI draws with pointer events dispatched in the scratch shot renderer, not mockups. Temporary probes removed.

- [Epic before](evidence/epic-before.png) — Approve looked unchanged after clicking.
- [Epic after](evidence/epic-after.png) — The prompt replaces Approve and the epic button names the action.
- [Gruvbox before](evidence/buttons-dark-before.png) — Hover erased the selected fill; press looked like hover.
- [Gruvbox after](evidence/buttons-dark-after.png) — Inverted hover, outlined press, selected fill retained.
- [Latte before](evidence/buttons-light-before.png) — Rest and hover were nearly identical.
- [Latte after](evidence/buttons-light-after.png) — The same state cues work with a light background.
- [Last read before](evidence/last-read-before.png) — Count without freshness information.
- [Last read after](evidence/last-read-after.png) — Elapsed time beside count, using the fallback palette in both heading shots.
- [Full window](evidence/pulls-full.png) — 1158×689, awaiting an explicit epic choice.
- [Receipts](evidence/receipts.png) — Saving, telling the coordinator, then sent.

### Contrast

WCAG relative luminance ratios between **state fills**, not text ratios. Only scratch `XDG_STATE_HOME/omarchy/current/theme` changed. Gruvbox is the current theme; the light check used Catppuccin Latte.

| Pair | Gruvbox | Latte |
|---|---|---|
| Before: normal rest → hover (screens, repos, Mark go, Refresh) | #3c3836 → #504945 1.31:1 | #dce0e8 → #ccd0da 1.17:1 |
| Before: Close → hover | #282828 → #504945 1.67:1 | #eff1f5 → #ccd0da 1.37:1 |
| Before: Approve → hover | #7daea3 → #504945 3.55:1 | #1e66f5 → #ccd0da 3.18:1 |
| Before: hover → pressed, hover → selected-hover | #504945 unchanged 1:1 | #ccd0da unchanged 1:1 |
| After: normal rest → hover | #3c3836 → #d4be98 6.42:1 | #dce0e8 → #4c4f69 6.04:1 |
| After: Close → hover; hover → press (non-primary) | #282828 ↔ #d4be98 8.16:1 | #eff1f5 ↔ #4c4f69 7.06:1 |
| After: primary/selected fill → hover inset or pressed fill | #7daea3 → #282828 5.94:1 | #1e66f5 → #eff1f5 4.34:1 |

Selected/primary hover deliberately keeps the accent fill (1:1 vs its rest fill) and adds a 2 px inset and underline. Plain hover vs selected-hover fills alone are 1.37:1 and 1.63:1, so the shape and underline matter. Press uses the inverse ring. No layout shift or new colors.

## Verification and review

- Red on base: destination still had #7; click list was `[Pull requests, None]`. Green: 11 focused pull tests, including redraw across failed refresh, coalescing, post-publication read, cached errors, capped backoff/reset, startup, entry, switch, Refresh, activation handler and Dashboard tick on GPUI's controllable clock. No real focus stealing; activation callback wiring checked in source, not by focusing the scratch window.
- `scripts/gate.sh` exit 0 (`/tmp/stale.nurY/gate`), 63 window tests. `docket check`, `git diff 0e5c37a...HEAD --check` and commit hooks passed. All nine scratch PIDs absent from ps. Hyprland showed only Ryan's 2739717 with normal `/run/user/1000`, not `/tmp/stale.nurY/run`.

```
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 5 crates)
text guard ok (168 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.239s

OK
```

### Standards

Ready. Refresh uses `docket_fsm::machine!` and TABLE tests; publication still goes through the approval machine and locked store. No dependencies, lint exceptions or protected changes.

### Spec

Ready for operator acceptance. No blocking findings. Historical pointer positions and the exact cause of each missed click are unknowable. The unmatched path was reproducible, and the prompt, receipts and click log were verified in scratch. No real approval or merge performed.

### Risk

The shared button helper affects other controls too. The window suite passed. In-flight publication captures the original checkout, question and coordinator, not the selected repo at completion. Real GitHub latency and real coordinator delivery were deliberately excluded. Verify by opening Pull requests, switching repos and observing the age reset. For a branch without a ticket, click Approve and check for the inline prompt; Cancel should leave no answer.
