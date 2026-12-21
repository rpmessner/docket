# docket-79v.1 — ready for coordinator review

Branch `feat/docket-79v.1-ticket-form` in `/home/rpmessner/dev/utils/docket-ticketform`, clean. `git merge origin/feat/docket-dnc.37.3-split-desk` reported already up to date (local tracking ref `c97e4ad283d778c0daca5cf33da11e0f904546dd`). No push, PR, live owner action or ticket status change. No child terminals or scratch windows to retire.

- `0b0183f33fdd0424cedeef7e2274154965a016dc` — explain missing answers on stale approvals.
- `0d1eafde8426bb804f24ff9fd64d982c1c2210cc` — short forms, Specified, show JSON, repair text, tests and docs. README changes confined to lines 296–310 in this branch (formerly 296–305).
- `e46a56d6d0909c3c82eb573c541147775155f0c9` — guard Specified on approved edits.

## Filing and pickup

Short = For you, How to check, Visual change. Extra = Why now, Touches, Leaves alone, Risk or cost. An included optional heading still needs an answer, once, in its original position.

| Type | Short | Full | Full minus Visual change |
|---|---|---|---|
| bug, chore | accept | accept | missing Visual change |
| feature, task, epic, decision | missing all four Extra, in order | accept | missing Visual change |

| Answer | No design label | With design label | Pickup after Go, otherwise free |
|---|---|---|---|
| No | accept | refuse | unclaimed |
| Yes | refuse | accept | needs_design without a pick |
| Specified + quote | accept | refuse | unclaimed |
| Specified alone, blank, hidden, fenced or unquoted continuation | refuse | refuse | no valid filing |

Example section:

```markdown
## Visual change
Specified
> Move it left.
> Keep the colour.
```

`docket show ID --json` adds two top-level fields, not a nested object. Examples (fragments):

```json
{"visual":"specified","visual_quote":"Move it left.\nKeep the colour."}
{"visual":"yes","visual_quote":null}
{"visual":"no","visual_quote":null}
{"visual":null,"visual_quote":null}
```

Last row: missing, duplicated or malformed visual answer. `proposal_complete` checks the whole form including label agreement. Neither field is an approval. No changes to ready, pull show or guard paths. Design pickup is already label-driven; no new dispatch state. The marker does not authenticate authorship or grant Go.

After Go, edits can change the quote, use unrelated labels, switch away from Specified, or leave unrelated historical gaps. Body/label edits resulting in Specified must have a quote and no design label. This also rejects changing a design-labelled ticket to Specified without correcting labels. Notes, parking, closing and status-only changes do not trigger this extra check. No migration.

## Evidence and review against c97e4ad

- Red first: `input_tests::scope_card::unseen_changes_refuse_new_and_legacy_approval` failed on `Approve atlas-54` after removing How to check on disk. The locked stale-row guard returned generic Review before form validation. Both New and legacy now report the list was out of date and name How to check in the existing Not saved notice; neither grants Go. Stale only still says Review. Incomplete on load already shows Missing and withholds Approve. CLI `go --owner` already named gaps (scratch test `hand_written_waiting_rows_warn_and_refuse_until_repaired_with_notes`).
- Red: `required_headings_by_type` reported four extra gaps for a bug; `visual_by_label` rejected the quoted answer. `retry_from_stderr_for_child_of_approved_epic` printed seven headings; `short_form_repair_and_visual_pickup` got null instead of no. All green after changes.
- Standards: fixed untyped JSON test reads and struct field ordering during focused lint. No new dependency, lint exception, unused helper, needless kit qualification or lifecycle change. Ready.
- Spec: all rows above covered by core and/or scratch CLI tests. Window uses existing notice with no new control. No open findings.
- Risk: important finding fixed in `repository/write.rs`: approved edits skipped proposal checks. Reproduced `update --labels design` exiting 0 on an approved Specified ticket. `approved_visual_edits_guard_only_the_specified_contract ... ok` now checks both directions, empty quote, allowed legacy edits and unchanged store on refusal. `all_grants_recheck_reviewed_work_and_refuse_mixed_batches_atomically ... ok`. No second read outside the lock. Only show has extra JSON keys; `short_form_repair_and_visual_pickup ... ok` checks all three pickups and absence of both keys in ready. Public Rust `Verdict` now includes visual and `Incomplete` carries diagnostic context; workspace callers compile. No open Critical or Important findings.

## Final gate

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exited **0** on e46a56d. Full log `/tmp/d79v1-gate.log`. Workspace Rust results: 952 passed, 0 failed, 0 ignored. Format and warnings-denied Clippy passed. The CLI tests also printed missing-evidence/recommendation warnings, not compiler warnings.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (961 tests, 0 expectations)
Ran 10 tests ... OK
Ran 3 tests ... OK
```

`git diff --check` clean. Main checkout `docket check`: valid, no errors, 42 existing warnings (unpublished records and legacy approval issues, none for 79v).

## Try it

In the worktree, `target/debug/docket new --help` shows the short-form rules and quote syntax. For repeatable scratch-store demonstrations without contacting a live window:

```sh
cd /home/rpmessner/dev/utils/docket-ticketform
export CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3
nice -n 19 cargo test -p docket-cli --locked --test work_approval
nice -n 19 cargo test -p docket-window --locked unseen_changes_refuse_new_and_legacy_approval
```

Expect seven CLI tests passing and one GPUI test passing. The latter presses Approve against a changed ticket, checks the visible reason and absence of Go, then repairs and approves. No web preview, database, recording or walkthrough applies to this native test.

## Not verified

No manual live-window check, external skills launcher/publish run, remote fetch or authorship verification. Followed the standing ban on `docket question` against the real checkout; used the ticket, brief and coordinator confirmations for the decision. Publication and integration remain with the coordinator.
