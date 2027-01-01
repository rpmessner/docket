## Summary

Adds a native Rust `docket guard` PreToolUse hook and `docket check` rule that replace the Python safety hooks with pure Rust:

```text
PreToolUse payload (Claude Code / Codex / Pi / Antigravity)
  └─ docket guard
       ├─ shell rules: blocks git reset --hard, git clean -f, git branch -D,
       │               broad git checkout/restore ., push to main/master,
       │               pkill -f / killall, bare rm
       └─ python rules: blocks creating/writing/staging new .py files unless
                        docket.toml sets allow_python = true
                        (allows git pull and git am; docket check enforces on commit)
```

Tickets: docket-skc.10

## Evidence

- **Before:** Destructive-shell checks lived in Python (`removal-check.py` / `agents/claude-hooks/`) and nothing stopped agents from adding new `.py` files into Rust/Elixir repos.
- **After:**
  - `cargo fmt --all --check` → passed
  - `cargo test -p docket-cli --no-default-features --test safety_guard --locked` → `38 passed; 0 failed` (covering destructive git, protected pushes, `pkill -f`, bare `rm`, `git pull` / `git am`, `allow_python = true` opt-in, and all harness payload formats)
  - Clean merge against `origin/main` verified via `git merge-tree`.
  - Full `scripts/gate.sh` not run in this final `git am` polish commit; ready for review/merge gate.

## Merge Danger

**Door:** two-way

Additive subcommand (`docket guard`) and opt-in `docket check` rule; existing tracked `.py` files are untouched.

**Blast Radius:** Low

Only affects newly added `.py` files and callers explicitly wired to `docket guard`.
