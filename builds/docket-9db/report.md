# docket-9db: draft ready for owner review

Commit `01aac8fadec422d5cce244e3e0dbc70f5cd7b291` adds only `docs/specs/mac-routine.md`. The routine spans three repos, so it stands apart from the Docket platform requirements. The owner accepted all five recommendations in docket-q-ddb5dd960b58ed10. The draft still requires approval before use.

## Evidence

- Builder check in session, no children. Walked the request through failed route, duplicate delivery, stale SHA, owner pause, cancellation and successful receipt. Clarified the two-way route prerequisite, when to check a fork for an existing fix and when to repeat checks after a base change. Nothing important left to decide for the draft.
- Checked the four relative links and all five required states. Matched the dry-run command to the window feature, Mac module, test module and temporary-file watcher test in `crates/docket-platform`. The trial requires exactly one passing test. No gesture trace or live setup.

## Review against a1f600556c49e212c5ca2f5e350bfed732de1907

- Standards: ready. One draft with explicit transitions and actors. No private Mac identifiers or artifacts. No open findings.
- Spec: ready. Checked docket-9db Touches and How to check, docket-lqi and docket-e7x boundaries, and the five answers. The draft separates PC ownership from local execution and traces a selected port to owner merge. No open findings.
- Risk: documentation only. No change to storage, APIs, shared config or runtime concurrency. The process relies on coordinators reconciling IDs and verifying heads. No live delivery, Mac run or fork operation verified or authorized in this build.

## Final checks

`git diff a1f600556c49e212c5ca2f5e350bfed732de1907...HEAD --check` exited 0, no output. `git status --short` empty. Main checkout `docket check`: `valid: true`, `errors: []`. Unrelated warnings: all 17 children of docket-4bo closed; claimed, nothing running for docket-8i6.3, docket-lqi.10, docket-lqi.14 and docket-vsi. No product tests or Rust gate for this docs-only brief.

## Remaining work

Show the owner the committed draft. Only after approval, run the two-part trial and verify both histories. Keep the ticket open pending that evidence. No terminals started, no Mac contact, no push or PR.
