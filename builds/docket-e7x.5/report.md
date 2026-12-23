# docket-e7x.5 build report

## Changed

Set `local_design_pictures = true` at the top level of `docket.toml` and commit it in the **main ticket checkout** before filing the project's first design question. `Source::for_repo` reads that committed file, even from a worktree. The default for unlinked projects remains `pr-assets`; linked projects still use local pictures.

Design questions and design-marked pull requests use checkout-relative PNG paths, such as `builds/<ticket>/evidence/after.png`. An owner's pictured pick gives design approval as before. The window uses the existing local renderer; unmarked pull requests in the opted-in project still show GitHub images. If a saved question uses `pr-assets`, Docket names the first conflicting question and explains when the setting can be enabled. There is no migration of existing questions.

README, `docket question new --help`, and `docket --skill` document the setting. **No row is needed in docket-nwi.35's consumer contract:** this is a project TOML setting, not a key reported by `docket guard paths --json`. No guard wire or dispatcher change. `Source::for_repo` is ready for docket-1ph.12 to consume without changing its interface.

## Evidence

- Before the fixes, the core test for a local picture with no remote failed with `design requires one GitHub origin`. The CLI accepted a valid `pr-assets` URL despite the opt-in. Headless window tests caught a local question picture not loading and an ordinary PR gallery losing its GitHub image. The saved-question test initially got a generic local-path error instead of a question ID and migration guidance.
- Reran focused tests at merged HEAD using `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`: `cargo test -p docket-core --locked --test local_evidence --test forge_boundary` (5 passed); `cargo test -p docket-cli --no-default-features --locked --test questions --test contract` (56 passed); `cargo test -p docket-window --locked opted_in_` (3 passed). The CLI cases cover the local pick, worktree read, old-record diagnostic, remote URL, checkout escape, and non-PNG path. The window cases open decoded pictures for an opted-in question and both kinds of PR gallery. The workspace gate also ran the existing linked-project coverage.
- `python3 -B -m unittest discover -s .agents/skills/verify-merge` passed (4 tests). The external `verify-merge.py` run before the main merge exited 0: 79 receipt cases and 5 carry cases with no mismatches, 441 file sets and 137 command checks with no discrepancies. The final workspace gate ran after the merge.
- `docket check` in the main checkout reported valid with no errors (unrelated ticket warnings). `git diff --check origin/main...HEAD` passed. No interactive window, real GitHub pull, or Mac install was exercised; the window tests ran headlessly with scratch Git repos and a fake forge.

## Review notes

- **Standards:** Fixed disallowed `Result::ok` usage in the committed-config reader and a test formatting warning. No lint suppressions or protected-file edits in the feature diff. One core selector owns the choice; the window resolves it off the render path.
- **Spec:** Fixed a regression in which the opt-in hid remote images in unmarked PRs. The two headless PR tests exercise distinct sources. Question and marked-PR rendering reuse the linked-project presentation. No open findings.
- **Risk:** The approval record and guard output did not gain new fields. The final guard-contract test passed. Saved questions are still checked against the project's active source; changing modes after filing questions is not supported and now produces the specific diagnostic when enabling local mode on saved `pr-assets` proposals. The opt-in leaves local file confinement to the existing reader; working-tree edits do not activate it. No open Critical or Important findings. Dispatch changes and the Mac install remain outside this build.

## Commits and final gate

- Feature: `3b5eb3d8610576d4290ed33067a561686e8365cf`
- Lint and documentation follow-up: `38de89f5600fd8e63490a18029f140e04b1b61c4`
- Merge and passing HEAD: `f5050519ed71f06843f2fe2bb0fc5ac8f9515a19`

The first pre-merge gate found the Clippy findings above. The second hit the base's existing forge boundary failure. `git fetch origin` during the merge round failed with `Permission denied (publickey)`; cached `origin/main` was exactly the coordinator's supplied `f8e364126ac4675e58befc9342632ba623d49a88`. It merged without conflicts and the previously failing boundary test passed.

Ran from `~/dev/utils/docket` in Herdr terminal `t6n8`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e7x.5 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Output: `check_gate docket-e7x.5: ok`, `gates feat/docket-e7x.5-local-pics: ok`. `builds/docket-e7x.5/gates.json` records the single gate command `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, exit 0, at the passing HEAD above. Worktree is clean. Nothing pushed.

Scratch command terminals (all exited): `t64p`, `t64r`, `t64y`, `t650`, `t658`, `t65c`, `t65f`, `t65h`, `t65j`, `t662`, `t667`, `t669`, `t66c`, `t6n1`, `t6n8`. No child agents or interactive windows were started.
