# docket-ckt — core check

Branch `feat/docket-ckt-six-answers` against `96ae2cff22b2daee15d980cf1076cb18b97dc780`:
- `236962dcdaa94be0de87fdf0cc0672f38457fa57` — verdict, Markdown extraction, refusal diagnostics, examples and spec clarification.
- `ea1d362e1263344ce6824cfd30c63f218300715f` — review fixes and storage regression check.

`docket_core::work_approval::check(&ticket)` returns `Verdict { answers, gaps }`. Answers are `(heading including ##, text)` in template order; `gaps.is_empty()` means complete. `Gap` implements Display with the spec's exact diagnostics. No writes, CLI or window wiring. Slice 2 stays Yes: added a sentence explaining that CLI copy is visual under the spec.

## Standards
No open findings. One exported module, private Markdown scanner, no dependencies, lint exceptions or protected changes. Fixed test assertions in Result-returning tests and a Clippy boolean warning before the gate.

## Spec
Important, fixed: trimming leading whitespace in `work_approval/markdown.rs::collect` promoted nested list headings. Added a failing example, required literal flush-left headings, and covered underline section boundaries, reference definitions and link-only text. No open findings for the specified examples. The scanner covers ticket Markdown, not a full CommonMark implementation; unusual HTML and mixed nested blocks are not exhaustively verified.

## Risk
No open API or persistence findings. The only integration is a module export. `badge_proposal_lacks_every_answer` parses the tracked docket-av0, verifies the complete missing list and compares serialized ticket text before and after. Passed. No command or UI acceptance changes to judge in this slice.

## Verification
`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p docket-core --locked --lib work_approval`: 5 passed. Observed failures before fixes for the badge, empty scope, fenced example and nested heading. Covers every refusal row, combined order, short chore and all four Markdown examples (intro plus three slices). Focused Clippy passed. `git diff --check` clean. Main checkout `docket check`: valid, zero errors, 33 existing tracker warnings.

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Full output in `/home/rpmessner/dev/utils/docket-sixanswers/target/docket-ckt-gate.log`. Rust summaries including boundary rerun: 606 passed, 0 failed, 0 ignored. Output includes missing evidence/recommendation warnings. Final checks:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (610 tests, 0 expectations)
Ran 10 tests in 0.277s
OK
```

Remaining: coordinator verification, publication and ticket close. CLI enforcement and card integration belong to slices 2 and 3. No terminals or windows started. Pre-existing untracked `tickets/docket-ckt.md` left untouched.
