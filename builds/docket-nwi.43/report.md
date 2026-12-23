# docket-nwi.43 — partial: full gate blocked by the base

`docket check`, `docket update --body`, and `docket new` now name the ticket and say to write `Yes` or `No` alone when the answer adds text on the same line. `Yes`, `No`, and `Specified` with quoted lines keep their existing parsing and storage. Other legacy proposal gaps remain advisory in `docket check`.

- `8a3cf76c7428b14f10670a82c405f06b6e2023d9` — validation and regression tests
- `185b2edd97267b40003bbe8532a7c5fbaf17d7c4` — typed CLI check fixture; final HEAD

## Evidence

- **Red:** `cargo test -p docket-cli --no-default-features --locked --test work_approval same_line_prose` failed all three new refusal tests before the fix. `check` returned exit 0 and `valid: true`; updating an approved ticket returned exit 0 and saved the malformed answer; `new` returned only the generic visual-answer diagnostic. The final `new` assertion, including the allocated child ID, also failed on the original code. Terminals: `t687`, `t68j`, `t68m`.
- **Green:** `cargo test -p docket-cli --no-default-features --locked --test work_approval` passed 15/15, including all three refusals, unchanged ticket files on refusal, and the three valid answers through `new`, `check`, and `show --json`. Focused Clippy with warnings denied also passed (`t69c`).
- **Existing tickets:** `target/debug/docket check --json` in the build worktree found exactly one new error: `tickets/docket-yvy.md:33` had `No (command line and check text only; …)`. I did not edit tickets. The coordinator repaired this in the main checkout; I ran the same rebuilt binary there and got `valid: true`, `errors: []`.

## Final gate

Ran from `~/dev/utils/docket` after the final commit, in Herdr terminal `t69d`:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.43 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`check_gate docket-nwi.43: ok`, `gate: fmt 2s`, `gate: clippy 2s`. The workspace tests then failed only on the brief's known base failure, `tests::host_protocol_stays_in_forge` (`crates/docket-core/src/slots/reading/collision_model.rs:341`). The gate exited 101 and did not reach later steps. No passing HEAD was recorded. Raw output: `~/dev/utils/docket/builds/docket-nwi.43/gate-fail-2.log`. The first gate failed on lint in the new test; `185b2edd` fixed it, and the second gate passed Clippy. Remaining: rerun the full gate once the baseline fix is on the build base. No baseline or protected files were changed.

## Review notes

- **Standards:** Fixed the new test's untyped JSON and empty-output assertion after the first gate flagged them. Rustfmt and all-target workspace Clippy then passed. No open findings in the diff. Declined to judge unrelated slot code.
- **Spec:** No open findings. The selected answers and `visual` values are unchanged; only a leading `Yes` or `No` with extra same-line text gets the new hard error. The old `Yes or No` placeholder still counts as missing. No help or window changes.
- **Risk:** No open findings in the diff. The write tests exercise the real CLI and compare the scratch repo byte-for-byte before and after refusal; the acceptance tests confirm unchanged visual JSON and pickup. The worktree ticket sweep found the one compatibility issue listed above. Full-gate status remains unverified because of the base failure.

No interactive test agents or previews were started. Other exited command terminals: `t68t`, `t68z`, `t691`, `t697`.
