# docket-gkh — ready for coordinator review

Branch `feat/docket-gkh-launcher-contract`, base `8dc1f5a891573b469f60122a7c6f22e3a9124c68`. Fetched and merged `origin/feat/docket-dnc.37.3-split-desk` before the gate: already up to date.

- `54a9125a530bc641c0233a6eb08407b13ce2726a` — fix local design holds. The configured scratch hold reproduced exit 2, `expected an open question or step in a configured repo`. The lookup called `show_with_design` inside `with_store`, trying to take the same write lock twice. Creation and retirement now validate the record and chain under the existing lock. External reads keep the original lock path.
- `33f2d777e6ceb3410f3f2d25c948ad6a846f6da0` — independent typed JSON assertions in `crates/docket-cli/tests/tests/design/launcher.rs`, field list and rerun instructions in `docs/specs/design-approval.md`, scratch checker in `.agents/skills/verify-launcher/verify-launcher.py` per t1fx. No change to question JSON or the skills checkout.

## Real dispatch results

`python3 .agents/skills/verify-launcher/verify-launcher.py ../skills/skills/dispatch/scripts` exited 0 against skills `c265a8f9ad291fc2db89e4852761e2dd05745c65` and the local debug CLI. The checker runs `brief_design`/`check_approval`, `publication_design`, `template_lines` and `check_captures` in a temporary Git repo with isolated HOME, XDG and PATH. The allow lines print the successful return (the consumer itself is silent). Herdr is intentionally absent from scratch PATH. No terminal launch, capacity reservation, gh operation, push or publication.

```text
warning: saved but not delivered to coordinator: Herdr is unavailable
launch without pick: Design: test-5by: no matching current approval on test-q-a8d4ceaf1a45ab88; the owner must pick a pictured option on the design question
launch allowed: test-5by test-q-a8d4ceaf1a45ab88 636c530c0a3383d51952031b7cdbe92c9177d62e306e70e1efc958b799416cd3 Blue
launch wrong ticket: Design: test-9y4: no matching current approval on test-q-a8d4ceaf1a45ab88; the owner must pick a pictured option on the design question
launch unmarked allowed: test-50o
publish missing Tickets: list all build IDs on Tickets: in Summary
publish missing Design: match Design: lines to the brief in Summary
publish missing Visual change: need one Visual change: TICKET/NAME: description per selected change in Summary
```

## Standards

Ready. Fixed lossy UTF-8 and Clippy test warnings. No new dependencies, protected edits, exceptions, persistence format or state transitions. No open findings. Declined: unrelated code style.

## Spec

Ready. CLI tests cover unanswered, Neither, written Blue, pictured Blue, wrong ticket, changed evidence with new fingerprint, superseded pick, tampered image (exit 2, no JSON), ordinary choice and the configured/unconfigured hold. Ordinary design fields are omitted, null on lookup, preserving the existing ordinary wire shape. No missing consumer fields found. Declined: actual Go/capacity dispatch and merge approval belong to separate gates, not these design checks.

## Risk

Ready. Both `lookup_locked` callers are inside `with_store`; `current` still replays and validates the design chain. The hold test went red before the fix and green after, including automatic retirement after the pick. Eight focused hold tests passed, including cross-repo and duplicate-ask paths. No open Critical or Important findings. Declined: live coordinator delivery and network access, deliberately excluded from scratch.

## Final verification

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Full local output `/tmp/gkh-gate.FVXi0J`. The existing `app-1` Colour text fixture emitted missing-evidence and missing-recommendation warnings, not compiler warnings. Selected output:

```text
test tests::only_a_configured_open_ask_can_hold_another_repo ... ok
test tests::design::launcher::launcher_contract_ordinary_choice_has_no_design_verdict ... ok
test tests::design::launcher::hold_accepts_an_open_design_question_in_a_configured_repo ... ok
test tests::design::launcher::launcher_contract_rejects_a_proposal_edited_under_a_pick ... ok
test tests::design::launcher::launcher_contract ... ok
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (627 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.321s

OK
```

`git diff --check` clean. Main checkout `docket check`: valid, no errors, 31 unrelated warnings. Pre-existing untracked `tickets/docket-gkh.md` in the build worktree untouched. No scratch terminals or windows. Remaining: coordinator publication and ticket close only.

## Guard refusal

The initial shell probe was blocked before execution. Reported to t1fx; per reply only committed scratch tests used owner roles. The empty initial scratch repo was removed. Exact refusal and command:

```text
BLOCKED: Owner action or unclear target: ask the owner through a docket question.
Command: source /tmp/tmp.bMvcajLDyO/env.sh; a=$(docket new First --labels design | id); b=$(docket new Second --labels design | id); docket go "$a" --owner; image=https://github.com/demo/alpha/blob/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/$a/badge/a.png?raw=true; q=$(docket question new --ticket "$a" --kind design --title Design --ask badge --option Blue --option Neither --evidence "$image" --design-options "{\"Blue\":{\"badge\":[\"$image\"]},\"Neither\":{}}" | id); echo "a=$a b=$b q=$q" > ids; docket question show "$q" --json; HC_TERMINAL_ID=t42 docket hold "$a" --reason design --waits-on "$q"; mkdir -p docket; echo "repos = ['$PWD']" > docket/config.toml; HC_TERMINAL_ID=t42 docket hold "$a" --reason design --waits-on "$q"; echo "$b"
```
