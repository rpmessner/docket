# Gate results for pinned pull heads

Commit `eb5f3a7f` on `feat/docket-p9m.27-gate-record`. The worktree is clean; nothing was pushed.

After the checks finish, run this in the ticket repository with the full SHA of the open pull's tested head. Use `fail` if the checks failed. Quote each actual command separately.

```sh
docket pull record-gate "$url" "$head" pass 'scripts/gate.sh'
```

The command writes `builds/<ticket>/gate-results.json`. Commit and publish it with the ticket records on `chore/<ticket>-records`, not on the tested branch. A second checkout can fetch that branch and run `docket pull show "$url" --json`. A passing gate can satisfy the existing project rule at the exact head or across the same tree-preserving clean merges supported by `loop.md`. A personal project still needs its existing clean review evidence. Neither the record nor the command grants owner approval.

The ticket's `records_only` wording was mistaken, as t805 confirmed. That rule uses required GitHub checks, not stage-log gate evidence, and has not changed.

## Verification

- Focused CLI suite (`--bin docket --test receipt --test help` with `--no-default-features --locked`): 140 passed. Tests cover the exact pin, failure, malformed records, clean carry, a tree change that refuses carry, and a second checkout reading only published Git records. The carry test first reproduced a false pass when the live legacy gate said fail; the final test refuses it.
- Workspace Clippy with `--all-targets --locked -- -D warnings`, `cargo fmt --all --check`, and `git diff --cached --check` passed. `docket check` was valid with zero errors and 24 ticket warnings.
- `verify-merge` passed for Python, shell and Pi with zero discrepancies before the final CLI write-dispatch and help adjustments. The final receipt suite then passed with those adjustments. No live GitHub PR was changed or merged.

After merge, send the command to skills (t82n) and form-engine (t801) for their coordinator guides.
