# docket-dnc.37.13 round 2 — split desk integration

Merged local `feat/docket-dnc.37.3-split-desk` (`5a3c6937596ecebb8917c4abeed4e7fc8d0d5fd2`) into the Go branch at `6483d005fc32d4d59ef2ce3d496eb5bcc783b2ab`. First parent `fe7ad0e327ba23e1d97ba40ee2fa0f6ca22b9d38`. Hooks passed. Clean worktree, no push or installation.

- **Coordinator:** kept the new startup snapshot, resolver and post-install catch-up wake. Active and saved Go views still clear transient previews and move inline Undo to the bar on reload. Kept per-checkout failed-answer counts and the warning sentence left of Builds.
- **Not now:** `check` warns on valid entries for missing tickets only in the main checkout. A linked checkout stays valid and silent. As for Go marks, explicit owner cleanup in a linked checkout refuses before deleting anything if there are missing IDs. Closed-ticket warnings and malformed-file errors still apply everywhere. Updated README, help and decision 33.
- **Repo strip:** name, `!`, question, pull request, Go. The name and three counts retain separate targets. [658 px](evidence/r2-warning-658.png) · [1198 px](evidence/r2-warning-1198.png). Four scratch checkouts, selected alpha with an unreachable coordinator and one approved ticket. All four fit; the footer warning wraps to two lines at 658 and stays clear of Builds. GPUI rendered tests checked the bounds in order and clicked all three counts at each width. Temporary capture code removed. The retained failed-answer test checks the warning inside the whole repo button, between the name and Go count. No new desktop window; final Hyprland check found only PID 3672104 in `/run/user/1000`.

## Verification

The new linked-checkout regression failed against the old Go binary with a spurious Not now warning. After the merge, `python3 crates/docket-cli/tests/commands.py "$PWD/target/debug/docket"` passed 26 tests including linked refusal and main cleanup. `cargo test -p docket-window --locked` passed 157 tests, including catch-up, Go wake exactly once, failed-answer routing and batch Undo. `cargo build -p docket-cli --locked`, `docket check` and `git diff --cached --check` passed. Final `scripts/gate.sh` exit 0 (`target/r2-gate.log`):

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (284 tests, 0 expectations)
Ran 10 tests in 0.296s
OK
```
