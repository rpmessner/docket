# What should Approve write?

The owner chose B in docket-q-88a102cd1dc3aebb: "One record for every pull request approval".
Use one receipt format, keep the two storage locations and give both guards one
live `docket pull show <url>`.

## Contract for the guards

Run the trusted installed `docket pull show URL --json` in the uniquely resolved
configured checkout, with the same trusted config, Git and data roots. Resolve
one literal GitHub pull target to its exact canonical HTTPS URL. Require one
matching origin (canonical checkout path; repos wins over watch on overlap).
Refuse watch-only until both guards pass identical exact-version tests.

Require exit 0 and stdout containing exactly one JSON object with exactly these
six top-level keys (order immaterial, no duplicates). This is the only allow:

```json
{"version":1,"pull":"https://github.com/demo/alpha/pull/7","head":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","approved":true,"approved_at":"2026-12-14T15:00:03Z","reason":"owner_approved"}
```

`approved_at` is the owner's approval time for the live open head in RFC 3339 UTC.
It is `null` whenever `approved` is false, even if an older head has a receipt.
The timestamp is metadata, not an independent grant of approval.

Require integer 1, exact target URL, 40 lowercase hex characters equal to the
single literal `--match-head-commit` argument, boolean true and the exact reason.

**Settings allowed (docket-n0r.3).** A third allow, for a project that follows its
settings: `"approved":true`, `"approved_at":null`, `"reason":"settings_allowed"`, the same
six keys and pin rules; only the human `pull show` text names the setting and risks checked. Docket gives it only when the stricter of the ticket's rule
copy and the saved Approve setting allows the pull request at the pinned head. A guard
that does not accept the reason keeps refusing it.

**Records only (docket-0my).** A second allow, opt-in per project
([decision 13](docket.md)): `"approved":true`, `"approved_at":null`,
`"reason":"records_only"`, same pin rules. Docket gives it only for an open pull
request into the resolved work branch whose complete file list at the live head is
under `tickets/` or `builds/` with passing required checks, where cached
`origin/<default>:docket.toml` sets `records_merge = true`. A guard that accepts
only `owner_approved` keeps refusing it; nothing loosens until the guards change.
A guard that accepts it must also require `approved_at` null. GitHub's file
listing carries no head, so it is read after the head: a push that moves the
head away and back while the list is read is not detected; any other push fails
the pinned merge.
Docket checks live GitHub URL, OPEN and head and validates the owner's window
receipt at that key. Permit only an immediate server-pinned merge. Reject missing
or duplicate pins, deferred merges and any route without server enforcement.
If a push wins, GitHub must refuse; never retry without a fresh check and pin.

Exit 0 with `approved:false` (missing, stale, closed or unconfigured) refuses.
Unknown head is null. Lookup, validation or transport failures exit nonzero.
Refuse every other result including old nested verdicts, malformed output,
timeouts and failed commands or hooks even with empty stderr. No fallback to
questions, notices, cached rows or legacy receipts. Pause merges throughout
installation and rollback; resume only after both active paths pass comparison.

## Cutover (docket-of9)

Owner decision docket-q-99f1a8141e5d3755: “Fine: approvals live on the pull request card only”.
In either mode **Approve on Local** publishes one receipt for the displayed URL and head,
then sends `[docket pull] Approved. Verify: docket pull show <url> --json` using
the existing route. No new Answered card, no reopen, no conversion or dual write.
Existing questions and watched files remain readable as history. Open pulls ask
again even if an old acceptance names the current head. Send back is independent.

Retired v2 receipts stay on disk and never authorize or block an approval. If one
occupies `HEAD.json`, Approve saves the local v1 receipt beside it as
`HEAD.local.json` under the same lock and with the same exact-head checks.

The executable deployment model is `crates/docket-core/tests/cutover.rs`.
These are installation phases, not a runtime fallback or a new settings file.

| Phase | Window writes | Docket reads for open pulls | Shell and Pi may merge |
| --- | --- | --- | --- |
| Legacy | question or legacy watch | legacy | pinned tracked question only |
| Paused | old until replaced, then v1 | installed version | nothing; coordinator freezes merges even if an old hook would allow |
| Tracked | v1 | v1 | pinned tracked v1 only, after both guards verified |
| Both (future) | v1 | v1 | pinned v1 for either mode after watch parity and activation |

Stage all three releases and verify readers before changing the writer. Merge
release PRs at their approved heads under the old installation before activating
any component. Pause, install docket and both guards together, rerun verify-merge,
then resume tracked merges only. On failure or rollback stay paused. An older
question may still satisfy an old hook; never use it as a fallback after cutover.

## Historical slice 1: read only (docket-uj3)

`pull show <url> --json` keeps the legacy watched fields, including `approved`.
The new `verdict` object has the five fields below. Its `approved` is true only
for `owner_approved`. It can disagree with the outer `approved` in either direction.
Neither guard consumes it yet. Approve still writes the two old formats.

Resolve the configured GitHub origin across `repos` and `watch` by canonical
checkout path, preferring `repos` for the same path. Two distinct matches are
ambiguous. No match gives `unconfigured` without contacting GitHub. For one
match, request `url,state,headRefOid` live. Never use a cached head.

Only `HEAD.json` for the live head is a candidate. Correctly keyed older heads
are history (`stale` if there is no current record). Check every sibling: a
second claim for a head or a content/filename mismatch is ambiguous. Bad files,
symlinks within the store and unknown versions fail closed. No receipt means
`missing`, even with a valid question. Lookup or validation errors return nonzero;
known negative answers (missing, stale, closed or unconfigured) return zero.
`head` is null when lookup fails. Invalid legacy data still fails the old read.

Slice 2 must coordinate protected directories, publication, both guards and
the final output contract before switching. The rest describes the design.

## What the button did before cutover

At `a2617f6`, `crates/docket-window/src/pulls.rs` routed one click two ways.
PR #174 (docket-of9) replaced both paths with the receipt above. PR #237 (docket-4kb.13)
shortened the local card action to **Send back**. The menu still says **Send back for a fix**.

```text
Approve on Local ┬─ repos → create or accept a confirm question → question ID notice
                 └─ watch → publish local JSON → pull URL notice
Send back for a fix ──────→ separate request for this head → delivery result
```

At that revision `pull show` read only the watched receipt. The shell hook resolved
`repos` and read `question ls --json`. Pi ran that same hook. Like
`Question::approves`, the Python check requires `confirm`, `answered`, `accept`
and exact URL membership in evidence. It doesn't check `pull` or read watched
receipts. A ticket question can carry that evidence too.

Both options start **after docket-fq7**. Approve binds the displayed full commit
ID to the final accept entry or watched receipt. A different head, even a clean
base update, needs another click. Headless records count only for already merged
history. The old hook cannot enforce this. Don't wait for this decision to fix it.

### Historical readers between docket-fq7 and docket-of9

For the same URL, an older headless acceptance and a later acceptance for head H
can coexist. `Questions::list` returns both. Activity (`accepted_pull`) sees both.
For an open pull at H, only the second passes `approves(url, H, false)`. Readers
check for any match, not exactly one record per URL. For merged history at H,
`approves(url, H, true)` accepts both; only the second proves which head was approved.

`pull show --json` reads neither question. `approval_store: "watch"` identifies
its top-level local receipt lookup, not the separate live `verdict`. After merge it still
returns `approved: false` without a watch receipt and `approved: true` with one.
That field does not establish that the merged head matched the receipt.

## Two choices for the same click

| | A. Keep two formats, rejected | B. One pull receipt, chosen |
| --- | --- | --- |
| Approve in `repos` | Create or reuse a pull confirmation under the Git common directory. Require `pull=URL`, exact URL in evidence, `kind=confirm`, `status=answered`, `answer=accept` and a replayed final owner `accept` with `at` and `head`. Reopening removes permission. | Publish a receipt under `<git common dir>/docket/approvals/`. Linked worktrees share it. No question or generic answer. |
| Approve in `watch` | Keep `$XDG_DATA_HOME/docket/pulls/OWNER/REPO/N/HEAD.json`. Require the same confirmation fields, `evidence=[URL]`, `approved=true`, `by=owner`, `source=window`, `at` and `head`. | Publish under `$XDG_DATA_HOME/docket/approvals/`. Never touch the watched checkout. |
| Existing decisions | Keep valid fq7 records. Stop reusing ticket questions even for one URL. Show those as history and offer a fresh pull confirmation. | Leave both old formats readable as history only. Ask again on every open pull without a new receipt. No conversion or dual writes. |
| Owner trade-off | Keep question history, reopen and ID notices. Maintain two readers and writers. | One writer and validator. Send URL notices for both. New approvals leave Answered and lose question reopen. |

B stores `OWNER/REPO/N/HEAD.json` under either root. Its entire contents are
`{version:1, pull:URL, head:HEAD, by:"owner", source:"window", at:timestamp}`.
Check URL and head against the path, require the exact constants and a valid
timestamp, and reject unknown fields. Only the Pull requests action may
write it. Publish atomically once per key before notifying. Protect both roots
with the owner file guards. As today, this trusts the local installation and
files. A role label is not a signature.

In both options keep `pulls/decision.rs` and [decision 38](docket.md) for Send back.
PR #187 (docket-1cb) added missing design evidence to the reasons for **Send back**.
For a failed check, conflict or evidence gap, save `sent-back/OWNER/REPO/N/HEAD.json`
with the details, time and delivery result. Notify the coordinator after saving. Retry updates delivery for the same
head. This neither grants nor revokes approval. A fix that moves the head always
needs approval again.

## Original proposal: one merge check for either choice

```text
Claude or Pi → shared shell hook → resolve literal target and unique configured origin
             → docket pull show URL --json → live GitHub URL, state and head
                                         → core validates A or B for that exact key
             ← compare verdict, target and command pin → immediate server-pinned merge or stop
```

The CLI checks the exact open URL and head on GitHub, not a cached row. Core
validates the local record. Require the same unique configured checkout in hook
and CLI. Prefer `repos` on overlap. Never fall back to another store.

A unique `watch` match takes the same pinned path as `repos` only after both
guards pass the same exact-version tests. Until then both refuse watch-only
targets even with a receipt. Keep the receipt for owner history.

PR #174 (docket-of9) replaced the proposed diagnostics below. `docket pull show URL`
prints the URL and verdict, for example `Not approved: head changed`. Use `--json` for the live head.

For either format, the proposal was to print `Approved by owner for <head>` or, for example,
`Not approved: head changed from <old> to <head>`. Report missing, headless,
reopened and closed decisions separately. This answers only the owner check,
not whether checks pass. Proposed positive `--json` result:

```json
{"version":1,"pull":"https://github.com/demo/alpha/pull/7","head":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","approved":true,"reason":"owner_approved"}
```

Return `approved:false` with a specific reason for a known refusal. Fail nonzero
on lookup, replay, validation or transport error. Both guard paths require exit
zero and exactly the positive schema above for an open pull. Match the canonical
URL exactly and the live 40 lowercase hex head to a single literal
`--match-head-commit` value. Refuse missing or duplicate pins, unknown versions,
timeouts, malformed replies, deferred merges and any path without server-side
head enforcement. GitHub must reject the merge if a push wins the race. Pi must
block hook failures even with empty stderr. No fallback to old JSON, question lists,
notices or exit status alone.

For either choice, pause guarded merges during cutover. Upgrade readers before
writers, update coordinator instructions and both guard installations together.
Resume only after `verify-merge` agrees across core, CLI, Python, shell and Pi
on both modes, including wrong URL, stale head, old data and failed reads.
On rollback stop merges rather than restoring a weaker reader.

Owner decision docket-q-1b583f2a2b3d15ba: Approve stays local. For a pull on
another machine, click **Approve on Local** in the window running on that machine.
Its local window is
the only writer of the v1 record and its merge guard checks that record there.
Never copy approvals between machines. [Remote R11](remote.md) permits Send back,
not approval. The owner flag is a role assertion, not proof of a click. Paired,
user-present proof is deferred to docket-vbl; no new source or guard verdict is
accepted here.

## Why refuse words in questions?

`question new` refuses a GitHub pull URL in title, ask or evidence combined with
whole-word `merge`, `approve`, `land` or `ship` in title or ask, ignoring case.
It steers agents away from duplicate merge asks but can reject legitimate work.
Neither option needs it for authorization. A requires a pull subject and a
window-bound head. B ignores questions entirely. Keep the filter, refuse
`--pull` and require `--ticket`.

## Owner decisions for docket-w6z

| Question | Recommendation | Owner answer |
| --- | --- | --- |
| One record or two? | B removes question replay from merge approval. | One record, docket-q-88a102cd1dc3aebb. |
| Accept watched approvals? | Yes, after both paths pass identical exact-version tests. | Yes, on that condition, docket-q-cf8903288794d3be. |
| Keep the word filter? | Yes, to prevent duplicate asks. | Keep it, docket-q-0aaf023751e6a369. |
