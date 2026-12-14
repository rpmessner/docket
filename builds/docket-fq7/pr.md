## Summary

An Approve covers the version of the pull request you looked at and nothing later. Before, the approval record named only the URL: pull request 67 still carried an Approve from when it held one change, about sixty merged pull requests ago, and it would still have counted.

```text
pressing Approve            records the head commit the window was showing

is this pull request approved?
  last history entry is "accept" with head == the pull request's current head    yes
  the head moved, even by a clean update from the base branch                    no    (your answer: any change asks again)
  an old approval with no head recorded, pull request still open                 no
  an old approval with no head recorded, pull request already merged             yes   (history stays true)

Pull requests tab, head moved after you approved
  "Approved at an earlier version · 3 new commits"   with Approve again; counts as waiting on you (badge, one notice)
  the count comes from GitHub; if it cannot be read: "changed since you approved", never a guess

watched repos               the same rule; one approval file per head, old files still read
```

**This does not yet stop a stale merge.** The two merge guards live in the dotfiles and skills repos and still check only the URL. Their coordinators have the rule and proposed patches. Until both change, docket shows the stale state correctly and the guards would still let an agent merge it; that is no worse than today.

## Try it

After the coordinator installs this: approve any open pull request on the Pull requests tab, then have a commit pushed to it. The row changes to **Approved at an earlier version · N new commits**, the tab counts it as waiting again, and **Approve** is offered again.

## Evidence

- Predicate table through record replay: same head, moved head, merged without a head, open without a head, wrong URL, reopened and approved again.
- Rendered tests at 658 and 1198: refresh, stale, approve again; one notice per invalidated approval, none on later refreshes.
- `verify-merge` comparison against today's guards (temporary home, stub `gh`): exit 1 with **12 discrepancies, all expected**: 1 moved head and 11 approvals without a head that the guards still allow and docket no longer does. Nothing else differs. It returns to 0 when the guards adopt the rule.
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

Made-up data, offscreen captures (new state):

| Wide | Narrow |
| --- | --- |
| ![wide](https://github.com/rpmessner/docket/blob/16e1440a17a40978700790890afd066e98e1ff03/docket-fq7/watch-earlier-1198.png?raw=true) "Approved at an earlier version · 3 new commits", 1 waiting, Approve offered again | ![narrow](https://github.com/rpmessner/docket/blob/16e1440a17a40978700790890afd066e98e1ff03/docket-fq7/watch-earlier-658.png?raw=true) |

**Not verified:**
- No real approval, merge command or GitHub call was made.
- The guards are unchanged, as above.
- A docket older than this one cannot read a question whose history carries the new `head` field: its question list fails for that checkout. Every machine that reads the same question records must be updated before one of them writes an approval.

## Merge Danger

**Door:** one-way

Once an approval with a head is written, older dockets cannot read that repo's questions; going back means removing the field from those records by hand.

**Blast Radius:** large

Every pull request approval in every repo. After install, each open pull request you approved earlier (including 67) shows as needing your Approve again. The guard changes must come after this is installed, not before, or every merge is refused.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
