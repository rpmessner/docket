# docket-hp7.2 — Design verification

Ready for coordinator review. Clean branch `feat/docket-hp7.2-design-verify-verbs`, HEAD `b8dd17705d56755ab78f4866059085fd1ea88f49` includes the requested integration tip `7f8413e`. Commits: `7aaee0e` core and fixtures, `289d8c9` CLI and contract, `07ecb20` broken-pipe fix, `d73573a` shared test image helper. No push, PR, ticket close, scratch terminals, agents or windows.

`pull verify-design` checks one literal brief value. `pull check-body` reads a UTF-8 file and runs the same core Markdown parser and review function as the window. An explicit build list replaces branch hints. Both load current picks from the main checkout. Contract: `docs/specs/design-verification.md`. No new approval, record writer, dependency or window code.

## Evidence

- `cargo test -p docket-core --locked --lib design_review`: 11 passed. `published::december_15_bodies` compared complete reviews with the window path for l4f, qy5, ho9, 7vd, 3v5, bmw and khr. `cmp` confirmed each `.body` matches its main-checkout `pr.md`. Pick fixtures specify identities and changes independently, with synthetic proposal pictures. `publication_requires_exact_build_membership_and_selected_changes` covers mixed builds, missing, duplicate, unknown and extra tickets, stray designs and unapproved rows.
- CLI-only binary, help and question tests passed. `linked_checkout_replays_the_current_pick_and_checks_the_body_without_writing` uses a scratch linked checkout, actual answered design and strict v1 JSON decoding. Checks missing label, wrong question/hash/option, supersession, missing row, unpinned URL, stale head, missing Visual change, stale body pick, reused mockup and unchanged question bytes. `a_closed_reader_cannot_turn_a_gap_into_success` failed before the fix and passed after.
- Main-checkout `docket check`: valid, no errors; unrelated warning for docket-4bo.13. Final `git diff --check 7f8413e...HEAD` clean. No remaining implementation work. Coordinator owns publication; the skills repo still needs the caller switch.

## Review against e8a700d4fa678c1c11b7b86f750b441e4fdb7342

- Standards: fixed the staged document layout refusal with coordinator-approved `.body` fixtures. First gate caught a host literal in `design_review/tests/published.rs`; reused the image helper in `tests.rs`. Forge boundary and full gate passed. No open findings.
- Spec: fixed an important false-success path in `docket-cli/src/pull.rs`: `main` normally accepts broken stdout pipes. Verification now propagates output failure. No open findings. The checklist uses rendered Markdown rather than Python's raw regex restrictions.
- Risk: level 4, executable tests. Publication and window reviews compare equal on all seven bodies. The CLI replays the bound owner pick and rejects a superseded one. No changes to question replay, receipts, `pull show`, live head pinning or merge guards. No open findings. Did not assess live GitHub availability, picture content or the external guard suite; these offline checks do not establish merge authority.

## Final gate

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0 at HEAD. Log `/tmp/docket-hp7.2-gate.6cJ6Yu` (808 Rust test passes including the repeated boundary test; missing evidence/recommendation warnings from CLI tests).

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (816 tests, 0 expectations)
Ran 10 tests in 0.289s
OK
```

## Python checks → commands and fields

Require exit 0 and `{version: 1, complete: true, gaps: []}`. Otherwise stop. Each gap has `subject`, `item`, `reason`; errors may have no JSON.

- `launch.py:check_approval` → `docket pull verify-design "$line" --json` once per value after `Design: `. `Tickets` / `design label` identify ticket problems; `Design` covers malformed, unreadable or absent current approval. `question`, `proposal`, `option` identify mismatches. Kind, status, one owner pick, binding, pictured changes and supersession come from core replay. Keep brief membership, duplicate detection, unmarked/None and mockup-round policy in the caller.
- `closeout.py:template_lines` / `capture_sections` → `docket pull check-body "$pr" "$target" "$head" "${tickets[@]}" --json`. Core selects rendered Summary/Evidence and table cells. `Summary or Evidence section` flags duplicates. Retain outer template order/footer checks; the verb does not enforce Python-only source formatting bans.
- `check_captures` → same body command. `Tickets` checks the manifest; `Design` checks each current identity (verify brief lines separately). `Visual change` checks selected descriptions; `Evidence` flags stray rows; `Before` / `After` check coverage, image count, origin, immutable path, proposal reuse and duplicate captures. `screenshots` enforces the viewer limit. `Captured` checks both full revisions. `subject` identifies the ticket or ticket/change.
- `check_publish` and `push` → rerun verification at the existing checkpoints with fresh pins and the reviewed file; keep final brief recheck, file identity, Git, GitHub, publication and receipt handling in the caller.
