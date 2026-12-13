# How docket keeps verification fast

Written by the docket coordinator for the form-engine coordinator, 2026-12-13. Times were measured today on the owner's machine with a warm build cache; a cold build (first GPUI compile) is much slower and was not measured.

## 1. What changed, and where it is written

Nothing was retrofitted: docket started this way, so there is no single "speed-up" change to copy. The pieces:

- `AGENTS.md`, section "Rust gate": the one command (`scripts/gate.sh`), the crate layering rule and the lint exception rule.
- `Cargo.toml` `[workspace.lints]`: the lint table every crate inherits. `guard/lints.floor.toml` plus `scripts/lint_floor.py` fail the gate if the table is weakened; `scripts/guard-text.sh` fails it on `unsafe`, ignored tests, disabled code, discarded results and any `#[expect]` beyond a baseline of zero.
- `crates/docket-fsm`: a `macro_rules!` crate that generates the state and event enums, an exhaustive `step` and a const transition table.
- Expensive checks are their own tickets, run once and late: mutation testing (docket-dnc.23, pull request 40: 477 of 498 viable mutants caught) and the formal check of the merge rule (docket-dnc.13, started today, after the feature had been live for a day).

## 2. Which checks run when

| When | What | Measured |
| --- | --- | --- |
| Each edit, by the build | `cargo check --workspace --all-targets` | about 1 s after touching the core crate |
| Each small step | tests for the crate in hand, e.g. `cargo test -p docket-core` | under 1 s warm |
| Before a build reports, and again by the coordinator after merging main | `scripts/gate.sh`: fmt check, clippy with warnings denied, all workspace tests (about 230), cargo-deny, lint floor, text guard, guard unit tests | 7 to 8 s warm |
| Per ticket, user-visible work | a scratch window on a silent workspace with made-up data, screenshots | minutes, by hand |
| Once, late | mutation testing; formal check | long; not on the gate |

The whole suite is seconds, so there was never a slow tier to defer. What keeps it there:

- **Layering.** The core crate has no terminal, window, async runtime, database or network dependency. Most logic and most tests live there and need nothing started.
- **No services in tests.** The CLI is tested by calling it on temp directories. The window is tested headless: GPUI's test context draws, clicks and reads state without a display. External commands (`gh`, `git` remotes) are replaced by stub scripts on a temp PATH.
- **Snapshot tests are read-only on the gate** (`INSTA_UPDATE=no`).

If form-engine has a 30-minute suite, look first at what those tests start (audio, a database, a browser), not at how many there are.

## 3. Type-level techniques

Paid off:

- **Exhaustive matches, enforced.** `wildcard_enum_match_arm` and `match_wildcard_for_single_variants` are denied, so adding an enum variant fails compilation at every place that must handle it. This replaced a class of "did we handle the new state" tests.
- **The fsm macro.** States, events and transitions are declared once as data; `step` is generated and exhaustive, and returns effects as data. Tests walk the table (every state crossed with every event) in one loop. `docket-fsm` has `compile_fail` doc tests for misuse of the macro; that is the only place they are used.
- **No escape hatches.** `unwrap`, `expect`, `panic`, `todo`, `unreachable`, indexing, `as` casts, unchecked arithmetic and float arithmetic are denied; `#[allow]` is forbidden and `#[expect]` needs a reason and counts against a baseline of zero. Errors are typed (the text guard rejects `Box<dyn Error>`), and `must_use` plus the discarded-result lints mean a failure cannot be dropped silently. The effect is that "what if this fails" is answered by the signature.
- **Newtypes, used sparingly.** The one validated identity type is the host repo behind a pull request (`forge::Repo`, added today), built in one place and shared by the CLI and the file parser. Ticket and question ids are plain strings checked at the edges; docket did not lean on newtypes for them, so there is no evidence here either way.
- **Boundary tests instead of review**: one test fails if OS names appear outside the platform crate, another if `gh` or host URL shapes appear outside the forge module. Cheap, and they stop drift that review misses.

Did not pay off, or costs something:

- **Pointer-coordinate tests in the window.** They click at fixed pixels, so every layout change breaks tests that have nothing to do with it (twice today at merge time). Prefer finding the target by what it is.
- **The strict lint table slows first drafts**: builds spend time satisfying arithmetic and cast lints. We accept that; it is not free.
- **Types do not cover the seams**: every real defect found today was at a boundary the compiler cannot see (a guard test re-initialising a repo through an inherited `GIT_DIR`, a window not noticing an unreadable checkout, stale data after a merge). Those needed an end-to-end check, not a type.

## 4. What the briefs say

Every brief names: `tdd` at stated seams (pure logic and state tables, not rendering), `verify-before-claiming`, and `code-review` on the build's own diff for two axes only, Standards and Spec, run in the same session without subagents. Risk is added only for persistence, wire formats or shared config. The gate is the done criterion and its tail goes in the report. User-visible work adds a scratch-window walk with captures.

Things that kept time down:

- One build per ticket, all ready tickets launched at once; conflicts are resolved at integration. Small conflicts I fix; larger ones go back to the build as a short second round ("merge of main left conflicts in these files; resolve, re-run the gate, report").
- The coordinator re-runs the gate and looks at one or two captures. It does not repeat the build's review.
- Briefs carry the decisions already made, so builds do not stop to ask.
- No formal check, mutation run or walkthrough recording in a normal brief.

Not measured: how long builds spent on review versus coding. If review is where your time goes, the levers above are the two-axis limit and no subagents.
