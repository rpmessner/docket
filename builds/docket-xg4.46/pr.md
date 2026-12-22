## Summary

A pull request can now show a screen that did not exist before. Its Before cell may say `new`, and the Pictures list shows that change with a **New** label in its Before slot and **Open picture** for its After.

```diff
 design check, per change of the picked option
-  Before picture required
+  Before picture required, unless the cell says `new`
+    and no option filed a Before for this change
   After picture required
```

```text
Pictures list
  01 Run schedule     Before | After      Open comparison
  02 Run details      New    | After      Open picture
```

`new` is accepted only when the picked design has no Before picture for that change; a Before filed on another option still counts. An empty cell, `new` in place of a required picture, and a missing After still fail. The filing rules and the 16-picture limit are unchanged.

Tickets: docket-xg4.46
Design: docket-xg4.46 docket-q-c32a04d47c0ea57e b6ed6b5b56b9d09562e1487061236302518864576d843a680ffc85eb77807c3c New label
Visual change: docket-xg4.46/mixed-list: The new screen appears beside the existing comparison, with New in its Before slot and Open picture for its After.
Visual change: docket-xg4.46/all-new-list: An all-new pull request lists every change and opens each After without asking for a Before.

## Try it

After this merges and is installed, open a pull request card whose table marks a change's Before as `new`. The card offers **View N changes**. The list shows that change with **New** on the left and its picture on the right. **Open picture** opens only the After. Before this change, the same card said "missing Before" and Approve was blocked.

## Evidence

- **Before:** on `main`, an all-new pull request card is blocked with "missing Before" on every change, and a mixed one cannot list its new screen.
  **After:** both lists open. Each final After matches the picture you picked with zero differing pixels. Captures use made-up data (a fictional Relay project) in a private headless window.
- **Pictures that don't match the design still open, as before.** A pull request whose picture keys don't match its approved changes shows **View 4 pictures** on both `main` and this branch. It opens them one at a time with "No complete Before / After rows. Showing single pictures.", and Approve stays blocked.
- **Tests:** a check-body test failed on `main` with `test-1/badge: Before: missing` and passes here. Refusals for a shared Before and a missing After pass. Window row tests cover all-new, mixed and repeated capture widths, plus the unmatched-key case.
- **Real draft:** the phone inbox draft's seven-row table (docket-1ph.4) gives seven `Before: missing` gaps with today's CLI, and `{"version":1,"complete":true,"gaps":[]}` with this one.
- **Gate:** the final gate passed at `1ba2dc9c`, including the merge-approval policy replay. Because of machine load, that replay's own timeout was raised to 1,800 seconds; it took about 9 minutes.

Captured: 55b1b39a69c76835d2183edd9acc6d1a406de80d 1ba2dc9c87c6024d89dd7a63b7df842d349c10de

## Merge Danger

**Door:** two-way

Only the check-body rule and the Pictures list change. No stored record, JSON shape, approval receipt or merge rule changes.

**Blast Radius:** small

A pull request that used to be blocked for a missing Before on a new screen becomes approvable. Approval still reopens every required capture under the locks.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
