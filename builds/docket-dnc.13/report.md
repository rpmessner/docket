# docket-dnc.13 — Merge approval verification

**Core check passes; command enforcement fails.** File two high-severity findings against the shared hooks. Pi calls those hooks, not a separate merge parser. No merge command ran; commands were test input only. No changes to either external repo.

## Reproduce

From docket-formal on `test/docket-dnc.13-formal-merge-rule`:

```sh
python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"
```

Exit 1 on the findings below. Rust 1.100.1, Python 3.14.10, Node 26.13.1. Policy revisions and maintenance instructions in `.agents/skills/verify-merge/SKILL.md`; use `/maintain-formal-verification-skill` after unverified changes. No external policy source copied. Enforcement switch enabled in a scratch HOME. Real CLI, real policies, fake repository lookup for `example/project`, generated scratch repositories only.

## Findings for coordinator filing

Each quoted spelling below is inert input to `commands()`; use the runner, not a shell merge. For each, test `none` (no approvals) and `second-only` (only PR 420 approved). The literal shell words identify PR 42, so both must deny.

1. **High — Python dispatch misses split literal words.** `gh p'r' merge 42` returns allow in Python, the shell hook and Pi. `merge-approval.py:check` tests for a raw word before tokenization; the actual PR is never checked. Two failures.
2. **High — shell wrapper skips the Python check.** `gh pr 'mer'ge 42` and the line-continuation case (`mer` then backslash, newline, `ge 42` in the same position) are both denied by Python directly but allowed by `block-dangerous-shell.sh:14` and Pi. Raw substring dispatch misses the literal command after shell word joining. Four failures. Recheck both dispatch layers, not just Pi.

136 command checks, 6 unsafe allowances, 4 conservative denials (redirection and comment forms with approval). The suite checks each invocation in multi-command input separately. This disproves universal command coverage, not a claim to enumerate every shell spelling.

## What was verified

Decision 21: a question approves a URL exactly when it is a current answered confirm with answer Accept and that exact URL in evidence. Valid pull subjects always put the pull in evidence. Otherwise an old or unrelated answer could authorize a merge.

- **Exhaustive within a projection:** Rust breadth-first closure on the actual `create`, `apply`/`step`, `encode`/`decode` replay and `approves`, plus `TABLE` and the raw acceptance predicate. Four kinds, ticket and pull drafts, two prefix-related URLs, two roles, 12 representative actions including written no/accept, picks, evidence, reopen and withdraw. Check every outgoing edge of each reachable (status, answer, URL membership) per valid draft, including cycles and refusals. Reopen revokes; direct withdraw from Answered is refused and leaves approval intact, as specified. Reopen then withdraw revokes and stays terminal. Second pull on a pull subject fails replay. Legacy ticket evidence can name both URLs; an accepted ticket confirm supports both (`confirm-4-4`), unlike a single pull subject. This matches the stated membership property; not a unique-subject guarantee.
- **Tested:** 437 file sets, 12 allowing PR 42 and 201 invalid. Zero differences among core `Questions::list` + `approves`, direct Python and Pi for the canonical merge input. Includes invalid records mixed with valid approvals. 11 Rust question tests passed. Scratch mutations replacing equality with prefix matching and permitting role-less acceptance both failed as intended (420 accepted for 42; `[] -> None Accept`). Both edits removed and rerun.
- **Authority boundary:** unflagged acceptance refused; the same scratch caller using `--owner --accept` succeeds (`cli` case). The machine enforces the supplied role, not who supplied it. `respond`, `accept_pull` and `approve_pull` assert Owner internally. Replay trusts consistent history; `first` is a generated accepted record without any owner interaction. Agent restraint, trusted files, policy enablement and correct repository lookup are assumptions, not identity checks.
- **Not proven:** arbitrary data or shell syntax, omitted history/time/evidence details affecting future decisions, races between check and merge, GUI behavior, network or GitHub. Direct finite exploration avoids a detached TLA+ model. No scratch windows launched; the existing docket PID 3708443 used the normal runtime, not ours.

## Delivery and review

Base `a1878ac1a19adaeef46f70848f194c5290925d7f`. Commits `2847b5d506942e04e94bfe7a2e83121b8560e044` (machine tests) and `cf84e9db0f6ebbe894cef7a87560826d21bd2ab5` (runner, skill, registration). Clean branch, no push. After the initial document-layout refusal, coordinator authorized `[docs] allow = [".agents/skills/**/*.md"]` in docket.toml and the relative Claude skill symlink. Both commit hooks passed; no protected script or guard changes. Scratch logs removed.

Standards review against base: ready, no violations found; uses existing test module, machine and gate. Spec review: verification ready; product rule falsified as above. Coordinator owns finding tickets and ticket closure. `docket check` valid. `scripts/gate.sh` exit 0, including normal Rust verification; external comparison stays separate. Tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
...
text guard ok (229 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.267s

OK
```
