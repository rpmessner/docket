# docket-c9s.7: Work approvals say who raised the ticket (Labelled)

Captured: b0731817059d58c9b8c74145e63ee9b9914a483e 9d17e0ab498b718e45a94c36f01024fa30e23ac8

Commits on `feat/docket-c9s.7-origin`: `9d17e0ab` (feature), `854914f9` (clippy fixes; the capture predates it, and its only row change is a `match` replacing `.ok()`, same output). Final HEAD `854914f9a134aed3acf0b1093e7705825136c9eb`. Not pushed.

## What changed

- **Record.** Optional `provenance` front-matter map: `raised_by`, `source_kind` (`owner_chat`, `inbox_message`, `build_report`, `ticket`), optional `source_ref`, `raised_at` (UTC, ends in `Z`). Printed as one JSON-flow line after `stage`. The codec also reads the block form. Absent stays absent: `print(parse(x))` of a file without it is unchanged. New `docket_core::{Provenance, SourceKind}` in `crates/docket-core/src/provenance.rs`.
- **Validation** names the field: blank or multi-line name, unknown `source_kind`, non-UTC or unparseable `raised_at`, an absolute, `~` or `..` path as `source_ref`, a non-ticket-id `source_ref` for kind `ticket`, unknown keys, non-string values.
- **CLI.** `docket new --provenance '<json>'`, creation only (`update` rejects it as an invalid option). A bad value fails with `invalid --provenance: <field>: <reason>` and writes no ticket. It works with `--owner-request` too. The caller supplies raiser and source time; nothing is filled from the filing agent or the clock. `discovered_from` is untouched.
- **Row.** A ticket with provenance shows two aligned lines, grouped with no gap so each row is exactly one line (17px) taller: `Raised by  Sam · Dec 18` and `Source  Owner chat` (`Inbox message`; `Build report · relay-1.2` with the id in mono muted; `Ticket · <id>`). A ticket without it keeps the old `Origin` row (`From … · Your request · Filed Dec 18`) unchanged. Code: `raised()` in `crates/docket-window/src/go/view/context.rs`.

## Tests: red, then green

- Red before the change: `origin_context_labels_who_raised_it_and_from_what` and `origin_context_names_the_recorded_source_and_labels_the_filing_date` failed with `ParseError { field: "provenance", reason: "unknown field" }`. The codec and CLI tests did not compile or run (no `Ticket.provenance`, no flag).
- Green after: `provenance_round_trips_and_absence_stays_absent`, `malformed_provenance_names_the_bad_field` (`crates/docket-core/tests/codec.rs`); `new_stores_provenance_and_refuses_a_malformed_value` (`crates/docket-cli/tests/write.rs`: stores it, three malformed values refused with field named, no ticket written, `update` refuses the flag); `origin_context_labels_who_raised_it_and_from_what` (both widths: values and labels aligned, lines touch, no `Origin` label, no `Filed` on a ticket with provenance) and `origin_context_names_the_recorded_source_and_labels_the_filing_date` (old ticket still `Filed Dec 12`).

## Pictures (private headless Sway, made-up Relay data, 1198 dark and 658 light)

Before = main `b0731817` built separately; after = this branch. Same fixture; `launcher.json` was written only in the fixture home. `builds/docket-c9s.7/evidence/manifest.json` has absolute paths:

- `origin-1198-dark`: `~/dev/utils/docket/builds/docket-c9s.7/evidence/origin-1198-dark-before.png`, `…-after.png`
- `origin-658-light`: `~/dev/utils/docket/builds/docket-c9s.7/evidence/origin-658-light-before.png`, `…-after.png`

I looked at all four. Owner chat, Inbox message and build report rows show Raised by and Source aligned. The fourth, older ticket stays `Origin · Filed Dec 18`. No clipping at either width. The capture script and click helper are in my scratchpad, not the repo.

## Rollout: readers first

Readers and the writer ship in this one change. How other readers behave:
- **This build, paired or not:** parses and prints the key; `update`, `note`, `close` and the rest keep it, because they load and reprint the ticket.
- **Older docket (CLI, window or paired peer) reading a ticket that has `provenance`:** the codec rejects the file with `provenance: unknown field` (the red run above is that failure). `docket check` and any command loading that repository then fail on that ticket in the old binary. The Work approvals feed sends tickets as printed text, so an older window paired to a newer one fails to read a row whose ticket has provenance.
- **Mitigation:** nothing writes the key until a caller passes `--provenance`. Don't adopt the flag in skills until every paired machine and installed CLI runs this build. I did not edit skills or `docs/coordinator.md`.

## Report for skills to adopt

`docket new … --provenance '{"raised_by":"Nora","source_kind":"build_report","source_ref":"builds/relay-1.2/report.md","raised_at":"2026-12-16T15:20:00Z"}'`. Pass only what the caller knows; omit the flag otherwise. `source_ref` is an opaque turn id, an Inbox message id, a repo-relative report path or a ticket id.

## Review notes

- **Standards (fixed):** the gate's first run failed clippy on untyped `serde_json::Value`, wildcard matches and `Result::ok`, and the new test used `fs::write` and `from_utf8_lossy`. All fixed; the gate now passes.
- **Spec:** matches the Labelled picture except two things. (1) The Inbox line shows `Inbox message` without the subject shown in the mockup: reading the mailbox on each frame is I/O in the render path, and the design says the subject is optional context. A follow-up could pass a precomputed subject map to the row. (2) A ticket with provenance no longer shows the `From <ticket> · title` or `Your request` parts of the old Origin row, because the two lines replace it. `discovered_from` is still in the record. If the owner wants those kept beside Raised by, say so; it's a small change. Dates use the UTC day of `raised_at`.
- **Risk (persistence, wire format):** covered under Rollout. The remote `TicketRow` read model has no provenance field, so it doesn't change. `Ticket` JSON from `docket show --json` gains `provenance` only when present.
- **Overlap with docket-c9s.6:** its branch edits `crates/docket-window/src/go/view/context.rs` and `crates/docket-window/src/input_tests/new_decisions/context.rs`. I touched the same two files: `origin()` gets an early branch and a new `raised()` function; the test file gets a fixture helper, one new test and one changed assertion (`relay-2` to `relay-3` for the `Filed` check, since relay-2 now has provenance). Expect a textual merge in both.
- **Unverified:** live pairing between an older and a newer window (read from code and the red run only); Inbox subject rendering.

## Final gate

`cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-c9s.7 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` passed (exit 0) at HEAD `854914f9a134aed3acf0b1093e7705825136c9eb`; `builds/docket-c9s.7/gates.json` records that one command. The first gate attempt (at `9d17e0ab`) failed on clippy, shown above. No test sessions started. Gate terminals `t7s5` and `t7s6` have exited. Scratch Sway and Docket processes from the captures are gone.

## Try it

Native window; no preview unit, URL, database or walkthrough applies. Run a scratch checkout: file `docket new 'Add counts' --body … --provenance '{"raised_by":"Sam","source_kind":"owner_chat","source_ref":"turn-41","raised_at":"2026-12-18T09:00:00Z"}'`, open the window, then Review desk → Go approvals → Review work approvals. The row shows `Raised by Sam · Dec 18` and `Source Owner chat`; an older ticket shows `Filed <date>`.
