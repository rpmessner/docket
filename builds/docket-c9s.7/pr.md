## Summary

Each Work approvals row says who raised the ticket, from what and when, on two aligned lines. Tickets without a record keep today's Origin row.

```diff
-Origin     From owner chat · Your request · Filed Dec 18
+Raised by  Sam · Dec 18
+Source     Owner chat            (Inbox message / Build report · relay-1.2 / Ticket · <id>)
```

Tickets: docket-c9s.7
Design: docket-c9s.7 docket-q-46f8a3b94817178d b4df80642a5c17941a8d5614209d5da2aab0151b59cd3bdb1aad8533c3c764ca Labelled
Visual change: docket-c9s.7/origin-1198-dark: Rows with a record show aligned Raised by and Source lines; the older ticket keeps Filed Dec 18.
Visual change: docket-c9s.7/origin-658-light: The same rows in the narrow light window.

- **Record:** an optional `provenance` front-matter map (`raised_by`, `source_kind` of `owner_chat`, `inbox_message`, `build_report` or `ticket`, optional `source_ref`, `raised_at` in UTC), in `crates/docket-core/src/provenance.rs`. Absent stays absent.
- **CLI:** `docket new --provenance '<json>'`, at creation only. A bad value fails with `invalid --provenance: <field>: <reason>` and writes no ticket. The caller supplies the raiser and time; nothing is filled from the filing agent or the clock. `discovered_from` is unchanged.
- **Row:** `raised()` in `crates/docket-window/src/go/view/context.rs`; one line taller per row with a record.

## Try it

`docket new "Example" --type task --parent <epic> --body "<approval parts>" --provenance '{"raised_by":"Sam","source_kind":"owner_chat","raised_at":"2026-12-18T15:00:00Z"}'`, then open Work approvals: the row shows Raised by Sam · Dec 18 and Source Owner chat.

## Evidence

Tests, red before the change (the codec rejected `provenance` as an unknown field; the flag didn't exist), green after:

- `crates/docket-core/tests/codec.rs`: `provenance_round_trips_and_absence_stays_absent`, `malformed_provenance_names_the_bad_field`
- `crates/docket-cli/tests/write.rs`: `new_stores_provenance_and_refuses_a_malformed_value` (three malformed values refused with the field named, no ticket written, `update` refuses the flag)
- `origin_context_labels_who_raised_it_and_from_what` (both widths) and `origin_context_names_the_recorded_source_and_labels_the_filing_date`

Pictures are from the real build in a private headless Sway with made-up data.

Captured: 0456d745106f3dd46257d12b013cb8b2dca4ce0b c8dce46ee998d3bff1a64a276912223b26ed064e

Final gate: `scripts/gate.sh` through `closeout.py gate`, passing at 1312938f.

## Merge Danger

**Door:** two-way

**Blast Radius:** tickets

An older docket (CLI, window or paired Mac) rejects a ticket that has `provenance` with "unknown field". Nothing writes the key until a caller passes `--provenance`, so skills shouldn't adopt the flag until every installed docket runs this build.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
