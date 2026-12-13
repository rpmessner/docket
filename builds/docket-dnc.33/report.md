# docket-dnc.33 — Approve a pull request without a ticket

`feat/docket-dnc.33-pull-approval` is clean. Merged `origin/main` at `e85cb1b586d52429b7afceaf9816408c9041ee4e` as requested. No install, push, PR, real approval or GitHub merge.

## Format and behavior

Before: every header required `"ticket": "test-1"`. That form still round-trips byte for byte. Now a confirm question can instead have `"pull": "https://github.com/demo/alpha/pull/7"` with no ticket field. The ID keeps the checkout prefix. CLI JSON always includes both keys, with the unused one null. The URL is included automatically in evidence. A second canonical pull URL is refused on a pull question because acceptance would authorize both.

`docket question new --pull https://github.com/demo/alpha/pull/7 --kind confirm --title 'Merge?' --ask 'Merge #7?' --recommend yes` works in a scratch docket checkout. The Questions header links to the URL and includes the title when cached. Help, `--skill`, spec and design describe the new path.

The window no longer chooses tickets, finds an ancestor to own approval, or creates a task. Removed the chooser state machine, fallback writes, partial-write receipts and retry target. An unambiguous ticket remains a hint. Approve reuses the displayed confirmation even on a closed legacy ticket; an accepted one shows its receipt. The lock and stale-card guards remain. Legacy confirmations naming multiple pulls still require review in Questions. No changes to notice delivery or wake-ups.

## Verification

- Against `df6f8fe5da21bc4e4e5cfe8670960e0fe1878c05`, the GPUI top-level-ticket test saw zero approvals after one click. Now it sees one and the ticket count stays at two, including after a repeated click. Other pointer tests cover the card, absent and ambiguous hints, retry, legacy reuse, clicking the Questions subject and reusing a pull question with a Files link.
- Core read and re-encoded all five existing `questions/*.md` files exactly. CLI tests check exclusive subjects, URL and kind validation, JSON, automatic evidence and scratch `check`. `check` already had no ticket lookup for questions. `docket check` and `git diff --check` passed.
- `DOCKET_MERGE_HOOK="$HOME/.claude/hooks/merge-approval.py" scripts/gate.sh` exited 0. `merge_hook_input_matches_only_the_accepted_url` ran the installed hook with JSON command text in a scratch checkout and the built CLI on PATH: open #7 blocked (1), accepted #7 allowed (0), #8 blocked (1), reopened #7 blocked (1). No supplied command executed. Without the variable the test checks the CLI list and approval predicate only.

Gate tail (abridged):

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (212 tests, 0 expectations)
Ran 9 tests in 0.229s
OK
```

## Evidence

[Row before](evidence/row-before.png) · [after](evidence/row-after.png) · [Card before](evidence/card-before.png) · [after](evidence/card-after.png) · [Questions](evidence/questions.png) · [Full window](evidence/full.png).

Stub data only. Row and card show before and after a single GPUI card click, captured with the shot renderer. Temporary capture code removed. Live scratch window on workspace 15 silent: `ui state` verified PID 3390356, alpha, pull 7 and one waiting question. Closed and verified `/proc/3390356` gone. Hyprland's remaining docket PID 3340959 used `/run/user/1000`, not the scratch runtime.

## Review and commits

Standards: no protected edits or new lint exceptions. Spec: both acceptance checks demonstrated. Risk: older binaries requiring a ticket cannot read new pull files; use the updated CLI for the hook before writing them. Existing ticket confirmations retain their evidence-based meaning. Reviewed against the supplied base, isolating the feature delta against the merged main. No blocking findings.

- `9275103aae8dec99dcc2131b04c2acf55930a60c` core, CLI, docs
- `77aa0891b8a2286d14d389542dcf89b36c760bd2` one-click window and Questions link
- `07a488b3fe598e01f5109a11995f2c1c5744d80d` merge owner roles and reconcile checks
- `7755287a0a3603613abb988edb531ce6f5ce54bc` supporting links and repository named `pull`
