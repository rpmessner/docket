# docket-dnc.37.23 — Send a pull request back for a fix

Ready for coordinator review on `feat/docket-dnc.37.23-send-back`, base `8fcde31`. Clean worktree. No push, PR or merge. `scripts/gate.sh` exited 0.

## What the owner sees

The state-machine-skeleton principle put action permissions in `crates/docket-window/src/pulls/decision.rs` (`docket_fsm::machine!`). Each listing derives the row again. Clicks recheck the displayed URL and head against the current listing.

| State | Action or receipt |
| --- | --- |
| Mergeable | Approve → Approved |
| Pending | Existing secondary Approve, never Send back |
| Draft | Existing secondary Approve, never Send back |
| Failing | Checks failed · Send back for a fix → SentBack |
| Conflicts | Resolve conflicts · Send back for a fix → SentBack. Both reasons in the notice if checks also fail. |
| SentBack | Same URL and head, still failing or conflicting: Sent back · time · telling / sent to name / not delivered / no coordinator. Send again for unsuccessful or unconfirmed delivery only. |
| Approved | Existing approval receipt. A later failure or conflict shows the blocker and Send back for a fix instead, without revoking approval. |

A new failing head gets the button. A mergeable row returns to Approve or its existing approval. Waiting counts follow actionable rows. The base offered a secondary Approve even on blocked rows; preserved it for Pending and Draft only. No Go or coordinator status-line changes.

## Record and delivery

`$XDG_DATA_HOME/docket/sent-back/OWNER/REPO/NUMBER/HEAD.json` (default `~/.local/share/docket/sent-back/…`). Local like watched approvals, separate from both approval stores: works for `repos` and `watch`, including checkouts without tickets, without writing delivery updates into Git. One file per URL and SHA, containing `pull`, `head`, `at`, `conflicts_with`, `checks` (name, conclusion, link) and `delivery`. Publish atomically before sending. A per-head lock spans delivery. Retry updates the same file. No automatic retry after an ambiguous interruption.

`docket pull sent-back [URL] [--json]` lists all heads newest first, optionally for one PR. The exact URL avoids ambiguous numbers across repos and doubles as the required link in the one-line notice:

    [docket] alpha #7 sent back: conflicts with main, checks failed: Tests, lint at 1234567. Run: docket pull sent-back https://github.com/demo/alpha/pull/7

Shares approval routing, guarded `hc` delivery and receipt handling. The terminal notice limits identifiers to plain characters, 120 characters each and 20 checks. Full names and links stay in the record. Journal event: `SentBack { number }`. No GitHub write, question or accept answer.

## Evidence

- Red: CLI rejected `sent-back`; failing rendered row still offered Approve. Green: CLI history and approval separation, FSM table, and five isolated GPUI click tests against recording `hc` and fixture `gh` passed. `input_tests::wake::send_back` covers failing, fresh session, moved head, mergeable, pending/draft, conflict, both check formats, failed delivery + retry, no coordinator, approved then failing, and watched checkout with a multiline name. No real PR contacted.
- Captures from the rendered fixture: [658 before](/tmp/docket-3723-final/watch-before-658.png), [658 after](/tmp/docket-3723-final/watch-after-658.png), [1198 before](/tmp/docket-3723-final/watch-before-1198.png), [1198 after](/tmp/docket-3723-final/watch-after-1198.png). The wide pair is approved then failing. Offscreen only; no scratch desktop window left open.
- UX critique: clickability, discoverability, state visibility and CTA clarity pass. One filled button, replaced by readable time and recipient. Corrected the initial zero waiting count on a failing approved row, approval-only footer and address instead of name. Final captures show one waiting before, zero after.
- Review against `8fcde31...HEAD`: Standards — table with explicit refusals, shared delivery, no protected changes. Spec — ticket covered; README and decision 38. Risk — existing approval predicate and closure tests passed, watched `pull show` remains unapproved, approved question history unchanged. No external merge policy tests or live GitHub delivery attempted. Existing approval remains valid by design. No outstanding findings.
- `git diff --check 8fcde31...HEAD` clean. `docket check` valid, existing warning about stale Go on closed docket-b1n. Gate log `/tmp/docket-3723-final/gate.log`, 247 window tests passed. Tail:

      advisories ok, bans ok, licenses ok, sources ok
      lint floor ok (68 entries, 6 crates)
      text guard ok (411 tests, 0 expectations)
      Ran 10 tests in 0.278s
      OK

## Commits

- `54aefac` ticket first
- `82af1bd` local record and CLI
- `889b5b3` row machine, forge, delivery, receipts and rendered clicks
- `c6c623f` README and decision 38

## Try it

From this worktree, `cargo test -p docket-window --locked send_back::` runs five isolated cases. To regenerate the four PNGs, set `DOCKET_WATCH_SHOTS` to a new empty absolute directory for that command. `cargo test -p docket-cli --no-default-features --locked --test pull` checks both CLI stores.

Owner only: on Pull requests, choose a failing or conflicting row. Click **Send back for a fix**. Expect the blocker to stay, the button to become a dated receipt, and the coordinator to get one notice. Check `docket pull sent-back URL --json`. Refresh after a new failing commit: the button returns. After checks pass and conflicts clear, the normal approval row returns.
