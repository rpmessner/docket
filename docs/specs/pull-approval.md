# What should Approve write?

Draft for docket-w6z. I recommend one receipt format, two storage locations and
one live `docket pull show <url>`. Keeping both formats saves a migration but
leaves two approval rules to maintain.

## What the button does now

At `a2617f6`, `crates/docket-window/src/pulls.rs` routes one click two ways:

```text
Approve on Local ┬─ repos → create or accept a confirm question → question ID notice
                 └─ watch → publish local JSON → pull URL notice
Send back for a fix ──────→ separate request for this head → delivery result
```

`pull show` reads only the watched receipt. Claude's enabled shell hook resolves
`repos` and reads `question ls --json`. Pi runs that same hook. Like
`Question::approves`, the Python check requires `confirm`, `answered`, `accept`
and exact URL membership in evidence. It doesn't check `pull` or read watched
receipts. A ticket question can carry that evidence too.

Both options start **after docket-fq7**. Approve binds the displayed full commit
ID to the final accept entry or watched receipt. A different head, even a clean
base update, needs another click. Headless records count only for already merged
history. The old hook cannot enforce this. Don't wait for this decision to fix it.

## Two choices for the same click

| | A. Keep two formats | B. One pull receipt, recommended |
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
Failure or conflict → save `sent-back/OWNER/REPO/N/HEAD.json` with checks,
conflicting base, time and delivery → notify. Retry updates delivery for the same
head. This neither grants nor revokes approval. A fix that moves the head always
needs approval again.

## One merge check for either choice

```text
Claude or Pi → shared shell hook → resolve literal target and unique configured origin
             → docket pull show URL --json → live GitHub URL, state and head
                                         → core validates A or B for that exact key
             ← compare verdict, target and command pin → immediate server-pinned merge or stop
```

The CLI checks the exact open URL and head on GitHub, not a cached row. Core
validates the local record. Require the same unique configured checkout in hook
and CLI. Prefer `repos` on overlap. Never fall back to another store. Deny
watch-only targets unless the owner explicitly extends hook policy.

- If enabled, a unique `watch` match takes the same pinned path as `repos`.
- If disabled, show `approved:false, reason:watch_not_allowed` even with a
  receipt. Keep the receipt for owner history. Both hooks refuse before merging.

For either format, print `Approved by owner for <head>` or, for example,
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

Far pulls stay read-only until [remote R11](remote.md) ships the action. Send
machine, checkout, URL and displayed head with the owner's intent. The far side
rechecks the open pull and action eligibility, writes A or B there once and
notifies there. The merge guard runs there too. Never copy approvals between
machines. B needs R11's two writers replaced before enabling far clicks.

## Why refuse words in questions?

`question new` refuses a GitHub pull URL in title, ask or evidence combined with
whole-word `merge`, `approve`, `land` or `ship` in title or ask, ignoring case.
It steers agents away from duplicate merge asks but can reject legitimate work.
Neither option needs it for authorization. A requires a pull subject and a
window-bound head. B ignores questions entirely. Keep the filter to redirect
merge asks to Pull requests, or remove only the wording check and allow those
ticket questions without granting permission. Still refuse `--pull` and require
`--ticket`.

## Owner decisions

1. Should both checkouts write B? I recommend yes if losing question reopen and
   asking again on open pulls are acceptable. Otherwise keep A behind the same command.
2. Should the guards accept watched approvals? I recommend yes, only for an explicit
   unique watch match after both guard paths pass the same tests. Otherwise deny them.
3. Keep the word filter? I recommend yes to prevent duplicate asks. Remove it only
   if blocking legitimate questions costs more than the extra asks.
