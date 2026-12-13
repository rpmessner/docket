# docket-dnc.24 · Ticket triage · 2026-12-13

**Try C first.** Open [the switcher](evidence/index.html) by double-clicking `/home/rpmessner/dev/utils/docket/builds/docket-dnc.24/evidence/index.html`. No server. Use ← / → to compare [A · Timeline](evidence/A.html), [B · Board heat](evidence/B.html) and [C · Queue](evidence/C.html). In C try Still wanted → Undo → Defer 14d. Switch to skills for a longer queue and docket for the empty state. Reload resets mock actions. No ticket writes.

**Recommendation:** a separate Review view like C, leaving Board read-only. Dotfiles has two ready records with 56 days of Git inactivity and nine older records whose only commit was yesterday. A shows this batch clearly but age alone conflates old with idle. B fits the window and is useful as a jump shortcut, but the nine look fresh and filtering leaves three empty columns. C keeps the two kinds of evidence apart and puts the next decision beside its dates. Use the real decision-25 drawer with the full body, blockers, dependents and documents before enabling real actions; the mock shows metadata only. Never infer permission to close from age.

## Dotfiles — actual shortlist

[Per-ticket evidence and what to verify](evidence/triage.md). 19 unclosed: 14 ready, 1 building, 4 epics. No outstanding blockers in the snapshot. No claims about current code or machine state.

- **Review first:** dot-4at (P3, unresolved policy after a workaround), dot-vcx (P4, possibly obsolete configuration). Both created Oct 16, last committed Oct 18, no dated note. The commit itself was a migration.
- **Check history, not confirmed idle:** all nine first committed Dec 12, one commit each. dot-k3h, dot-q7n, dot-t2c, dot-w9p (22d since creation, no note); dot-oqs (21d, no note); dot-5ua (21d since note); dot-ttt.30 and dot-ttt.31 (20d since notes); dot-ttt.19 (19d since note). The notes include outstanding user checks. Don't close as a batch.
- Separately verify acceptance for dot-om7 (9/9 children closed) and dot-vi4 (14/14). No automatic epic closure. Three ready tickets created today, one active ticket and two other epics stay outside the list.

## Rules and implementation cost

Date differences are calendar days ending 2026-12-13, inclusive thresholds. Only open, ready, non-epic tickets without unresolved blockers qualify. Exclude building, blocked, deferred and closed work; no heat for missing history. Re-evaluate when unblocked or deferral expires. The snapshot uses tracker readiness, not live terminals. A real window should also suppress live Building per the existing classification. Herdr need not be running and stores no review state.

| View | Definition | Dotfiles |
|---|---|---|
| A | Age review at ≥21 days since creation regardless of later edits. Ring = created, diamond = last dated note, dot = last ticket commit. Line connects dates, not continuous effort. | 9: October pair and November group except .30 and .31 |
| B | Days since last commit to that file. 0–6 plain, 7–13 amber text, ≥14 filled amber = stale. Filter 7/14/30/60 and sort in each cell. | 2 stale |
| C | Same ≥14 Git rule, longest idle first. Separate check group only if not stale, exactly one file commit, and ≥14 days since the later of creation or last dated note. Ties by priority then snapshot order. | 2 + 9 checks; skills 13 + 0; docket 0 + 0 |

[Snapshot](evidence/tickets.json) from [collect.py](evidence/collect.py): 19 dotfiles, 18 skills, 7 docket nonclosed tickets plus compact closed rows for Board context. Read `foreman ls/ready --json` in dotfiles and skills, `docket ls/ready --json` in docket. Last touch is `git log -1 --format=%cs -- tickets/<id>.md`, not mtime or source-code activity. Notes use the last dated author bullet under `## Notes`. Status age uses the last Git change to `status:` if current status agrees and a transition or same-day creation is visible; otherwise null. Imported records and some commit dates preceding creation by a day make invented durations misleading. No new ticket keys.

Production: batch history by ticket path off the render thread, cache by repo HEAD, parse working-copy notes on refresh, recompute day buckets at midnight. Mark missing/shallow history unknown and avoid acting on dirty or recently noted files until reconciled. Single-commit records are a heuristic, not proof of import. Use an explicit review note for Still wanted, a dated reminder rather than a new status for Defer, and require a close reason and confirmation for Close. The prototype only removes the item in memory and supports Undo; it does not model a durable write or a clock advancing.

## Render review and verification

Information-density lens, Chromium 1386×800. Severity and changes:

- **Major · B, priority/scanning:** default epic order buried both amber cards below the fold. Land on the first matching project with sticky headings, add Jump and collapse all-done child rows to one line. Full board remains scrollable. Filter-only first paint was too sparse.
- **Major · C, disclosure:** a narrow overlay could hide the entire queue. Stack list and drawer below 850px; keep Undo with sticky headings. **Minor · scanning:** remove repeated check labels in grouped mode, align idle values and underline sortable headings. Proximity law: keep the two reversible choices together and separate Close, which needs confirmation.
- **Minor · A, scanning/load:** misaligned calendar labels and red epic stripes suggested false blockers. Align labels to weekly grid lines, anchor Today, give epics a blue stripe with text. Secondary dates are in the drawer. Other density dimensions passed at desktop size. No brand lens; used native theme and Board as reference.

[Board capture](evidence/board.png) and final [A](evidence/A.png), [B](evidence/B.png), [C](evidence/C.png) screenshots. `python3 render.py` generated three standalone files and renders (ImageMagick warned about legacy `convert` for thumbnails). `node check.mjs` passed all three repos × three views, date drawer, 14d Board filter, queue actions including confirm and Undo, All ready and browser console checks. `docket check` returned valid. No production changes or commits.

**Limits:** The sole live window was on Dashboard each time checked. `docket ui shot` captures only the current screen; no Graph capture without changing the window, so I did not send input. The earlier `builds/docket-dnc.18/evidence/board-mockup.html` and `dataviz` skill were absent. Used the live Board, prior build report, spec/design pack, `board.rs`, `theme.rs` and active Omarchy palette. Actual Board counts may differ because live terminal labels override status; these prototypes deliberately use the offline record.

## Decisions for Ryan — yes accepts each recommendation

1. After trying C, should Review be a separate queue with the full drawer, leaving Board read-only?
2. Keep the 14-day threshold and show likely imports separately instead of treating them as stale?
3. For a future writable version, should Still wanted record a note, Defer set a 14-day reminder, and Close require a reason and confirmation?
