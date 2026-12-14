## Summary

A throwaway, read-only view of another machine's docket, to answer one question: is a window fed by Herdr's far commands fast enough to decide in? It is a separate GPUI example, not part of the normal window, and it cannot send any owner action.

```text
farview --machine work_mac --repo <checkout on the far machine>
  every ~10 s, or on Refresh: three far reads in parallel
    hc exec --on work_mac --json -- docket stalled --json        -> Go
    hc exec --on work_mac --json -- docket question ls --json    -> Questions
    hc exec --on work_mac --json -- gh pr list --json ...        -> Pull requests
  all three succeed -> replace the snapshot, show refresh time and age
  any fails         -> keep the old snapshot, show its age and the reason
```

```diff
 crates/docket-window/
+└── examples/farview/
+    ├── main.rs      # the window: three tabs, Refresh, machine name, timing readout
+    └── reader.rs    # far commands in, parsed snapshot or explicit failure out; fakeable
```

Also carries the remote-window ticket records (docket-4bo and its children), including today's two owner decisions.

## Try it

```sh
/home/rpmessner/dev/utils/docket-farview/target/debug/examples/farview --machine work_mac --repo dev/utils/docket
```

You should see `work_mac` and `REMOTE / READ ONLY`, three tabs, and under the machine name the last refresh in milliseconds and the snapshot's age. Today the Mac has no Go marks and no open questions, so only Pull requests has content. The real trial is after the guided Mac setup (docket-eol); docket-4bo.6 stays open until then.

## Evidence

- Timings from 21 real refreshes against `work_mac` (3 far commands each):

  | Command | Wall median / worst ms | Far median / worst ms |
  | --- | ---: | ---: |
  | `docket stalled --json` | 883 / 1150 | 869 / 1144 |
  | `docket question ls --json` | 138 / 179 | 124 / 143 |
  | `gh pr list --json …` | 521 / 648 | 508 / 613 |
  | Whole refresh | 884 / 1151 | |

- Tests (fake transport only, no live Herdr): exact read-only commands, anything else refused, bad or failed replies, link failure keeps the snapshot with its age, populated rows.
- Gate: `scripts/gate.sh` exits 0 on this branch merged with the integration branch (re-run by the coordinator).
- Gaps the installed far docket cannot fill are listed in `builds/docket-4bo.6/report.md`: full Go grouping, evidence contents, and a pull request list of its own.

| | |
| --- | --- |
| ![pulls](https://github.com/rpmessner/docket/blob/2fe8549022daa567500ba23a522f100411aab870/docket-4bo.6/pulls-1198.png?raw=true) Pull requests, wide: the one tab with live content | ![go](https://github.com/rpmessner/docket/blob/2fe8549022daa567500ba23a522f100411aab870/docket-4bo.6/go-658.png?raw=true) Go, narrow: empty on the Mac today |

Captures show this public repo's own pull request list read from `work_mac`.

**Not verified:** whether it feels fast enough with real content (the owner's call, after the Mac setup); behaviour on a real dropped link (tested with the fake only).

## Merge Danger

**Door:** two-way

**Blast Radius:** none

An example target and ticket files. The normal window, the CLI and their dependencies are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
