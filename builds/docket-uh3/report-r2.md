# docket-uh3 · Linked checkout

Captured: 2747bdf2ef757d830c0b09b307c295a5347b7af2 2314020e7de487aec2b266ef364f915b8c8d037f

Branch head: `b7471baa61a7bedf8d82fc40e2f018b915cdea87` (only `builds/docket-uh3/pr.md` differs from `2314020e7de487aec2b266ef364f915b8c8d037f`).

## Summary

The ticket main checkout’s committed `docket.toml` accepts top-level `code_repo = "./darkroom"` and `work_branch = "develop"`. Relative paths start at that checkout. The ticket repo needs no remote. `docket branch --json` adds the absolute verified `code_repo` only for linked projects. The default and work refs are checked against cached code origin refs. No fetch. Branch help and `--skill` describe the contract.

Pull listings, pickup checks and remote outcomes use the linked source. Project identity, tickets, advisory settings, coordinator routing and Docket writes stay on the ticket side. The window checks external checkout changes on its 15-second refresh cycle and drops old pull results when the source changes.

Visual change: Header below the project picker shows the configured code path and work branch, or names a missing or unreadable checkout. Tickets stay visible. Pull requests explains when the checkout is unavailable.

Visual change: In the four failure captures the existing Local count reads `24+`, not the mock’s `24`, because pull counts are unknown. Keep this truthful badge (coordinator confirmed). No other pixels differ. Please include this distinction in the PR.

## Evidence

`builds/docket-uh3/evidence/manifest.json` in the main checkout (`~/dev/utils/docket/builds/docket-uh3/evidence/`) lists the eight recaptured PNGs (`working-dark-658.png`, `working-light-658.png`, `working-dark-1198.png`, `working-light-1198.png`, `missing-dark-658.png`, `missing-light-1198.png`, `unreadable-dark-658.png`, `unreadable-light-1198.png`). Whole-window headless `Request::Shot`, fictional alpha / silverleaf/darkroom, 658 and 1198 by 790. Compared against the Header images at `bcc6dfdae8da6cb5a1dd1233ff111f706a71c198`. All four working images are pixel-identical. Difference bounds in both failure states: 17×32 at (109,14) narrow, 23×32 at (115,14) wide, limited to the badge.

- Before implementation the CLI refused the remote-less ticket repo, `ready --go` reported unchecked pulls, and the rendered test found no header. All passed on the branch.
- `crates/docket-cli/tests/commands.py:89,507`: 11 focused branch/linked CLI tests passed. Ignored nested code, ticket main and secondary worktree, different cached default and linked branch, uncommitted settings ignored, missing required branch refused, `git worktree list` via returned path sees the code worktree only. Compared code tree and Git metadata contents and mtimes before/after. Unlinked JSON byte-checked. Stub `gh` checked the explicit code slug, no fallback to private origin and Go stored on ticket side.
- `crates/docket-core/tests/code_link.rs:8`: missing, empty, mode 000 denial, restored permissions and changed remote at same path. Window test uses an unreadable Git marker to stay within platform rules. Its captures matched the earlier real permission-denial captures byte for byte.
- `crates/docket-window/src/input_tests/pull_buttons/linked.rs:83,110`: lost and restored checkout through model installation, stale rows cleared and ticket root retained, rendered header and unavailable copy.

## Try it

Native GPUI, no browser preview, service, URL, database, walkthrough JSON or video. No terminals or live windows started. From the build checkout, use an empty folder (capture refuses overwrites):

```sh
out=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 LINKED_SHOTS="$out" /usr/sbin/mise exec -- cargo test --locked -p docket-window --lib linked_header
printf '%s\n' "$out"/*.png
```

Open `working-light-1198.png` and `missing-light-1198.png` side by side. The same six epics remain readable when the checkout disappears. `unreadable-dark-658.png` shows the permissions hint above Tickets.

## Review notes

Reviewed `7590931914425bef81e828513e2df19aba78cf7c...dcc65e90` in-session. No open Critical or Important findings for D1.

- Standards: fixed an OS-specific fixture in window source and moved test URL construction to the existing forge API. Removed duplicate Git environment handling from `docket-platform/src/checkout.rs`; linked discovery uses the isolated checkout command. Existing pull refresh state machine retained. No lint exemptions.
- Spec: fixed the sample branch’s ticket association to match the chosen card. `config/link.rs:44` verifies the target itself, so an ignored empty directory cannot inherit the parent checkout. The build launcher is external, not a Docket worktree command. The coordinator approved the optional path field instead of a new command.
- Risk: found a same-path remote change was invisible to refresh. Reproduced with a failing equality test, then included the parsed remote in the link snapshot (`config/link.rs:79`). `pulls/refresh.rs:138` resets rows and changes the reader generation on retarget. Recovery and remote-change regressions pass. CLI and rendered fixtures prove separation locally; no live GitHub, macOS or wall-clock watcher test. No changes to approval, publication, local evidence or merge rules; `pull show`/guard receipt resolution is not linked authorization.

## Remaining work

Coordinator to file the separate dispatch skills change: read `code_repo` from `docket branch --json` for code worktree discovery, not the ticket cwd. A worktree add would mutate source Git metadata. No dispatch changes or later policy tickets built here. No pushes or PR. No child terminal addresses to retire.

## Commits and final checks

- `8def1687709e9f2bdd352c7790104df60788cf89` committed link, CLI, pull listings
- `79a42886f28e3f177d916692b608969d7a1c6eb0` project header and pull refresh
- `dcc65e90b1426019d921f06974b90307158d8cd5` detect same-path remote changes and verify recovery

- `b0f26760b8b18644e6893749bb5fa65395b9cd0d` merged `208119542c109f26312bb54967a7b2cca3d544a8` (#306 and #317)
- `6437ced6040d583fa2a21b6db7c89e31d817d7a3` merged `4b7b2769d6ce5c3ffbb7db1561d6540d82fead6f` (#322)
- `d8ef0880a98300eccd0ff2f8bedec039ce12df59` merged `b110f3eed3c292a56a6ce29b6a77c314c7b2a600` (resolved `pulls.rs` conflict keeping both `generation` and `manual`)
- `2314020e7de487aec2b266ef364f915b8c8d037f` merged `2747bdf2ef757d830c0b09b307c295a5347b7af2` (#327) cleanly; recaptured all eight PNGs into `~/dev/utils/docket/builds/docket-uh3/evidence/`
- `b7471baa61a7bedf8d82fc40e2f018b915cdea87` updated `Captured:` in `builds/docket-uh3/pr.md`

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on `b7471baa61a7bedf8d82fc40e2f018b915cdea87` (`/tmp/uh3-b7471baa-gate.log`). Format, Clippy and workspace tests passed; no Rust test failures. The existing question fixture printed missing evidence/recommendation warnings. Final output:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (1129 tests, 0 expectations)
Ran 12 tests in 0.575s
OK
Ran 29 tests in 0.071s
OK
```

Main checkout `docket check`: valid, no errors, unrelated claimed-ticket warnings. `git diff --check` clean. Build checkout clean.
