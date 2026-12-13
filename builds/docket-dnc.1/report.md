# docket-dnc.1: workspace and guardrails

Local implementation complete; ticket acceptance remains partial. The external commit hook is not installed or tested, and Ryan has not yet approved the lint configuration. Do not close those acceptance lines.

## Commits and checkout

Branch: `feat/docket-dnc.1-workspace`, in `/home/rpmessner/dev/utils/docket-workspace`.

- `e3360409e486cfadd3a8fc5119d13601a574429b`: three-crate workspace and tested version command.
- `2ece5ae1b51f61dfefb1264ac46416f000b2f4ac`: separate lint-configuration commit for Ryan's review, including inherited lints, gate, floor, text checks and guard tests.

Both commits passed the commit hook (`tickets valid`). Nothing pushed, no PR opened, no ticket files changed. Final `git status --porcelain` was empty.

## What changed

- `crates/docket-core`: empty domain library boundary.
- `crates/docket-cli`: `docket --version`, checked output through `output.rs`, and a CLI integration test.
- `crates/docket-window`: dependency-free compiling library stub. No window was built.
- `Cargo.toml`: workspace metadata, release overflow checks, all 68 research lint entries. Every member inherits the table.
- `mise.toml`: `rust = "stable"`, as directed. This selects a channel, not an immutable compiler version.
- `clippy.toml`, `deny.toml`, `rustfmt.toml`: research configuration, without lint relaxations.
- `guard/`, `scripts/`: lint-floor and inheritance checks, text checks, nine Python guard tests, one gate entry point.
- `AGENTS.md`: gate commands, layer boundaries and the approval requirement for pixel exceptions. `.gitignore` adds `.pi/`.

The stub crates have no dependency edges yet: adding unused core/window dependencies produced Cargo warnings, so none were retained. The allowed direction is documented for the tickets that introduce actual callers. There is no async runtime, database or network client.

`probe-gpui/` is absent in this checkout. Read `probe/gpui-window:probe-gpui/Cargo.toml` instead: GPUI and gpui_platform are 0.3, with Wayland enabled on the latter. The coordinator confirmed the dependency-free stub and no speculative exceptions. `mod/` is byte-for-byte unchanged against the review base.

## Acceptance evidence

| Acceptance | Result |
| --- | --- |
| Release `docket --version` | PASS: fresh `cargo build --release --workspace --locked`, then `./target/release/docket --version` printed `docket 0.1.0`, exit 0. |
| Gate on clean checkout | PASS: empty Git status, `cargo clean` removed 299 files, then `scripts/gate.sh` exited 0. Rebuilding did not dirty the worktree. Uses this machine's installed toolchain and advisory database, not a hermetic fresh machine. |
| Deliberate unwrap on scratch branch | PASS: `env::current_dir().unwrap();` in CLI main caused gate exit 101 with `clippy::unwrap_used` and `clippy::unwrap_in_result`. Source restored. |
| Hook refuses lint edits but permits dependency additions | OPEN: outside this build's permitted files. Exact proposed rule and tests below. Existing commit success is not evidence of the new protection. |
| Ryan approves lint configuration | OPEN: review commit `2ece5ae` in coordinator's PR. |

Tools: rustc 1.100.1, Cargo 1.100.1, Clippy 0.1.100, cargo-deny 0.22.3. Installed cargo-deny through the allowed cargo install command in Herdr terminal `t15`; it exited 0. Terminal removal is left to the coordinator.

### Red/green and guard probes

- RED: `cargo test --workspace` with empty `main` failed the integration assertion: stdout `[]`, expected literal `docket 0.1.0\n`. This was an assertion failure, not a compile failure.
- GREEN: implemented argument handling and checked stdout; the same test passed. Final clean gate also passed it.
- Production unwrap probe: [full failure output](evidence/unwrap-probe.log).
- Removing `[lints] workspace = true` from the window manifest made `python3 scripts/lint_floor.py guard/lints.floor.toml Cargo.toml` exit 1: `docket-window: must inherit workspace lints without overrides`. Restored immediately.
- Nine Python tests pass, including weakened/missing/new-allow entries, priority changes, missing overflow checks, strengthened lint acceptance, text violations, missing tests, build scripts and compiler-lint bypass config.
- Fixed a text-guard false positive found by the gate: `_ =>` match arms are not discarded `_ =` assignments. A regression test covers it.
- Fixed Clippy's `assert_is_empty` warning by comparing stderr to an empty byte string, preserving the assertion.

Scratch branch `scratch/docket-dnc.1-unwrap-probe` remains at `2ece5ae`. The safety hook refused the required force-delete cleanup. I reported the refusal and did not work around it. Returned to the assigned feature branch; no probe code remains. The hook also rejected a message quoting the blocked command; a reworded report reached `t1`.

## Pixel arithmetic: approval still required

No lint was relaxed. Likely pixel-operation lints are:

- `float_arithmetic`: ordinary f32/f64 arithmetic.
- `arithmetic_side_effects`: potentially overflowing arithmetic and related operations, depending on types.
- `as_conversions`, `as_underscore`, `cast_possible_truncation`, `cast_possible_wrap`, `cast_sign_loss`, `cast_precision_loss`: casts between coordinate, index and numeric types. Rust's `trivial_casts` and `trivial_numeric_casts` also reject needless casts.
- `indexing_slicing` and `string_slice`: direct coordinate-buffer or string indexing/slicing.

The lint floor permits a site-level `#[expect(clippy::float_arithmetic, reason = "...")]`; these lints are deny, not forbid. Name only lints that actually fire. Unfulfilled expectations are denied.

**The full gate currently rejects every added expectation**, because `guard/text-baseline.toml` has `max_expectations = 0`. The proposed external hook permits an ordinary Rust source expectation but refuses the required protected-baseline edit. Ryan must approve that baseline increase for the first pixel exception, or choose a different policy in this PR. This is documented in AGENTS.md and was reported to the coordinator. No broad allow or speculative exception was added.

## Proposed global commit-hook rule

This is a proposal for the coordinator to implement outside this repository, not an installed control.

For an agent-initiated commit in docket:

1. Inspect the actual Git index against HEAD, not working-tree text. Read NUL-delimited paths and staged blobs; handle additions, deletions, copies, renames and mode changes. Refuse unreadable or malformed protected configuration. Do not invoke any executable from the repository to decide permission.
2. Refuse any staged content, deletion, rename or mode change involving `clippy.toml`, `.clippy.toml`, `rustfmt.toml`, `.rustfmt.toml`, `deny.toml`, `rust-toolchain`, `rust-toolchain.toml`, `mise.toml`, `.mise.toml`, `.cargo/**`, `guard/**`, `scripts/**`, or `.github/workflows/**`. Apply protection to either side of a rename. Future golden-corpus locations must be added to this external protected set when introduced.
3. For every existing `Cargo.toml`, parse both HEAD and staged TOML. Refuse any semantic change to `[workspace.lints]`, `[lints]`, or any `overflow-checks` entry below `[profile]`. This includes removed inheritance, changed priorities, equivalent dotted/inline spellings, and additions/removals of lint tables. Reject symlink manifests. Compare semantic trees, not regex-matched diff lines.
4. For a newly added workspace member manifest, permit its lint configuration only when it is exactly `[lints] workspace = true`, has no independent workspace lint table, and does not disable overflow checks. Existing member deletion changes its protected lint tree and therefore requires human review.
5. Dependency-only manifest edits and ordinary Cargo.lock updates pass this hook. Dependency safety is still checked by cargo-deny; the hook must not block the entire manifest.
6. The initial configuration commit is the single reviewed bootstrap exception. Approval is external to this repo; do not trust an environment variable, commit message, or file an agent can edit as authorization. Subsequent protected changes require an operator-controlled approval path or a human commit.

The source code's reasoned `#[expect]` is not itself a protected manifest edit. Its count remains governed by the protected baseline. The rule must run for Pi through house-guard as well as Claude's commit path. Direct source edits are not prevented by a commit hook; this protects publication of configuration changes.

### Required hook tests

Use isolated fixture repos and synthetic staged trees; assert both refusal and permitted controls through the real hook entry point:

- Refuse changed `unwrap_used`, removed lint entries, new allow, changed group priority and removed member inheritance.
- Refuse all protected-tool file additions/edits/deletions; protect rename sources and destinations and executable/symlink mode changes.
- Refuse lint edits expressed with dotted keys or inline TOML and malformed TOML; refuse new member manifests without inheritance.
- Refuse disabled release/profile overflow checks and edits to the floor or expectation/test baseline.
- Permit dependency-only additions/updates/removals in root and member manifests, including target-specific and workspace dependency tables; permit accompanying lockfile updates.
- Permit a new crate manifest with exact workspace lint inheritance and ordinary source files. Refuse a dependency addition combined with a lint change in the same commit.
- Permit ordinary source edits (including a reasoned pixel expectation) at the hook layer; independently assert that the current gate rejects the expectation-count increase.
- Stage a protected change, then restore only the working-tree copy: refusal must persist. Stage a clean dependency addition with an unstaged lint change: permission must follow the staged tree.
- Verify equivalent TOML formatting alone does not count as a semantic lint change. Ordinary source-only commits continue to pass.
- Exercise the reviewed bootstrap approval through an external owner-controlled mechanism; repo-local text and agent-controlled environment must not forge it.

## Review against 2497a79b8c310129111363498462f57bea2bbcf2

Reviewed locally, sequentially, with no child agents.

### Standards

No open blocking code finding. Core/window boundaries remain stubs; no speculative runtime or state machine was introduced. Terminal output is checked and typed. Fixed the stderr assertion and text-guard false positive during implementation. Lint grouping comments follow the prescribed research table rather than an invented convention.

Declined to judge: future parser/domain types and window interactions, which do not exist in this ticket. Verdict: ready for review.

### Spec

Local requirements pass. OPEN acceptance dependencies: external hook installation/verification and Ryan's configuration approval. These are explicitly assigned to the coordinator, not silently omitted. The coordinator approved no GPUI dependency and no speculative pixel exceptions. No app functionality beyond the requested version seam was built.

Declined to judge: later docket verbs, full window behavior and cutover. Verdict: local implementation ready; full ticket not ready to close.

### Risk

The shared lint table is the main blast radius. Safety fact: every present workspace crate inherits it, and the actual gate rejects violating production code. Proof level 4: real unwrap rejection plus removal-of-inheritance probe, both restored; final clean rebuild passes.

Cleared: `mod/` untouched; no GPUI build or dependency churn; no service commands; no external hooks edited; no pushed commits. Floor checks also preserve group priorities, closing a precedence gap in a level-only check.

Remaining risks:

- `AGENTS.md:39` records the pending external root of trust. An agent can otherwise weaken both a repo-local checker and its floor. High consequence until the coordinator installs the proposed hook.
- `mise.toml:2` follows moving stable, as instructed. Future lints can break the gate; current tested versions are recorded above.
- `scripts/guard_text.py` is deliberately a conservative text scan, not a Rust parser. Comments/strings may produce false positives; aliases, generated code, alternate syntax and externally supplied compiler flags are not a complete adversarial boundary. Test-count baselines count source attributes, not executed behavior. Review and the external hook remain necessary.
- `guard/text-baseline.toml:2` blocks the first legitimate pixel expectation until approval. This is intentional and prominent above.
- `deny.toml:5` retains the approved license list, so cargo-deny warns that Apache-2.0 and Unicode-3.0 are not used by this dependency-free workspace. Rust/Clippy output is warning-free; these two cargo-deny notices remain.

Cheapest pre-merge checks: rerun `scripts/gate.sh`, the external staged-tree hook tests above, and review the isolated lint commit. Verdict: local checks ready; external hook and approval still open.

## Final gate output

Full output: [final-gate.log](evidence/final-gate.log), exit 0 after `cargo clean` on the clean committed checkout.

```text
Rust integration tests: 1 passed; 0 failed
Core/window unit and doc tests: 0 tests (stubs)
warning[license-not-encountered]: Apache-2.0
warning[license-not-encountered]: Unicode-3.0
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 3 crates)
text guard ok (1 tests, 0 expectations)
Ran 9 tests in 0.224s
OK
```

Fresh release build then printed `docket 0.1.0`. `git diff --check` passed; `foreman check` printed `tickets valid`; final Git status was empty.

## Coordinator follow-up

1. Review/publish the two commits; obtain Ryan's approval of `2ece5ae` and the pixel-expectation baseline policy.
2. Implement and test the global hook outside this repo. Keep hook acceptance open until both rejection and dependency-addition controls pass.
3. Clean up the retained scratch branch and finished install terminal `t15` under coordinator authority.
4. Update the ticket/spec as agreed, then close only after the remaining acceptance lines hold.
