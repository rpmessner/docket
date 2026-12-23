# docket-nwi.40 — Record abandonment through owner confirmation

Docket files an ordinary **Abandon this build?** confirmation. The owner uses the existing **Accept** button. The question names the ticket, numbered brief, effective terminal, and reason. An open question, a written “yes,” or an ordinary confirmation without the sidecar does not authorize retirement. Reopening revokes the active acceptance. No window source changed, and Docket never retires a build.

The typed record and one-time outcome live in `.git/docket/questions/<question-id>.abandonment.json`, under the existing question protection and write lock. The question’s Markdown and JSON shape are unchanged. The sidecar binds to that protected question’s ID, creation time, ticket and displayed ask. Its version-1 fields are `version`, `kind`, `ticket`, `created`, `build`, `reason`, and, after handling, `outcome: {"acceptance": "…", "detail": "…"}`. Consume the CLI, not this file. No ticket-note persistence was retained. The after-the-fact retirement receipt is unchanged and cannot authorize a retirement.

`build` is the absolute path to the numbered launcher brief plus the effective loop terminal. Dispatch allocates the brief with `doc path brief --next` and creates it exclusively; retaining earlier briefs means the next build cannot reuse the identity even if branch and terminal strings repeat. A restart on the same brief changes the effective terminal, and a restart without a replacement terminal has no current identity. This describes the recorded launch, not a live Herdr probe.

## CLI and runner contract

Run in the ticket repo’s main checkout. Illustrative IDs and paths:

```sh
docket instruction abandon app-1 --reason 'Scope changed' --json
docket instruction list --json
docket instruction list app-1 --json
docket instruction outcome app-q-0123456789abcdef --acceptance '2026-12-21T12:00:00Z#1' --detail 'Retirement confirmed' --json
```

`abandon` returns `{"id":"app-q-0123456789abcdef"}`. It only files the question. A second unresolved abandonment question for the same build is refused and names the existing question. A missing launch is refused.

`list` returns an array, empty before acceptance if there are no other instructions. Exact row shape:

```json
{"id":"app-q-0123456789abcdef","kind":"abandon","ticket":"app-1","build":{"brief":"/repo/builds/app-1/brief.md","terminal":"t2"},"reason":"Scope changed","acceptance":"2026-12-21T12:00:00Z#1","state":"pending"}
```

The only states are `pending` (accepted and matching), `stale` (accepted but missing or different current build), and `handled` (outcome saved). `outcome` returns one row of the same shape with `state: "handled"`. Pass `acceptance` unchanged; it identifies the exact accepted revision. An unknown, revoked or changed acceptance, or an already-handled ID, exits 2 without another outcome.

- **`instruct.py`:** file abandonment via `docket instruction abandon`; do not emit or interpret a legacy instruction note for it. Use `docket instruction outcome` for this kind, not the legacy `outcome` or stop-hold path. The typed ID is a question ID, not a 12-hex note ID. Keep stop, resume and ordinary instructions on their existing paths.
- **`go-state.py`:** read `docket instruction list --json` separately from note-based `pending_instructions`. Dispatch only `kind == "abandon"` with `state == "pending"`. Carry `id`, `kind`, `ticket`, `build.brief`, `build.terminal`, `reason`, `acceptance`, and `state`. On a failed or unreadable list, do not act. Re-read under the runner's retirement lock and verify the same identity and acceptance before retiring; then verify retirement before recording the outcome. An old wake or ordinary confirm is not enough.
- **docket-nwi.35:** add the three CLI commands and the exact fields above to the consumer contract when the runner adopts them.

## Review notes

- **Standards — ready.** Reviewed the diff against `55b1b39a69c76835d2183edd9acc6d1a406de80d`. The abandonment state table declares replacement and outcome transitions. The existing question lock and publication path serialize writes. Fixed the help examples, parser route inventory, lint-limit and ignored-test findings from the intermediate gates. No protected files or Skills files changed.
- **Spec — ready.** The CLI tests cover missing build, non-owner refusal, the displayed-card requirement, ordinary confirmation and written “yes” refusal, same-build duplicate question, replacement with reused branch and terminal, restart, reopen, one outcome after retirement, and the old receipt not authorizing anything. The test-first runs saw missing recording/outcome, duplicate creation, stale projection and direct-CLI acceptance failures before the corresponding fixes. The final instruction suite has 11 tests, none ignored.
- **Risk — ready for runner integration (proof level 4).** A CLI built from the pinned base read the open question with the sidecar present, then read the answered question after the outcome. Its final `question ls --json` bytes matched the new CLI's. The merge verifier also passed against both external guard implementations. The scope assumes the existing protected question boundary; a Git-tracked copy alone cannot authorize retirement. The old-reader test uses the same scratch store, not a live Mac or cross-machine sync. Actual retirement, just-in-time recheck, and race handling belong to the runner and were not exercised here.

## Evidence and final gates

Commits: `a83f617a`, `da37443a`, `687a3e7f`, `568a38d6`. Passing HEAD: `568a38d696bd83e0c38cc7dfdefaf4bbd966055d`; worktree clean. `docket check` returned valid with no errors and existing ticket warnings.

`closeout.py gate` ran from the main checkout in `t64b`, with the coordinator-approved longer limits (`timeout 7500`, `--gate-timeout 7200`). The first two queued attempts (`t5zv`, `t60w`) were stopped before checks to respect the owner's gate ordering. Intermediate gate failures are in `gate-fail-1.log` through `gate-fail-3.log`; all reported problems were fixed before the final run. Exact final command list in `gates.json`, in order, all exit 0:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 DOCKET_COMPAT_READER="$PWD/.pi/compat-55b1b39a/target/debug/docket" cargo test -p docket-cli --no-default-features --locked --test instruction question_reader_ignores_abandonment_sidecar
python3 -B -m unittest discover -s .agents/skills/verify-merge
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"
```

```text
check_gate docket-nwi.40: ok
gates feat/docket-nwi.40-abandon-instruction: ok
```

The receipt names the tracking ref `29730edbf4c0191cd17c404208c147a63857b16d`; review and compatibility stayed pinned to the brief's base. No child agents, preview, or scratch window were started. No changes pushed or merged.
