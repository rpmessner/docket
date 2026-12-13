# docket-dnc.30.2 — Pull requests

Built on `feat/docket-dnc.30.2-pull-requests` in `docket-prs`. Clean checkout. No push, PR or merge. Commits:

- `e112b4927659d581b0f3537e4a0a66528d8c0624` — publish an accepted merge confirmation atomically, reuse the guarded notice path.
- `31ec3c90bff3e2a842085355fdf06582984a338d` — GitHub reader, screen, badges, chooser, dispatch, wire, tests, skill and decision 22c.

## Try it

From `docket-prs`, launch the scratch demo (retained under `/tmp`, no live GitHub or Herdr):

```sh
D=/tmp/dnc302.9gTO
env PATH="$D/bin:/usr/bin" XDG_CONFIG_HOME="$D/config" XDG_STATE_HOME="$D/state" XDG_RUNTIME_DIR="$D/run" WAYLAND_DISPLAY=/run/user/1000/wayland-1 "$PWD/target/debug/docket" ui
```

Click **Pull requests**. Atlas has four waiting, oldest first, one of each status. Blue top dots count questions; gold bottom dots count unapproved PRs. On atlas, Approve #18 should use the branch ticket, say “Approved; no coordinator to tell” and reduce 4 to 3. #11 should ask for an epic; Cancel writes nothing. Alpha has #7 already approved and #11 waiting. Titles point to synthetic URLs in the demo. Close when finished. For the real window use `coordinator = "t1"` at top level beside `repos` in `docket/config.toml` under the user config directory, substituting the live address. Only Ryan should approve real PRs.

## Evidence

[Pulls and both badges](evidence/pulls.png) · [Approved row](evidence/approved.png). Stub data, workspace 15 silent. Verified scratch PIDs 2672889 and 2708018 gone from ps and Hyprland. Remaining docket PID 2700516 had the normal runtime, not the scratch one. `ui send pulls` → `Pulls`; `ui state` reported atlas numbers `[11,13,18,21]`, alpha `[11,7]`, counts 4 and 1. `ui events --summary` recorded “show Pull requests”.

Probed gh 2.106.0 on public cli/cli: exit 0, `number,title,url,headRefName,createdAt,isDraft,mergeable,statusCheckRollup` (CheckRun status and conclusion; also handle legacy state). Missing login exit 4, no remote and non-GitHub remote exit 1. No API client or credentials added. One background fetch per checkout at startup for badges, on entry, Refresh, and a four-minute timer only on Pulls. Concurrent requests for a checkout coalesce. Limit 1,000 with visible warning, 16 MiB stdout, 12 seconds. Only numbers grouped by checkout and counts cross the state API; no raw errors, branches or titles in journal or generated questions.

The GPUI epic-choice test produced `/tmp/dnc302.9gTO/.tmpwrGuuH/alpha/questions/test-q-8cd6e37ac30d69da.md`. `docket question ls --json` showed ticket `test-1`, title `Merge PR?`, ask `Merge this pull request?`, kind `confirm`, recommendation `yes`, options `[]`, asked_by `null`, status `answered`, answer `accept`, evidence `["https://github.com/demo/alpha/pull/7"]`, generated id and created/answered timestamps, one history entry `{at: <answered>, action: "accept"}`. An existing open or set-aside confirm uses `respond` instead. No CLI assent verb added.

**Coordinator-verified hook:** my text-only probe was refused as an ambiguous repository. I reported it and did not work around it. t1 checked the real merge-approval.py with command text only in the scratch checkout: matching pull/7 allowed (0), unrelated pull/8 blocked (2). No merge executed.

## Standards

Reviewed against `471920442e820dd468407836753e06791882970c...HEAD`. No blocking findings. Navigation and chooser use exhaustive tables, question writes use the existing machine and lock. No new dependencies, protected edits or expectations. Shared files need reconciliation with the sibling go-mark build; not tested together.

## Spec

No blocking findings. GPUI dispatch tests cover guarded title launch, branch match, fallback epic choice, existing question, counts, approval logging and a resting coordinator stub that checks publication before delivery. Reader tests cover missing gh, authentication, remote, offline, deadline, malformed JSON, mismatched number, conflicts, failing/pending checks. Multi-PR confirmations direct Ryan to Questions rather than silently approving another URL. Ryan's real assent and the coordinator's subsequent merge remain operator acceptance, not performed here.

## Risk

Approval binds the exact URL, not a commit SHA, matching the existing hook. Reopening revokes it. New confirmations check for concurrent existing records under lock; existing ones compare the displayed card at write time. Notification failure cannot undo publication. `pulls/gh.rs` invokes only fixed argv, clears repo overrides, bounds both streams and reaps timeouts. Hosted github.com URLs only, matching the hook. Mergeability reflects checks and conflicts, not every branch protection rule. No live private PR, real terminal notification for assent, or prolonged polling test.

## Verification

Initial missing reader/dispatch APIs failed the focused tests. Final `cargo test -p docket-window --locked pull` passed 6/6; 57 window tests in the full gate. `docket check` valid, `git diff --check` clean, hooks passed. `scripts/gate.sh` exited 0 (`/tmp/dnc302-gate5`):

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 5 crates)
text guard ok (158 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.228s

OK
```
