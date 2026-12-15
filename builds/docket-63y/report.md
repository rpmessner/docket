# docket-63y — ready for coordinator review

Branch `fix/docket-63y-pull-show-after-merge`. Merging `origin/feat/docket-dnc.37.3-split-desk` reported already up to date.

- `02035e8e4fdae5937757bf1963dfb4acb4dfa59b` — watch JSON and merged history tests/spec.
- `ab82828b6db182638c7e5bf7e08c675b046b16e1` — CLI guidance, warning, tests and spec.

`pull show --json` now identifies `approval_store: "watch"` on both success shapes. The command has no live merge state and reads no questions. A merge leaves a valid watch receipt true and a missing receipt false, even with a matching accepted question. Reporting live state would require a new network lookup. No change to `approved`, merge guards or closeout. For skills: keep reading questions for ticket repos, not this command. With a headless acceptance followed by an acceptance at H, only the latter passes the open H predicate; both count as history at H. Only the latter proves the head.

`check --help`, migration help, `--skill` and the warning now direct only coordinators to remove a stale mark, in the main checkout after the ticket is closed there. No owner flag or permission change.

## Review against 36f690204183ed3f848a322ee000d966e83870cd

- Standards: wrapped the long option description. No protected files changed. Existing parser table already covers both paths; no new command or root help change. No open findings.
- Spec: fixed the hidden cleanup option and clarified the guide's blanket ban on mark changes. Scratch store replay characterized existing behavior; merged `gh` stand-in remains uncalled. Missing JSON key and guidance assertions failed before changes, then passed. No open findings.
- Risk: the additive field is CLI-only, not written to strict receipt files. Found/missing/invalid receipt and linked-checkout refusal tests pass. Strict external JSON consumers may need to allow the field. Reconcile the output wrapper with docket-uj3 at integration. No Critical or Important findings.

## Verification

63 focused tests passed. Core-only testing initially failed because `docket_platform::checkout` needs `docket-platform/client`; enabling it or testing with CLI works. Separate build configuration issue for coordinator triage. Main checkout `docket check`: valid, no errors, 28 warnings. `git diff --check` clean. Only the pre-existing untracked `tickets/docket-63y.md` remains in this worktree.

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Log: `/tmp/docket-63y-gate.log`. Rust results including boundary rerun: 557 passed, 0 failed, 0 ignored. A scratch question emitted missing evidence/recommendation warnings. Final output:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (559 tests, 0 expectations)
Ran 10 tests in 0.268s
OK
```

## Try it

From this worktree run `target/debug/docket check --help` and `target/debug/docket --skill` to see the coordinator rule. `XDG_DATA_HOME=$(mktemp -d) target/debug/docket pull show https://github.com/demo/app/pull/42 --json` should show `approval_store: "watch"` and `approved: false`. CLI only: no preview, database, browser, recording or scratch terminals. Publication and ticket close remain with the coordinator.
