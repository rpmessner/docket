## Summary

`docket ticket-state` now reads the approval for the listed PR head, the merge blocker if there is one, and the machine's slot order. Human `docket stalled` prints only Stuck tickets and ends with `N stuck`. `docket stalled --json` still uses the existing tool report, byte for byte against the saved fixture. No window code changed.

Tickets: docket-boo.2

### States and JSON

All cases go through `docket_core::ticket_state::decide`:

| Evidence | State | Relevant JSON |
| --- | --- | --- |
| The listed head awaits Approve, including when an earlier approval no longer covers it | Blocked | `"reason":"Review the pull request","cause":{"kind":"pull","url":"https://github.com/example/alpha/pull/1"}` |
| An approved pull must wait for another ticket to merge | Blocked | `"reason":"Waiting for another ticket to merge","cause":{"kind":"ticket","id":"alpha-2"}` |
| The listed head is approved | Finishing up, then Stuck at two hours | `"reason":"Approved"`, with `started_at` set to the recorded approval and `age_seconds` set to its age. A known conflict adds `"conflict":true`. |
| The pull can merge without approval | Finishing up, then Stuck at two hours | `"reason":"Ready to merge"`, with `started_at` set to the opening time, when known. |
| A slot was granted but the build hasn't started | On deck | `"reason":"Starting","deck":{"kind":"starting"}` |
| A slot ran out unused | Stuck | `"reason":"Got a slot but didn't start"`, no deck place. |
| The ticket is in the line | On deck | `"deck":{"kind":"queued","place":2}`. A finishing job says `Continues a build`. |

`slot_order` is `fresh`, `unavailable`, or `not_configured`. An unavailable order gives no places. A matching PR hold stops blocking in the projection once the PR is approved. The hold file remains untouched. An unrelated wait still blocks.

Each project reports `github.status`, `github.last_observed_at`, and `github.age_seconds`. The reusable GitHub reader retains its last successful answer in memory and doesn't advance its merge-stall clock while the forge is unavailable. A cold CLI invocation reports `unavailable` with both time fields null. Home stores nothing on disk. The future window can retain the reader to display `Last read N min ago`; no window uses it yet.

## Try it


No app preview, database, or walkthrough for this CLI-only slice. In a terminal in a tracked project, run the worktree's `target/debug/docket ticket-state --json` to see PR reasons and machine-wide places. Run the same binary as `docket stalled` on a TTY to see only Stuck rows and the count. Use `--json` for the unchanged tool report.

## Evidence

- **December 26 replay.** Skills #386 (`sk-xr6.108`), #396 (`sk-04s.4`), #397 (`sk-xr6.112`), and #398 (`sk-4v2.2`) all return Stuck and `Approved 5 h ago` at 21:41 UTC. #398 appends `(conflict)`. None has an owner-wait cause. The fixture uses historical heads and stages from the saved build loops, opening times from the coordinator's GitHub extract, and the upper bound of the 16:40:30–45 UTC approval range recorded in the `docket-aub.1` research. It does not claim exact per-PR approval times or replay the receipt store itself.
- **On deck.** The scratch binary showed `alpha-1` at machine place 2 when reading only Alpha. That read created no slot history. The next real `docket capacity --json` recorded `beta-1`, then `alpha-1`. Reading Alpha again showed Starting. The same test aged the grants and verified Stuck with no place and unchanged journal bytes.
- **Pinned approval.** The compiled CLI test used a fake forge and a real scratch receipt. It checked owner wait, approved without deleting the hold, blocked by `alpha-2`, owner wait after a changed head, and a cold GitHub outage. A separate test double went fresh → unavailable → fresh and verified the retained age and frozen clock.
- **Legacy tools and read-only behavior.** `scoped_queues_share_one_observation_and_keep_repo_slot_order` compares `docket stalled --json` to `crates/docket-cli/tests/fixtures/unscoped-stalled.json` as bytes. The repeated-read fixture checks that `ticket-state` and human `stalled` leave the journal unchanged and issue no Herdr write commands.
- **Red then green.** The core PR tests first returned the build failure or failed to turn Stuck at two hours. The core slot test first returned Finishing up for a granted slot. The compiled preview first returned `unranked` instead of place 2. The historical fixture first printed bare `Approved`; the forge double first reported `unavailable` instead of the last reading, 240 seconds old. All now pass. The final focused run passed 10 core state tests, 62 CLI unit tests, 33 stalled tests, and 4 ticket-state integration tests. `docket check` in the main checkout was valid with zero errors and 11 ticket warnings.

The historical read-only filename scan `find ~/dev/utils/skills/.git/docket/approvals/rpmessner/skills/{386,396,397,398} -maxdepth 2 -type f | sort` was refused with `BLOCKED: docket-owner.py: Only the docket window writes approvals. The owner approves on docket's Pull requests tab.` I did not retry it. The coordinator supplied the source facts for the fixture instead.

### Joined with blocked causes (#641)

A ticket waiting for your Approve on a pull request now groups under that pull request in the blocked causes, with its project and URL, as Waiting for you. A ticket that depends on approved but unmerged work groups under the ticket it needs, which shows as Finishing up. No new GitHub read: the CLI test's fake forge saw exactly one listing. `docket stalled --json` is still byte-identical.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Read-only; `docket stalled --json` for tools is byte-identical. Human `docket stalled` now lists only Stuck tickets with a count. It takes no slot lock and authorizes no merge.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
