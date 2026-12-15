## Summary

Fixes the duplicate asks you noticed: a ticket that is only waiting for your Approve on a pull request no longer puts an entry under Your steps.

```diff
 a coordinator records why approved work is not building yet
-  docket hold T --waits-on owner --reason "waiting for your Approve on pull request 12"
-      -> creates a Your steps entry you then had to mark done by hand
+  docket hold T --waits-on https://github.com/OWNER/REPO/pull/12 --reason "..."
+      -> no step; the Go queue shows the ticket as held on that pull request;
+         the hold retires itself when docket next sees that pull request merged or closed

 wording that asks for a pull request approval or merge
-  accepted in an owner hold or in `docket step create`
+  refused in both, with the command above in the error; real owner steps are unaffected
```

The pull request on your Pull requests tab is the whole ask. Existing steps created the old way are left as history.

## Evidence

Nothing to try in the window: this removes something. After it is installed you should simply stop seeing "approve this pull request" under Your steps.

- **Before:** a hold worded "approve pull request 12" was accepted and created a step; a pull request URL was rejected as a hold target.
  **After:** `pull_hold_names_the_pull_without_a_step_until_merged_or_closed` and `pull_approval_is_not_an_owner_hold_or_step` pass (scratch repos, fake `gh`).
- `docket pull show --json` output is byte-identical with and without a matching hold, an unrelated hold, and a broken hold store, so the merge checks that read it are unaffected (verified after the approval cutover was merged in).
- `scripts/gate.sh` exits 0 at this head, which contains the cutover.

**Not verified / limits:**
- A hold retires when someone runs `docket pull show` on that pull request after it merges (coordinators do at close-out). If nobody does, the hold stays and still names the pull request; it does not clear on its own.
- An older docket rejects a hold on a URL: install before the first one is recorded.
- The matching sentence for the dispatch skill is routed to the skills coordinator separately.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

`docket hold`, `docket step create` wording check, and one extra call after `pull show`'s lookup.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
