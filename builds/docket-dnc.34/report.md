# docket-dnc.34 — Unreadable checkouts and failed writes

Branch `fix/docket-dnc.34-unreadable-repo`, clean. No push, PR, merge or install.

- `67feb4bb57863d1d75f842c48597e72b43894471` — distinguish bare repositories on failed Git discovery.
- `afcc9dbe3cddcc0b8d99878970798f5ad8cda881` — keep unreadable checkouts visible and explain failed writes inline.

## Cause and change

The window could load tickets without Git discovery. It watched tickets but not the checkout or Git config, dropped failed loads from the switcher and could keep displaying an independent GitHub snapshot. Approve discarded the store error. On the base, the scratch CLI said “not inside a git checkout”; the window still showed #7 after both a bare flip and a directory move.

Reload now watches the checkout and Git directory, validates Git and tickets, and keeps a readable snapshot or an unreadable reason and local start time per configured path. An unreadable button shows a red `!`. All five screens replace content with the same message, for example: “alpha has been unreadable since 2026-12-13 15:17:29 EST. Not a usable Git checkout: Git reports it as bare. Run docket check in the repo for details.” Other examples: “The configured folder is missing” and “test-iw4.md: permission denied”. No extra polling or repair action. A readable-to-unreadable change uses the existing desktop backend and suppression policy with a per-path key. Recovery clears the marker and rearms that key without a recovery alert.

A click racing the reload now says “Approval not saved. Not a usable Git checkout: Git reports it as bare. Try again.” Answer and Go show the store cause on the card or drawer. The build limit error identifies the failed scope above the controls, so retry does not move the button. Partial ticket creation still keeps its retry ID. For PR #59, keep its ticketless path and carry the error through `Receipt::Unsaved(String)` and `Feed::failure`; the `Created` branch only serves the old flow.

## Verification

- Red first: a moved checkout lost the selected repo and bare discovery lacked the reason. GPUI input tests now cover the single outage notification, stable since-time, recovery, failed Approve and retry, locked Go and retry, stale answer copy and build limit failure/retry. The limit test caught a shifting button before the feedback moved above the controls.
- `scripts/gate.sh` exited 0, including 100 window tests. `docket check`, both commit hooks and `git diff --check 7033ac4a...HEAD` passed.
- Live stub-only window on workspace 15 silent: PID 3485709 lost #7 and regained it without restart after bare, move and ticket permission changes. The top crops of Board, Graph, Questions, Timeline and Pulls matched during the bare outage. PID 3499180 confirmed revised missing-folder copy and recovery. Approval screenshots use the GPUI shot renderer after a pointer click before reload, not a live approval. Notifications were checked with a recording backend, not sent to the desktop. All scratch windows closed; the only remaining docket PID 3422808 used `/run/user/1000`, not the scratch runtime.

[Before bare](evidence/before-bare.png) · [after](evidence/after-bare.png) · [before move](evidence/before-moved.png) · [after](evidence/after-moved.png) · [ticket permissions](evidence/after-tickets.png) · [recovered](evidence/after-recovery.png) · [Approve before](evidence/before-approve.png) · [after](evidence/after-approve.png)

Gate tail (abridged):

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (209 tests, 0 expectations)
Ran 9 tests in 0.517s
OK
```

## Standards review against 7033ac4a

No blocking findings. Two explicit health states; notification effects use the existing machine. No protected files, lint exceptions or polling changes. The window uses the already-locked jiff version for local time.

## Spec review

No outstanding acceptance gaps found. The separate PR #59 integration was not tested on this branch; its approval path overlaps as expected.
