# docket-dnc.24 slice 1: ticket age facts

`feat/docket-dnc.24-age-facts` is clean, stacked on `3c342a1`. Both commits passed hooks. Nothing pushed.

- `9ef70124599b9b30c40913caa15f43819ac6bd53` adds `Repository::ages` and parser tests in `crates/docket-core/src/ages.rs`.
- `d20e18551da557339a784ad813fb9a37e4abd4d3` adds the CLI, help, walking help coverage and scratch Git test.

## Try it

In `docket-ages`, run `target/release/docket ages --status open --today 2026-12-13`. First rows:

```text
ID             STATUS       IDLE   AGE  LAST COMMIT  TITLE
docket-dnc     open            1     0  2026-12-12   docket: Rust ticket tracker, questions and native window
docket-dnc.9   open            1     0  2026-12-12   Window: drawer for tickets and documents
```

Pipes or `--json` give full tickets plus last_commit, commits, last_note, status_since, idle_days, age_days, ready and dirty. `ls --json --ages` preserves ID order. Plain `ls` is unchanged. `ages` sorts by descending idle days, then priority and natural ID, unknown last. `--idle-over N` is strict, so `--idle-over 13` selects 14+ days. No built-in threshold. Dates use local today unless overridden. A commit can precede creation; dates are not clamped.

## Verification and review

- The new integration test first failed with unknown command. It now covers an unborn repository, import, transition, later title edit, uncommitted note and status, untracked file, shallow clone, options and both list routes. Unit fixtures cover note boundaries and Git patch bytes. `docket check` returned valid. `scripts/gate.sh` exited 0.
- Release CLI without window, 15 sequential subprocess calls per checkout, timing through stdout capture for `ages --json --today 2026-12-13`: docket 21 tickets, 9.71/12.41/17.63 ms min/median/max; dotfiles read-only 84 tickets, 16.16/19.74/40.76 ms. Median meets the 30 ms target, worst dotfiles run exceeded it.
- All 19 nonclosed dotfiles rows matched `evidence/tickets.json` for created, commit date and count, last note, readiness, status duration and derived ages. Compared last_touched to last_commit and converted status_since to days. Closed snapshot rows lack these facts. Both live checkouts agreed with `ready` and had identical facts across both routes.
- Review caught a newline lost between adjacent patches, falsely marking clean files dirty. Fixed and added a multi-file commit assertion. All 105 live files now report clean. One batched `git log` uses full-context diffs to compare HEAD bytes and read past statuses. Memory grows with ticket history. No per-ticket Git subprocess. Missing or shallow history yields null Git facts. Status dates require matching HEAD status and a visible transition or same-day creation. No window, dependency, policy or protected-file changes.

Gate tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 5 crates)
text guard ok (110 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.206s

OK
```
