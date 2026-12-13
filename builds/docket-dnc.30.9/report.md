# docket-dnc.30.9 — Approve finds the ticket

Branch `fix/docket-dnc.30.9-ticket-choice`, clean. Reviewed against `0c97dcb186e2b71bd5fe3f6e6ddcb44ee9fe2e40`. No install, push, PR or merge.

- `58507bee3dedd6d5dcb785685a1ba106aeb48aa6` — share `docket new` task defaults and check both new and existing pull confirmations against an open ticket under lock.
- `751fa741e41350f88300401fde54ccc776741715` — infer the ticket, show the destination or a focused choice, and handle task creation, failure and retry.

## Behavior

The same background `gh pr list` now requests `body,files`. A public cli/cli read confirmed `files[].path` and `changeType`. The first source with candidates wins: branch, title, description, then changed ticket paths. Repeated IDs collapse. One candidate shows its destination; several require a choice. No epic list. Closed-only matches explain the closure. An existing unanswered confirm on a closed ticket links to Questions rather than bypassing the duplicate guard.

For the #27 case, an absent `dot-7zo.15` qualifies only when the pull adds `tickets/dot-7zo.15.md` with the repo prefix. The row shows the new ID and the nearest open ancestor that will own the confirmation. One click writes on that ancestor. Without an open ancestor, the prompt explains why and requires an explicit new-ticket click, as t1 clarified. Cancel writes nothing.

The fallback creates a task with the pull title and URL, then publishes the accepted confirm. Both writes run off the UI thread. If only the first succeeds, the row names the task and says approval was not saved. Retrying in that window targets that task instead of creating another. The retry receipt is not persisted across app restarts.

## Captures (stub data)

- [Row before](evidence/row-before.png) → [row after](evidence/row.png): the description names `test-1.1`; the destination now appears beside Approve.
- [Click before](evidence/prompt-before.png) → [click after](evidence/prompt.png): an unrelated epic prompt becomes a saved approval on the named child.
- [No match](evidence/new.png): one explicit new-ticket option and Cancel.
- [Multiple matches](evidence/multiple.png): only the two distinct title matches appear.
- [New child](evidence/child.png): `test-1.15` will be recorded on `test-1`.
- [New top-level ticket](evidence/top.png): no local parent; creation requires confirmation.
- [Partial write](evidence/partial.png): `test-dqf` exists, approval failed, retry targets `test-dqf`.
- [Full window](evidence/full.png): three synthetic pull requests on workspace 15, silent. `ui state` verified scratch PID 2903365, alpha and `[7,27,28]`. Closed it and verified `/proc/2903365` absent. Hyprland showed only PID 2817922 with normal `/run/user/1000`, not `/tmp/choice.VaiE/run`. Interaction crops came from GPUI dispatch and the shot renderer; temporary capture calls removed.

## Verification

Before the fix, GPUI dispatch showed the epic prompt for a description match, ambiguous text published the first ticket, the fallback used an epic, and core accepted a ticket closed since display. The added-child regression initially picked the weaker title. All now pass. Tests also exercise source ordering, file change types, local prefix, closed-only inference, existing confirms, cancellation, write-lock failure and broken question storage followed by retry.

`scripts/gate.sh` exited 0 (`/tmp/choice.VaiE/final-gate`), including 71 window tests. `docket check`, `git diff 0c97dcb...HEAD --check` and both commit hooks passed.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 5 crates)
text guard ok (177 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.227s

OK
```

## Review

**Standards — Ready.** No blocking findings. The chooser uses the existing exhaustive approval machine and TABLE test. Core owns lock and task defaults. No new dependencies, protected edits or lint exceptions.

**Spec — Ready for Ryan to try.** No blocking findings against the brief, 22c and t1's refinements. Check a branch without an ID whose description names a local open ticket: its ID should appear beside Approve. Check a PR adding its own child ticket: both IDs should be visible. Real assent and merge are outside the build; no real repo approvals performed.

**Risk.** Only files returned by `gh` can establish an added ticket. Task creation and approval are separate writes. Choosing a new task for a PR adding a top-level ticket can leave two tasks after merge, hence the explicit prompt. The CLI and window suite exercised the shared constructor and the question tests verified stale-ticket rejection.

**Discovered work, not built:** Ryan could decide whether a confirm question may concern a pull request URL alone, without a ticket. This is a question-schema change and would remove the need for a placeholder task.
