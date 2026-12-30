# docket-wt0 build report

Branch `feat/docket-wt0-local-count`, head `8bf65641a`, based on `17f01142`. Nothing pushed.

Local and remote badges now count open questions, not questions set aside with Not now. Set-aside questions still count as unanswered on the ticket and can still be answered under History > Set aside. Clicking Local while it shows a count opens All projects > All decisions without adding a control.

## Try it

Select a project with no open questions while another project has one. Click Local. The other project's question should appear in All decisions. Choose Not now. With no other decisions waiting, Local should lose its number. Answer the question under History > Set aside, then reopen it with Change answer. The number should return.

- Set-aside question: [before](evidence/local-set-aside-before.png) / [after](evidence/local-set-aside-after.png)
- Clicking Local with alpha selected and the question in beta: [before](evidence/local-click-before.png) / [after](evidence/local-click-after.png)

These are offscreen captures of the same two-project fixture. No desktop window was opened.

## Checks

- On Rust 1.101.0, all three new window tests reproduced the bugs before the fix. On the final code, `cargo test -p docket-window --locked -- local_count_ arrows_traverse_pinned_all_projects_tab` passed all four tests.
- `scripts/gate.sh` passed formatting and stopped at Clippy. Comparing against `17f01142` without the patch yielded the same diagnostics and file locations. No new Clippy findings.
- Ran the later gate steps separately. The no-desktop build, cargo-deny, lint floor, text guard, all 116 script tests, Mac script tests, and `docket check` passed.
- The workspace test run found two window failures. The pinned project-tab test had used the formerly inert Local click as setup; it passes on the final commit. `owner_unfixable_picture_offers_send_back` still fails at `pull_buttons.rs:432` (`saved.is_some()`), and the same failure reproduces without the patch. I did not rerun the full workspace suite after updating the pinned-tab test.
