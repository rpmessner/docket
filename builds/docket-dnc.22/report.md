# docket-dnc.22 — CLI help and setup

Branch `feat/docket-dnc.22-help-fixes`, base `033861d`. Clean worktree. Hooks passed. No push or PR.

## Changes and decisions

1. The approved spec's command list omitted init; it did not rule it out. Builder decision per brief: added `docket init [--prefix P]` to decision 10, default `app`. It uses the Git checkout root, validates before creating anything, takes the repository write lock, refuses either existing path and publishes `docket.toml` without replacement. It reports both paths and the prefix as text or JSON. Root help, new, init and `--skill` show setup.
2. Missing `tickets/` explains both fresh setup and config-only recovery. Missing, invalid, ambiguous and mismatched prefix errors and the question prerequisite show a config example.
3. Every window help page and the guide say to run `ui state` separately, check ownership and not infer the window from the repo. Events examples use relative Unix millisecond cutoffs. No `ui send` catalog edit or window source change.
4. Reproduced: `wrong.md` and `report-r1.md` passed untracked and failed after `git add`. Plain check reads all working-tree tickets but uses `git diff --cached --no-renames --diff-filter=A` for documents. That scope and the hook are unchanged. `check --all` checks tracked and non-ignored untracked Markdown/HTML paths on disk in this checkout. Help includes an exit-2 example. Layout checks build ID syntax, not whether the ticket exists, so moving a correctly named report to another valid ID still passes by design.
5. `doc path` shows report.md and report-r2.md together and explains who creates each folder/file and when to repeat `--next`.
6. `ready` explains that epics group work; pick a child instead.

## Verification and review

- Saw CLI tests fail before implementing init, prerequisite guidance and `--all`. The help walk includes init. Tests cover both creation modes, invalid prefixes, preservation of either path, setup errors, tracked/untracked/ignored/deleted paths, and guidance order. Final CLI-only documents/help run: 20 passed. Full `scripts/gate.sh`: exit 0, 110 Rust tests passed, zero failed. `docket check`, built `check --all` and `git diff --check` clean.
- Self-review found a non-UTF-8 filename could be mistaken for an unstaged deletion. Reproduced in a failing Unix test, fixed and reran the gate. No outstanding blocker. `--all` audits existing layout violations too, so it may find historical paths that plain check leaves alone. No protected files changed.
- Commits: `d69ad7e` setup and prerequisites; `3fe4bb4` working-tree scope; `f939399` CLI integration, help, spec and regression tests.

## Eight-task replay

Ran the built CLI in `target/replay`, a new Git repo. No remaining blocking or slowing stumble. Expected errors below were deliberate.

1. `git init`, `docket init --prefix demo` printed both created paths and `demo`.
2. Created epic `demo-ohx` and Build, Review, Ship with `--parent`; Build got label release and priority 1, Ship got `--blocked-by` both siblings.
3. `ready` listed .1 and .2. Started .1, added a note and closed it with a reason. Only .2 remained; Ship still needed Review.
4. `dep rm` removed .2 from .3. Graph JSON showed the sole remaining edge .1 → .3 and states closed, ready, ready. No shell hook issue this run.
5. Created the brief and both reports from `doc path --next` under `builds/demo-ohx/`. Renamed round two to `report-r1.md`: plain check passed; `--all` exited 2 with `not a document layout path` and `docket doc path report demo-ohx --next`. Restoring the name passed.
6. Created and showed open confirm `demo-q-ff36f9b81b92fa88` on .2 with terminal identity unset. Read answer help (Ryan only); `wait --timeout 0` exited 124 as expected. Did not answer.
7. Used a private empty mode-700 runtime only on individual UI commands. Ran state first, then shot, bounded events and send graph. Each exited 2 with `no running docket window; start docket ui` and its help hint.
8. `jq` verified four tickets in `ls --json` and the requested ID in `show --json`.

## Gate tail

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 5 crates)
text guard ok (108 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.290s

OK
```
