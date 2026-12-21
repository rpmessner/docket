# docket-663 build report

Linux verification passed at `17ee53fd30db4161935d445f894ae70abceacd42`. Mac verification is pending. No visual change.

## Changes and Linux evidence

| Failure | Cause and fix | Red → green on Linux |
| --- | --- | --- |
| Core `records_outlive_the_go_mark_at_close` | Git returns the physical checkout path; `clean_closed` compared it to the path the caller supplied. The product now resolves the caller's path before opening the store and compares physical paths. The regression test cleans through a symlink, checks that the Go mark is gone, and still requires the score to survive. | A symlinked `TMPDIR` made the original test report `Run check --clean-closed in the main checkout.` The committed alias test failed the same way before the product fix. The Jev suite then passed all 13 tests under the symlinked `TMPDIR`. |
| CLI `test_capacity_counts_distinct_builds_and_applies_both_limits` | The Python fixture used the same directory for `XDG_RUNTIME_DIR` and `XDG_CONFIG_HOME`. Darwin control discovery can create `$XDG_RUNTIME_DIR/docket` before the test creates its config directory. The fixture now has a separate runtime root. No CLI code changed. | A scratch Python runner reproduced the Darwin directory creation before CLI calls. The original test raised `FileExistsError` at `config.parent.mkdir()`; the revised test passed with the same simulation. All 53 Python CLI contracts passed on Linux. |
| Window `chat::issue_chat` | The fake `herdr-app` called `rm` through a `/usr/bin`-only system PATH. On Mac, `rm` is in `/bin`, so the pending marker stayed and every focus attempt returned “not adopted.” The fixture now calls `/bin/rm` and masks bare `rm` on Linux as a regression check. No chat product code changed. | Masking bare `rm` reproduced `missing Open chat`. The test passed with the absolute path and still checked the exact start and focus calls. |
| Window `pairing_button_collapses_only_when_projects_overflow` | Bundled Geist lacks `⇆`. Its advance comes from the native fallback font, so the icon's hit target is not always 36 px. The test still asserts an exact width: the shaped glyph rounded up, plus 28 px of horizontal padding. The two border pixels are outside the inset test target, so the outer button has 30 px of chrome. The 68 px words width and `+3 more` assertions are unchanged. | Substituting a wider glyph in a temporary Linux probe gave a 40 px target against the old 36 px assertion. The revised test passed with both the wider glyph and the native Linux fallback. |
| Window `arrows_traverse_pinned_all_projects_tab` | At 1198 px the fixture had almost no room to spare. Wider glyphs moved `herald` off the visible bar. The two one-overflow tests now share a 1225 px fixture with a longer last project name, so `herald` fits while that project still does not. No layout code changed. | The same 4 px glyph increase reproduced wrapping to `skyline` instead of `herald`. The revised fixture passed with both glyph widths, without changing the expected arrow order. |
| Window `hidden_tabs_open_from_more` | The same tight fixture hid two waiting projects instead of one. The one-overflow case still requires `+1 more need you` and opens the hidden waiting project. The separate 1198 px `+2 more` cases are unchanged. | The same glyph probe reproduced `missing +1 more need you`, with `+2 more need you` at x=957 as on Mac. The revised fixture passed with both glyph widths. |

The temporary font probe is not in the branch. Focused Linux commands included `cargo test --locked -p docket-core --test jev`, `cargo test --locked -p docket-cli --no-default-features --test write linked`, and `cargo test --locked -p docket-window --lib -- input_tests::chat::issue_chat input_tests::pairing::pairing_button_collapses_only_when_projects_overflow input_tests::topbar::arrows_traverse_pinned_all_projects_tab input_tests::topbar::hidden_tabs_open_from_more`. The scratch probes ran in `t479`, `t47h`, `t47m`, and `t47s`; the final focused checks ran in `t47x`.

## Review notes

- **Standards.** Reviewed the two ticket commits against `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc` and confirmed the merge retained the seven-file ticket diff. No open findings. The Rust gate passed with no lint exceptions.
- **Spec.** Preserved the strict geometry, overflow count, picker action, keyboard order, CLI capacity assertions, and score survival. Only checkout path handling changed in the product. No open Linux findings. Native macOS verification remains open.
- **Risk.** The Go removal still requires the actual main checkout and a closed ticket. `linked_close_keeps_main_approved` passed and checks that linked, open, and missing-ticket cases keep the mark. The symlink regression proves that a path alias does not block a valid removal or erase the score. No record format or wire changes.

## Final gate and commits

- `d4708ecd` recognizes the main checkout through a path alias.
- `2ce1ad4f` fixes the CLI and window fixtures.
- `ba9ddc122dd582c35952f3f43882869cca21e45f` merges integration tip `dc42cf17fe42e06d889b8d1fddb80f3866857361`. Fetch failed with `Permission denied (publickey)`, so I verified and merged the matching cached ref.
- `17ee53fd30db4161935d445f894ae70abceacd42` merges the verified cached integration tip `671c40a015c4ab38f7aec37f91845e89d9dcfa1c`. Per the coordinator, the later docs-only tip `3abd2c9b` is deferred until the next round.

From the ticket checkout root, ran the sole required recorded gate:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-663 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The gate exited 0 at `ba9ddc12` and again at `17ee53fd`. Closeout output was `check_gate docket-663: ok` and `gates fix/docket-663-mac-tests: ok`. `builds/docket-663/gates.json` records the exact command and passing SHA. `docket check` reported `valid: true` with existing warnings unrelated to the diff. The worktree is clean.

The first gate on `17ee53fd` failed in the unchanged `window_address::only_live_sockets_count_and_selection_is_explicit`. The fake server saw `missing or too long window message` while reading the small `Request::Send(Graph)`, before it could write a reply. This is the same reader as docket-39o, but the opposite direction, and not evidence of a reply larger than 16 KB. The seven `window_address` tests passed in isolation, and the full gate passed on the unchanged head. The failure is retained in `builds/docket-663/gate-fail-1.log`; its cause was not reproduced.

## Mac verification pending

The coordinator started the first Mac run on `2ce1ad4f4d70749afaaa1e37937efaa73728cd76` before the integration merge. The latest Linux-green candidate for the second run is `17ee53fd30db4161935d445f894ae70abceacd42`:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 bash scripts/mac/check.sh --full
```

No child agents or scratch windows started. Finished scratch command terminals for closeout: `t473`, `t479`, `t47d`, `t47g`, `t47h`, `t47k`, `t47m`, `t47p`, `t47r`, `t47s`, `t47x`, `t484`, `t48y`, `t495`, `t497`.
