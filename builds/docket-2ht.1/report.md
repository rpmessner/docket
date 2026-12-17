# docket-2ht.1 — verified desktop install receipt

Branch `feat/docket-2ht.1-install-receipt`, clean. Commits `a22cdbda669b1b02f1b6931b7b628e1687095ea9` (publication, window state and install instructions) and `295a7e290600de5a8b897a851aaa079188b46696` (rollback and overflow coverage).

## Coordinator commands

From the clean integration worktree after verifying HEAD equals the merged remote integration tip:

```sh
sha=$(git rev-parse HEAD)
DOCKET_SOURCE_SHA="$sha" cargo install --path crates/docket-cli --locked
```

Stop on install failure, movement or dirty inputs. Relaunch the desktop window silently as usual, including starting it if closed. Confirm the new PID and `source_sha` with `docket ui state`. Then in the same shell run the installed CLI:

```sh
docket install-receipt publish "$sha"
```

`docket install-receipt --json` needs neither a window nor a checkout. Both commands return `{"version":1,"generation":1,"source_sha":"295a7e290600de5a8b897a851aaa079188b46696"}` for the first scratch publication. A missing or invalid receipt fails rather than inventing a target. Storage: `$XDG_DATA_HOME/docket/install-receipt.json` (default `~/.local/share/docket/install-receipt.json`).

## Evidence

- Red: the CLI rejected `install-receipt` as unknown. Green: stamped `cargo test -p docket-cli --no-default-features --locked --test install_receipt --bin docket` passed 9 tests. Scratch sockets covered legacy and stale replies, absent window, mismatched CLI, malformed and unknown records, creation, 17 → 18 and duplicate publication. Store tests verified A → B → B → A gives generations 1 → 2 → 2 → 3, and overflow refuses. Unstamped CLI cannot publish via runtime environment.
- Installed HEAD with `cargo install --path crates/docket-cli --locked --debug --root /tmp/dock2ht.5xmDZbct` and the compile-time stamp in scratch HOME, first closed and then with a window open. The closed window refused publication. On workspace 15, scratch PID 1103369 reported HEAD and publication returned generation 1. A failed Cargo install (missing path), wrong SHA and closed window left the file byte-identical. Reinstalled while PID 1162110 ran; a deliberately missing Wayland socket failed relaunch without changing the receipt. Relaunched PID 1198625 reported HEAD. Two concurrent retries returned generation 1. Closed-window read still returned the same JSON. Checked remaining docket clients against scratch runtime: none of ours left. No real install or owner-window interaction.
- `docket check` in the main checkout: valid, no errors, unrelated claimed-ticket warnings. `git diff --check` clean.

## Review notes

Reviewed against `208119542c109f26312bb54967a7b2cca3d544a8`, in session.

- Standards: replaced an initial build-script approach before commit (forbidden by the text guard). Fixed Clippy test fixture violations. The receipt is a single locked write, not an updater lifecycle. No lint relaxations or open findings.
- Spec: coordinator still verifies integration provenance, successful installation, and fresh PID. The command checks the supplied full SHA against the compiled CLI and the selected live window's PID-checked state. The compile-time stamp is an installer assertion, not independent proof of merge. No viewer, pairing or enrollment changes. No open findings for this ticket.
- Risk: fixed the unstamped gate's coverage gap with direct persistence tests. Old windows omit the optional field and cannot authorize publication. Stable sibling lock, checked increment, synced same-directory temporary file, atomic replacement and directory sync protect readers and concurrent writers. Real concurrent retry and failure results above. No open Critical or Important issues. No power-loss injection, release-profile deployment or Mac trials; production rollout belongs to the coordinator.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0, `/tmp/docket-2ht1-final.log`. Rust test summaries total 1097 passed, 0 failed, 0 ignored (includes boundary rerun). Gate terminals t2hh (superseded build script removed during compile), t2hj (test lint errors), t2hk (final pass) all exited. No child agents.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (1107 tests, 0 expectations)
Ran 10 tests in 0.713s
OK
Ran 29 tests in 0.179s
OK
```

Remaining: coordinator publication and verified installation after merge. No push, PR, merge or ticket change from this build.
