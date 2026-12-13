# docket-dnc.28 — Timeline idle fallback

`feat/docket-dnc.28-idle-fallback` is clean. Both commits passed hooks. Nothing pushed.

- `04bcc8893069b418b7844f55f11e8449bbc462c2` — core facts, Timeline layout, commit dot, legend and tests.
- `33d34f56f2bb765f890fd974cfaa089d8d9684b4` — CLI table, help and scratch Git coverage.

Core computes `effective_idle_days` and `idle_basis` (`commit`, `note`, `created`, or null). One commit uses the last dated note, even after the commit, otherwise creation. Multiple commits use Git. Unknown stays unknown. Timeline sorts and draws the bar and Idle / Age from effective days. The dot stays at the real commit. The legend explains ¹.

`ages` and `ls --ages` expose both fields in JSON and EFFECTIVE / BASIS in text. `ages` sorting and `--idle-over` still use raw `idle_days` so existing Git inactivity queries keep their meaning. `ls --ages` keeps ID order.

## Dotfiles · 2026-12-13

Read-only `ls --ages --json`, excluding closed rows, stable Timeline sort by descending effective days then priority. Independently checked the dates. First eight:

```text
dot-om7     22
dot-5ua     21
dot-ttt     21
dot-ttt.30  20
dot-ttt.31  20
dot-ttt.19  19
dot-7zo.13   1
dot-7zo      0
```

## Standards

Reviewed `e090cde9a75facd578698a24c84be07e7dc60496...HEAD`. No findings. Pure calculation, no state transitions, dependencies, policy changes or additional Git calls.

## Spec

No findings. Core test failed before the function existed; layout failed with 0, 0, unknown instead of 1, 0, unknown. Both now pass. [Live docket Timeline](evidence/timeline.png) shows yesterday’s dots with zero effective idle today. Docket's same-day rows don't demonstrate a long bar. Dotfiles checked from data, not captured.

## Risk

All 84 `ages --json` records matched the installed CLI in order and content after removing only the two new keys. Text consumers expecting a fixed title column must account for the added columns.

## Verification

Scratch PID 2543795, workspace 15 silent, isolated config/state/runtime. Closed after capture. `ps` found no such PID; `hyprctl clients -j` and `/proc/<pid>/environ` showed only an unrelated docket runtime. No scratch window remains.

`docket check` valid, `git diff --check` clean, 18 CLI contracts passed. Fixed initial Clippy failures and a test using `--today` on `ls`. Final `scripts/gate.sh` exited 0:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 5 crates)
text guard ok (149 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.225s

OK
```

## Try it

From `docket-fallback`, run `target/debug/docket ui`, select dotfiles and click Timeline. Look for ¹ rows with weeks of amber idle before the one-day row, while their blue dots stay near today. Run `target/debug/docket ages --status open` in a terminal to compare raw IDLE with EFFECTIVE and BASIS on docket.
