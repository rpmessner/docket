---
id: docket-583
title: "docket connect: foreman can refuse a line, and the spec's run table matches connect.rs"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-28
closed: 2026-12-28
close_reason: "Merged in #658: foreman's connection refusal contract"
---

## For you

When docket sends foreman something foreman can't read, foreman can say so instead of docket repeating it forever, and the connection spec matches what docket actually does.

## Why now

Foreman (t807) is building its connection slice against `docket connect` (#656) and found two gaps:

1. `docs/specs/foreman.md`'s run table ("A run, as docket sees it") has no offered → finished row, but `connect.rs` lets foreman decline an offered run with `finish stopped` or `finish failed` (added in docket-xsr's review round 1 to stop a slot leak).
2. `FromForeman` has no refusal. When docket sends a line foreman can't parse, or one that fails the schema, foreman can only log it and not acknowledge it, so docket repeats it forever. For a `hello` version foreman doesn't support, foreman can only close the connection, without saying why.

## Touches

- The run table in `docs/specs/foreman.md`: add offered → finished (stopped or failed) to match `connect.rs`.
- The wire types and the generated `connect.schema.json`: a foreman → docket refusal frame naming the line it refuses (its id where one could be read) and a reason (`unparseable`, `schema`, `unsupported_version`). Docket records the refusal and stops redelivering that line. A refused offer or answer must not leak a slot or leave a run waiting forever, so say what happens to the run.
- Connection tests for each refusal reason.

## Leaves alone

Docket's own refusals to foreman (z06's codes and the grant diagnostics), slot ranking and the approval reader.

## How to check

- A CLI fixture sends docket a foreman refusal for an unparseable line, a schema failure and an unsupported hello version. Docket stops redelivering, and `docket show <ticket> --json` shows why the run is stuck or ended.
- `connect --schema` and the pinned fixture match. Tell foreman (t807) the new schema commit; foreman doesn't rely on it until told.

## Risk or cost

It changes the wire schema foreman has pinned, so it must land as one announced schema change.

## Visual change

No

## Details

Raised by the foreman coordinator on 2026-12-28 while building fm-2hj against bae8a014.

## Notes
- 2026-12-28 docket: Backlog: Deferred by request
