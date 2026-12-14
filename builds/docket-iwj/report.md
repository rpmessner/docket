# docket-iwj — Ready for coordinator review

Branch `feat/docket-iwj-watch-pull-requests`, base `40273283acfa1d8557e2a9e91ecf08a418afbddd` (already includes origin/main and NotConfigured). Clean worktree. No push, PR, user config edits or real approvals.

## Try it

Add this line at top level before any table in `~/.config/docket/config.toml`, keeping existing `repos`:

```toml
watch = ["~/dev/games/gw2", "~/dev/games/wow-addons/we_go_next_dev"]
```

Run `/home/rpmessner/dev/utils/docket-watch/target/debug/docket ui` with `gh` authenticated. Select either outlined button. Expect only Pull requests, the watch sentence and waiting count. Per t1's layout decision, the list uses the full width at both sizes. Switch back to a ticket repo and check the divider returns to its previous position. `repos` wins overlaps by Git common directory. Only the owner should approve a real pull.

## Record and verification

The window atomically publishes one durable JSON file at `$XDG_DATA_HOME/docket/pulls/OWNER/REPO/NUMBER.json` (default `~/.local/share/docket/pulls/…`). No question, no checkout writes. Fields: `pull` (exact URL), `evidence` (array of that URL only), `kind: confirm`, `status: answered`, `answer: accept`, `approved: true`, `by: owner`, `source: window`, `at` (UTC timestamp). This is an audit record, not a cache or live steering.

Only pull approval/merge/closure notices use the extra watch scope with the normal resolver. All other notices remain NotConfigured for watch-only matches. No coordinator means local only. On notice, run `docket pull show <url> --json` on the same account. Require success, exact URL, approved true, by owner, source window and timestamp; missing gives false, invalid fails. Never merge on the notice alone. Ticket repos still require the accepted question. External merge hooks were not changed or exercised; if they require a question for these repos, coordinate policy separately. Local records are not signed.

## Captures

Headless GPUI, 2×. [Selected 658](evidence/watch-selected-658.png) · [Selected 1198](evidence/watch-selected-1198.png) · [Strip 658](evidence/watch-strip-658.png) · [Strip 1198](evidence/watch-strip-1198.png). Review: the old wide layout left 65% blank. Full width removes that gap. The waiting action remains distinct from the green approved receipt. Outlined inactive watch buttons distinguish them from filled ticket buttons. No desktop window launched; checked Hyprland docket PIDs against runtime paths, none mine.

## Standards

Reused the existing navigation, desk and pull refresh tables and coordinator resolver rather than adding another lifecycle (laziness protocol). Platform owns data paths. No protected or lint changes.

## Spec

Headless pointer tests with isolated config, data and state, stub gh and recording hc cover watch alone, overlap, no tickets or warnings, one notice, no coordinator, restart, history and 55% divider restoration. CLI tests cover missing, approved, wrong URL, wrong role and wrong answer. README, spec 22c/33, platform notes and `--skill` updated.

## Risk

The approval branch bypasses Questions entirely. Tests compared the full scratch checkout including `.git` byte-for-byte before and after, verified the real record and refused duplicate publication. Scope tests kept ordinary resolution NotConfigured even with a live coordinator. No live GitHub or merge tested. Verdict: ready for review.

## Commits and gate

- `b20532edefbb79285c5b60d28ab160cff623d956` ticket
- `38bd4aa4d07be12acaea9230f0f93dbdff197a58` storage, routes and CLI
- `4c7354f1300c2478d5dc2bae63bfde20b38f31b1` window and tests
- `908a163e836a59ed5ed064a988221b599cb6e2b8` docs

`scripts/gate.sh` exited 0 with `DOCKET_WATCH_SHOTS` set. `git diff --check` clean. `docket check` valid with the pre-existing stale Go warning on closed docket-b1n.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
[...]
text guard ok (322 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.261s

OK
```
