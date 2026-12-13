# docket-dnc.4 — documents and check

Branch `feat/docket-dnc.4-documents-check`, commits `21e6084` and `2d1de5b` on `a68cecf910afca1ca3ea192a0d9fe86ec29d78c4`. Both commit hooks passed (`tickets valid`); clean checkout. No push, PR, ticket changes or cutover.

Core: `Repository::main_checkout`, `doc::{build_path,note_path}`, staged layout validation, and `Repository::prefix()` configured before inference. `docket.toml` uses top-level `prefix = "ex"` and `[docs]` with `allow` and `legacy` string arrays. Fallback reads Foreman's registry and local overlay, never writes them. CLI: `doc path` and `check`. A `stage` string or `questions/` triggers warnings for Foreman hooks, not failure. Stage codec hunks aligned with the parallel write build; keep one copy on merge.

## Acceptance

- CLI fixture tests in `crates/docket-cli/tests/documents.rs`: valid staged layout, exemptions and globs pass. Nine misplaced adds including Markdown and HTML exit 2 with `docket doc path` suggestions. Untracked files do not count. Missing blocker fails. Foreman allowance fallback, local override, prefix precedence, hook warnings and cutover tested.
- `DOCKET_CHECK_PARITY=1 mise exec -- cargo test --locked --release --test check_parity -- --nocapture --test-threads=1` passed both opt-in tests. All eight build kinds (`--next`) and all eight note kinds matched Foreman JSON in the main checkout and this linked worktree (32 comparisons). Pseudo-terminal spot check printed the same absolute report path as Foreman; `check` printed `tickets valid`. Per decision 10, piped output is JSON even without `--json` (unlike Foreman; shell captures need to extract `.path`).
- `check` matched Foreman's successful JSON on all seven original repos plus docket: form-engine 51, foreman 216, skills 59, dotfiles 83, we_go_next_dev 118, wow-addons 12, ui-o-matic 419, docket 15 tickets.
- Largest: ui-o-matic, 31 release CLI runs including process startup. Min 6.339 ms, median 6.622 ms, p95 7.064 ms, max 7.264 ms, below 100 ms.

## Review against the supplied base

**Standards:** Core reuses repository validation and codec, terminal output stays in CLI output, no exceptions or protected edits. Aligned stage parsing and canonical field order with dnc.3. No open important findings.

**Spec:** Fixed a false rejection of extensionless `md` and `html` files in `check.rs`; red then green CLI fixture. No question commands or hook installation in scope. No open important findings.

**Risk:** Fixed a linked branch predating the main checkout's `docket.toml` in `config.rs`. The fixture failed with unknown prefix before the fix, then resolved the main path while still rejecting only the linked index's stray document. No open important findings. Main path resolution assumes a normal `.git` common directory. Hook detection checks direct Foreman calls and Lefthook YAML, not arbitrary shell indirection. Existing repository validation reports the first ticket error, not Foreman's full invalid-ticket list. Live comparisons exercised clean repos, not identical wording for invalid ones. No combined sibling-branch gate run; coordinator to merge and rerun.

## Final gate

`scripts/gate.sh` exit 0. Format, warnings-denied Clippy, locked workspace tests and doc tests passed. Rust test groups: 2 opt-in entry points (also exercised explicitly above), 5 documents, 2 read, 1 version, 6 codec; zero failures or ignored. Final output:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 3 crates)
text guard ok (16 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.239s

OK
```
