## Summary

The build-slots live-week check (D14) and the README section for build slots, the last ticket of the build-slots epic. Docs only.

```text
notes/2026-12-27-check-build-slots-live-week.md   # the week's figures, commands and projection script
README.md#build-slots                             # guarantees, lending, total and project order, grants, history report
```

Week: from #456's merge (2026-12-20 16:01:42 UTC) to 2026-12-27 16:01:42 UTC, exclusive.

| Project | Slot-wait median | Slot-wait p90 | Under 10 min? | First-start Go → start p90 | Prior baseline |
| --- | ---: | ---: | --- | ---: | ---: |
| docket | 28 s | 4 h 2 min | No | 21.30 h | 13.2 h |
| skills | 0 s | 1 h 1 min | No | 21.90 h | 2.9 h |
| dotfiles | 1 s | 43 min | No | 9.23 h | 1.4 h |
| form-engine | 0 s | 23 s | Yes | 37.48 h | none |
| foreman | 2 s | 53 min | No | 24.15 h | none |

Four of five projects miss the 10-minute target. The prior baseline came from session logs with a different Go selection and percentile method, so the columns compare only roughly. Follow-ups: docket-nwi.63 (why the waits run long) and docket-nwi.64 (time window and project totals in `docket capacity report`).

Tickets: docket-nwi.22

## Try it

The spec's owner check for project order:

1. Open docket, choose **All projects** and open **Work approvals → Approved → In hand**. Find two projects with jobs marked **Waiting for a slot** and note their places in line.
2. Open **Projects** and drag the lower-ranked project above the other by its grip, or select its row and press **Alt+Up**. The order saves at once.
3. Back in the queue, after it refreshes, the moved project's waiting job should come earlier. Grants already given and running builds stay put. Move the order back if it was only for the check.

## Evidence

- The installed `docket capacity report --json`, run on a scratch projection of the history, gives every figure above; the note lists the exact commands and the 24 raw per-kind rows. A verifier confirmed that the note's tables match the report output: 24 kind rows, 5 project rollups and 5 first-start rows.
- No dependency, config or code changes: `git diff --exit-code` on Cargo.lock, Cargo.toml and deny.toml is clean.

## Merge Danger

**Door:** two-way

**Blast Radius:** docs

Documentation and one note only.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
