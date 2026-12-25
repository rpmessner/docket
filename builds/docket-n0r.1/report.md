# docket-n0r.1 report: one place answers which rules apply, and why

Branch `feat/docket-n0r.1-rules-answer`, passing HEAD `e21075ea3beef5d32ca527cd762f5dfa426f5f9a`. Not pushed.

## What changed

Commits (oldest first):
1. `2345e14c` test: baseline saved from today's code, before any change.
2. rules module; merge verdict and review route read it.
3. `e21075ea` `docket repo rules` command, fact helpers, tests, clippy fixes.

**Function** (`crates/docket-core/src/rules.rs`, pure, no IO):

```rust
pub fn answer(settings: &Settings, ticket: Ticket, pull: Option<&Pull>) -> Answer
```

- `Settings`: `go`, `design_pick`, `design`, `review`, `visual_skips_review`, `try_it`, `approve`, `checklist` (`Ticks` set plus `size_over`). `Settings::template(Production|Personal|Prototyping)` and `Settings::from_factory_type(owner_approve, review)`; the three templates are exactly the factory table's three rows.
- `Ticket`: kind, visual, hard_to_undo, in_epic. `Ticket::read(repo, ticket)` fills it from a stored ticket.
- `Pull`: facts `one_way`, `named_folders`, `new_dependency`, `size`, plus evidence `gate`, `review`. A `Fact` is `NotYet` (matches nothing), `Unreadable` (counts as a match) or `Known`.
- `Answer { start, start_why, design_pick, stages: [{stage, applies, why}], approval { owner_needed, because: [Why], review_needed, without_owner } }`. `Why { setting, value, risks: [{risk, hit}] }` names the rule that decided it.

**Moved behind it:** the typed merge verdict (`merge_types::verdict` now builds `Pull` facts and asks `answer` whether Approve is needed and what a merge without it rests on), and `needs_review` for `repo review-routing`. `Rule`/`changes_allowed` are gone.

**Command** `docket repo rules <ticket> [--pull <url>] [--json]`, read-only. With `--pull` it reuses the same `merge_evaluation` path as `pull show`; a pull request that cannot be read sets every fact to unreadable (so Approve is asked for). Null answer when the project's type or factory table cannot be read.

Example (form-engine, a prototyping project):
```
$ docket repo rules fe-033
Ticket fe-033, project type prototyping
Starts: OwnMark (epics cover their tickets)
  design          applies  Design always
  review          applies  VisualReview always
  try-it          applies  TryIt always
  merge-approval  skipped  Approve never
Owner's Approve: not needed
```
JSON (production, docket-n0r.1): `{"version":1,"project_type":"production","ticket":"docket-n0r.1","pull":null,"answer":{"start":"epic_mark",...,"approval":{"owner_needed":true,"because":[{"setting":"approve","value":"always","risks":[]}],"review_needed":true,"without_owner":null}}}`

**Consumer contract:** not changed. `consumer_contract.json` does not list `repo review-routing` or any `repo` subcommand, and nothing else reads this output yet.

## Evidence
- Baseline: `crates/docket-core/tests/fixtures/rules-baseline.txt` (222 lines: 216 verdicts = 3 types × 6 prior approvals × 3 gate states × 2 review × 2 change states, and the 6 stage routes), committed before the change. `pull::merge_types::baseline::todays_answers_are_unchanged` passed before and passes after.
- Tests: `rules::tests::*` (19: templates equal today's types, `templates_give_todays_answers`, every setting incl. go scopes, design pick, visual review switch, risky review/try-it, size limit and tick, unticked risks, unreadable counts as a match, not-yet is not a match, one-way/protected under Never, strictest wins, JSON shape); cli `repo_rules_agrees_with_review_routing_for_each_type`, `repo_rules_has_no_answer_when_the_type_cannot_be_read`; args case for `repo rules`. Existing `merge_types` and receipt tests unchanged and passing.
- Gate: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.1 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `gates feat/docket-n0r.1-rules-answer: ok` at `e21075ea`. This one run is also the recorded gate list.
- Tracked projects today (`repo review-routing`): dotfiles, skills, docket: production; form-engine: prototyping; foreman: unreadable (null). The baseline keys by type, not project.

## Spec versus code (today's code won)
1. Prototyping, visual change: review stage runs (blueprint, and spec decision 12), but the merge verdict does not need review evidence (`review_needed` follows the review setting alone). Kept as is.
2. Design applies to every visual ticket in the answer; today dispatch also judges whether a design round is needed. Not moved.
3. `hard_to_undo` on the ticket is always false (no such field exists yet); only the pull request's one-way mark counts. New-dependency and size facts are `NotYet` in the merge verdict (nothing reads them today), so they cannot matter under today's templates.
4. Under Approve = risky, decision 9's always-ask (one-way, protected folders) is not applied; it applies only to `never`, per the spec text. Risky uses the checklist ticks.
5. `settings_allowed` is not added (docket-n0r.2).

## Not moved (read this)
Only the merge verdict and review routing read `answer`. Go selection, design pick, try-it and dispatch's own stage routing still use their current code; they can read `docket repo rules` in later n0r tickets. Settings files are neither read nor written; settings come from today's type and factory table.

## Review notes
- Standards: clippy (pedantic, deny warnings), text guard and lint floor pass; new enums are exhaustive matches; checklist is a `Ticks` set (the bool-count lint). Fixed during review: wildcard match, `as` cast, `.ok()`, typed JSON in tests.
- Spec: decisions 4, 8, 10, 44-46 (46's new reason is n0r.2), 45 implemented; acceptance checks 1 covered by the baseline test. Strictest-wins is `because` listing every asking rule.
- Risk: the verdict path is the merge guard's input. Every baseline row is unchanged; the extra reads (`routing_policy`) are the same ones `review_routing` did before. Open: nothing Critical or Important.
- Unverified: `--pull` against a live pull request was not run (needs the forge); it shares `merge_evaluation` with `pull show`'s code path and is covered only structurally.
- Terminals started: `t824` (gate, exited 0). No test sessions.
