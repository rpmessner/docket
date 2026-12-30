## Summary

The number on Local, and on each project, now counts only the questions All decisions shows. Questions set aside with Not now stop counting. Clicking Local while it shows a number opens All projects, so a question in another project can be found. No control is added.

```diff
 questions.rs
-  waiting_count = questions.filter(waiting)        # Open or SetAside
+  waiting_count = questions.filter(open_decision)  # Open only, same as All decisions
   waiting(...)                                     # unchanged: a set-aside question still counts as unanswered on its ticket
 machines/view.rs
   Local rail button (now from the shared kit)
+    on click, with a count: select All projects → All decisions
```

Tickets: docket-wt0

## Try it

Select a project with no open questions while another project has one. Click Local: the other project's question shows in All decisions. Choose Not now: with nothing else waiting, Local loses its number. Answer it under History > Set aside, then reopen it with Change answer: the number comes back.

## Evidence

Offscreen captures of the same made-up two-project fixture (alpha and beta).

Before, one set-aside question: Local shows 1 and All decisions is empty ![before](https://github.com/rpmessner/docket/blob/f18662050c7ef59fd8fe12318f5f02951732838b/docket-wt0/extras/build-local-set-aside-before.png?raw=true)
After: Local shows no number ![after](https://github.com/rpmessner/docket/blob/f18662050c7ef59fd8fe12318f5f02951732838b/docket-wt0/extras/build-local-set-aside-after.png?raw=true)

Before, alpha selected with a question in beta, after clicking Local ![before](https://github.com/rpmessner/docket/blob/f18662050c7ef59fd8fe12318f5f02951732838b/docket-wt0/extras/build-local-click-before.png?raw=true)
After the same click: All projects, with beta's question in All decisions ![after](https://github.com/rpmessner/docket/blob/f18662050c7ef59fd8fe12318f5f02951732838b/docket-wt0/extras/build-local-click-after.png?raw=true)

- Three new window tests reproduced the bugs before the fix and pass after it, along with the pinned All projects tab test.
- Workspace tests: one failure, `owner_unfixable_picture_offers_send_back`, which fails the same way on main when the data folder is empty. The pinned-tab test had relied on the old Local click doing nothing; it was updated and passes. The full suite wasn't rerun after that update.
- Clippy shows only main's known Rust 1.101 findings, which docket-cc1 fixes. The later gate steps pass: no-desktop build, cargo-deny, lint floor, text guard, script tests and `docket check`.

Known, not from this change: the Review desk shows a "Choose the platform label" tab beside All decisions · 0 in both builds.

## Merge Danger

**Door:** two-way.

**Blast Radius:** small. The Local and project number badges, and what a click on Local does.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
