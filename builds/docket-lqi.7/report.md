# docket-lqi.7 — protected reads (partial verification)

`a2f3dc8bd50880054d8e53a36f716a84d3328ac1` on `feat/docket-lqi.7-protected-reads`. Coordinator pushed. Fetched and merged `origin/feat/docket-dnc.37.3-split-desk` before the gate: already up to date at `ea9ef12`. Untracked ticket files left alone. No scratch terminals, windows, captures or Mac contact.

**Pending:** [hosted run 49412786683](https://github.com/rpmessner/docket/actions/runs/49412786683) was in progress at this head. That workflow compiles workspace tests only. The owner has not approved the test job yet. After integration, merge the new tip and request a coordinator push. Verify all five `protected_reads::tests` actually pass on Darwin under `cargo test --locked -p docket-platform --features window`. The interactive check below remains owner-only.

## Standards

Reviewed `ea9ef12f677fba1a61ea8a9ca5c19265b242c379...HEAD`. OS calls and selection stay in `docket-platform`; no new dependencies, unsafe code, lint exceptions or state machine. Fixed test lint and formatting issues before commit. Focused Clippy and diff check clean. No open standards findings.

## Spec

`protected_reads.rs` pins the root, refuses absolute paths and parent components, opens one name per `openat` with no-follow and nonblocking flags, requires intermediate directories and checks the final descriptor for regular content. No pathname fallback. Fixed trailing slash/dot handling and retained folder evidence via `metadata_beneath` without returning directories as readable content. Removed the stale startup warning and updated `docs/platform.md`. No open code findings; Darwin execution and native launch checks outstanding.

## Risk

Linux keeps `openat2`; Linux metadata does the same open and descriptor stat as before. No record, wire or config changes. Evidence routing and GPUI launch policy stay with existing callers. The guarantee is for reads from a supplied root, not for what an external app later opens by name. `cargo test --locked -p docket-window evidence::tests` passed 3/3, including folder and web routing. `cargo test --locked -p docket-platform --features window` passed 12 unit tests and boundary on Linux. First the nested read failed with `Unsupported`; the initial walk then failed on directory, FIFO and `inside/.`. All now pass. The concurrent test swaps a directory and outside link 256 times against 2,048 opens, checking every successful read. FIFO refusal has a five-second timeout. No open risk findings in the changed code. No desktop behavior inferred from these tests.

## Linux gate

`docket check` valid in main (unrelated claim warnings). `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Missing evidence/recommendation warnings in test output. Final excerpt:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (533 tests, 0 expectations)
Ran 10 tests in 0.278s
OK
```

## Try it

Owner only on `work_mac`, from the root of this branch with Rust stable, Xcode and Metal. The optional Linux dry run of the fixture command (from `set -eu` through `"$bin" check` below) was refused: `BLOCKED: Owner action or unclear target: ask the owner through a docket question.` No workaround attempted. No preview server, database or recording applies.

Paste this block once:

```sh
(
set -o pipefail
set -eu
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo build --locked -p docket-cli 2>&1 | tail -8
bin=$PWD/target/debug/docket
trial=$(mktemp -d /tmp/m7.XXXXXXXX)
export XDG_CONFIG_HOME="$trial/config" XDG_STATE_HOME="$trial/state" XDG_DATA_HOME="$trial/data" XDG_RUNTIME_DIR="$trial"
mkdir -p "$XDG_CONFIG_HOME/docket"
git init -q "$trial/repo"
cd "$trial/repo"
printf "repos = ['%s']\n" "$(pwd -P)" > "$XDG_CONFIG_HOME/docket/config.toml"
"$bin" init --prefix demo
mkdir docs
printf 'Allowed file\n' > docs/allowed.txt
printf 'Protected document\n' > docs/note.md
ln -s ../outside.txt blocked.txt
touch ../outside.txt
"$bin" new 'Check protected reads' --status open --body '[Note](docs/note.md) [File](docs/allowed.txt) [Browser](https://example.org/) [Blocked](blocked.txt)'
"$bin" check
"$bin" ui
)
```

In List open **Check protected reads**. Click **File** (default text app shows `Allowed file`), **Browser** (default browser opens `https://example.org/`), **Blocked** (outside-repo error, no app opens), then **Note** (Docket shows `Protected document`). Close the trial window.
