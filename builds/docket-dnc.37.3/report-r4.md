# docket-dnc.37.3 round 4 — repo switching and narrow decision cards

Try `target/debug/docket ui` from `docket-split`. Type an answer without sending, switch repos, open a pull, scroll the description, then switch back and forth. Only the selected checkout is visible. The draft and scrolled pull return in their own repos. A ticket or document closes on switching; it does not reopen over Decisions. Hover a shortened pull subject in Questions to read it in full.

- `1c0264a867079e022b05084f9bcb28f9fc928e04` removes the pin and remembers checkout-local state.
- `751f1fd3b6594fa134f55a1f7cfa15e25fb04477` fits the question metadata, subject and tabs in narrow panes.

Both hooks passed. Clean `feat/docket-dnc.37.3-split-desk`, no push, PR or merge.

## Behavior and review against 8fceaa75fa0f95d07585b528f5f7e063c71180f4

**Standards:** removed the reading snapshot types, special Markdown mode, pin renderer, return and Dismiss controls, commands, README instructions and `decision_repo` output. A legacy line containing the field still decodes. No pane sizing changes. `decision_tabs` uses `ticket_width()` to omit only the redundant Decisions heading below 340 px in split mode. The divider branch should keep that helper tied to the live divider position.

**Spec:** `Shell.views` holds inactive checkouts by full path. Switch uses the existing navigation table to close the reader. A first visit starts on the current finder and decision tab with no selection. On return the saved finder, graph camera/epic, timeline, list and scroll handles, decision tab, card and question editors move back. Filters already used checkout paths. The window retains layout and repo-strip scroll. Delayed receipts and delivery results follow the source checkout; the stale-read guard covers writes across the whole window. No saved draft files.

No in-app notification overlay found. Desktop alerts go through `alerts.rs`; receipts, delivery failures, stale pull status and model notices occupy layout space. The image viewer is an explicit modal; the new title tooltip is temporary and pointer-triggered. Neither is a notification.

## Evidence

Red first: switching exposed A’s question in B, returning showed Pulls instead of PullReading, and a long subject exceeded the card’s right edge. GPUI tests now exercise draft input, independent tabs and finders, evidence and stale response refusal, approval only in B, A’s original URL and −60 px card offset on return, List scroll at two widths, ticket closure, old wire lines, tab alignment, single-line subject bounds, hover tooltip and link click.

After switching repos: [1198 × 689 list and inline approval](evidence/r4-owner-list.png) · [760 × 689 waiting](evidence/r4-narrow-waiting.png). The earlier `r4-owner-questions`, `r4-owner-return`, `r4-owner-pull`, `r4-narrow-questions` and `r4-narrow-pull` captures predate the metadata follow-up.

| Decision content width | Questions | Pull requests | Ticket |
| --- | --- | --- | --- |
| 300 | [Waiting](evidence/r4-narrowpane-300-waiting.png) · [Answered](evidence/r4-narrowpane-300-answered.png) | [List](evidence/r4-narrowpane-300-list.png) · [Card](evidence/r4-narrowpane-300-card.png) | [Reader](evidence/r4-narrowpane-300-ticket.png) |
| 360 | [Waiting](evidence/r4-narrowpane-360-waiting.png) · [Answered](evidence/r4-narrowpane-360-answered.png) | [List](evidence/r4-narrowpane-360-list.png) · [Card](evidence/r4-narrowpane-360-card.png) | [Reader](evidence/r4-narrowpane-360-ticket.png) |
| 420 | [Waiting](evidence/r4-narrowpane-420-waiting.png) · [Answered](evidence/r4-narrowpane-420-answered.png) | [List](evidence/r4-narrowpane-420-list.png) · [Card](evidence/r4-narrowpane-420-card.png) | [Reader](evidence/r4-narrowpane-420-ticket.png) |

Used the existing split at 860, 1031 and 1203 logical pixels, not the sibling divider build. At 300 the link ends in an ellipsis, and the question ID moves intact to the next line. Spacing separates items instead of dots. Both full tab labels, badges and underline fit. Answer actions wrap; Approve, Mark go and Close remain visible. Pull list titles truncate and the expanded title wraps. No other horizontal overflow seen in this walk.

Harbor/Atlas fixtures only, stub GitHub, workspace 15 silent. A scratch CLI answer warned that its automatic delivery target was unavailable; the fixture answer saved. No owner data copied. PIDs 3075213, 3094562, 3107165 and 3118959 closed; only unrelated PID 3073766 on `/run/user/1000` remained.

`scripts/gate.sh` exit 0 (`target/r4-gate4`), 130 window tests passed, no warnings. `docket check` valid and `git diff --check 8fceaa7` clean.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
test tests::platform_names_stay_in_platform ... ok
text guard ok (251 tests, 0 expectations)
Ran 10 tests in 0.256s
OK
```
