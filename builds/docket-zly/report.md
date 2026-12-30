## What changed

Written-only questions keep **Send answer** in the footer. An empty or whitespace-only draft disables it and shows “Write an answer first.” on hover. Typing enables it in place; clearing the draft disables it again. Cards with their own choices or Accept keep their existing behavior. Updated `docs/specs/controls.md` and added a window regression test.

## How to try it

In Review desk or standalone Questions, open a question that takes only a written answer. Hover the dimmed button, click it, type, clear, then type and send. The empty click does nothing, the button stays put, and the typed answer saves. No scratch window is left open. The removed machine tabs were not tested.

## Evidence

Captured: 4f1725b9cc74706529515015f7b923b01a3135ab bf4d02eae724f2176fc621ab07a060de291b64b6

Both builds used the normal dev profile and the same synthetic harbour-map question in private headless Sway. At both sizes the typed images are pixel-identical. In the empty comparisons only the 93×32 button changes.

| State | Before | After |
| --- | --- | --- |
| 972×595, empty | [Before](evidence/before-972x595-empty.png) | [After](evidence/after-972x595-empty.png) |
| 972×595, typed | [Before](evidence/before-972x595-typed.png) | [After](evidence/after-972x595-typed.png) |
| 1642×685, empty | [Before](evidence/before-1642x685-empty.png) | [After](evidence/after-1642x685-empty.png) |
| 1642×685, typed | [Before](evidence/before-1642x685-typed.png) | [After](evidence/after-1642x685-typed.png) |

[Disabled reason tooltip](evidence/after-1642x685-tooltip.png) · Standalone Questions: [empty](evidence/after-standalone-empty.png), [typed](evidence/after-standalone-typed.png).

## Checks

The regression test first failed on `missing Send answer` at the base. The seven response tests passed on the fix commit. In the native scratch window, clicking the empty button left the question open; sending from standalone Questions recorded the exact text.

Final head: `bf4d02eae724f2176fc621ab07a060de291b64b6`. The gate ran on Rust 1.101.0 with a new, empty private `XDG_DATA_HOME`:

```sh
nice -n 19 env TMPDIR=/var/tmp/docket-zly/tmp XDG_DATA_HOME=/var/tmp/docket-zly/gate-merge-data MISE_DATA_DIR=/home/rpmessner/.local/share/mise MISE_AUTO_INSTALL=0 RUSTUP_TOOLCHAIN=1.101.0 CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
```

| Command | Result |
| --- | --- |
| `docket check` | Pass. No errors; 48 ticket-state warnings. |
| `git diff 4f1725b9...HEAD --check` | Pass. |
| `nice -n 19 env TMPDIR=/var/tmp/docket-zly/tmp MISE_AUTO_INSTALL=0 RUSTUP_TOOLCHAIN=1.101.0 CARGO_BUILD_JOBS=3 /usr/sbin/mise exec -- cargo build --locked -p docket-cli` | Pass. Normal window build used for the after pictures. |
| `command /usr/sbin/mise exec -- cargo fmt --all --check` | Pass. |
| `env CARGO_BUILD_WARNINGS=deny /usr/sbin/mise exec -- cargo clippy --workspace --all-targets --all-features --locked` | Pass. |
| `env CARGO_BUILD_WARNINGS=deny /usr/sbin/mise exec -- cargo build --locked -p docket-cli --no-default-features` | Pass. |
| `env INSTA_UPDATE=no /usr/sbin/mise exec -- cargo test --workspace --locked` | Fail. The only failure was the known `input_tests::pull_buttons::owner_unfixable_picture_offers_send_back` (`saved.is_some()`, tracked by docket-4u1). The other 1,254 window tests passed, including all seven response tests. |
| `/usr/sbin/mise exec -- cargo deny --locked check` | Pass, run separately after the gate stopped. |
| `python3 scripts/lint_floor.py guard/lints.floor.toml Cargo.toml` | Pass, run separately. |
| `scripts/guard-text.sh` | Pass, run separately. |
| `python3 -m unittest discover -s scripts -p "test_*.py"` | Pass, run separately: 116 tests. |
| `python3 -B -m unittest discover -s scripts/mac` | Pass, run separately: 35 passed, 1 skipped. |

Logs: `/var/tmp/docket-zly/gate-final.log`, `/var/tmp/docket-zly/gate-remainder.log`.
