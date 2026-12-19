# Report: docket-6ij

## What changed

Option A from the coordinator: no new key. `[docs] allow` in `docket.toml` now refuses unsafe patterns.

- `crates/docket-core/src/layout.rs`
  - Each `docs.allow` pattern must start with a literal directory name. A pattern whose first segment is empty or contains `*` or `?` is refused. This covers `**`, `*`, `**/*`, `*/**`, `**/*.md`, `*.md`, `**/fixtures/**` and `""`.
  - A pattern that matches any document location is refused. The probe list is one example per `allowed` shape: root `README.md`/`AGENTS.md`/`CLAUDE.md`/`CHANGELOG.md`, `docs/`, `tickets/`, `questions/`, `handoffs/`, `notes/`, `builds/<id>/`, and `builds/<id>/evidence/`.
  - Errors name the pattern, for example `docs.allow pattern "docs/**" covers document path docs/a.md; list fixture directories instead`.
- `crates/docket-core/src/check.rs`: passes that error string through as the `docs.allow` finding reason.
- `crates/docket-cli/tests/documents.rs`: new tests.
  - `listed_fixture_paths_pass_and_the_same_file_elsewhere_fails`
  - `no_allow_setting_rejects_fixture_documents`
  - `allow_refuses_whole_repo_patterns_and_names_them`
  - `allow_refuses_patterns_covering_document_directories`
- Working-tree read of `docket.toml` is unchanged, per the coordinator.

Commits on `feat/docket-6ij-fixture-paths`:
- `3fe193e6` feat(docket-6ij): refuse docs.allow patterns that cover documents
- `daadb310` merge of `origin/feat/docket-dnc.37.3-split-desk` (tip `5cf1ebd3`, #392). Clean, no conflicts.

## Evidence

- Before the change, a scratch repo (`/tmp`, removed) showed `allow = ["**"]` passing with `valid: true`. That is the gap the coordinator asked to close.
- After the change, `cargo test -p docket-cli --test documents`: 24 passed, 0 failed.
- Final gate, from the main checkout under the shared lock, via `closeout.py gate docket-6ij --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`: `check_gate docket-6ij: ok`, `gates feat/docket-6ij-fixture-paths: ok`. The log has only the summary lines, so I also ran the same command directly in the worktree at HEAD `daadb310`: exit 0, 65 `test result: ok` lines, guard text ok, Python tests OK.
- `cargo fmt --check` reformatted one test list; that formatting is included in `3fe193e6`.

## Review notes

- Standards: `cargo fmt`, clippy with `CARGO_BUILD_WARNINGS=deny`, `cargo deny`, the lint floor and the text guard all pass. No `#[allow]`, no new expectations.
- Spec: all criteria in the ticket and the coordinator's answer are met. Listed fixture passes; the same file elsewhere fails; no setting means no change; whole-repo and document-directory patterns are refused and named.
- Risk:
  - Behaviour change for every project with `docs.allow`. A pattern that now covers a document location fails `check`. Checked: docket's own `.agents/skills/**/*.md` and skills' `skills/**`, `agents/*.md`, `reports/*.md`, `factory/**/*.md`, `.claude/skills/**/*.md` all still pass. Registry `docs` entries use the same code path.
  - The literal-first-segment rule is stricter than the ticket text. It refuses `**/fixtures/**`, which the ticket did not name. I took "explicit path prefixes" to mean this. Easy to relax if you disagree.
  - `builds/<id>/evidence/**` is refused because it sits under a document directory. Intended.
  - Probe list is a fixed sample. A new `allowed` shape needs a new probe; this is noted in the code comment but not enforced.
- Open: none in code.

## Remaining work

- Skills adds `evals/**/fixtures/**` to its own `docket.toml`. The coordinator said they would do this; it is outside this build.
- Nothing else open for this ticket. No ticket status changed; the coordinator closes.

## Try it

Not user-facing: no visual or interactive change, so no preview unit, walkthrough or recording.
