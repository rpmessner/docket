# docket-dnc.38 — Go store

Branch `feat/docket-dnc.38-go-store`, base `80ee29bc6b610e1d0e6ad27f646a52eb9787caf9`. Clean worktree. No push or PR.

- `2a235768aa407bce8f900fb7ab0689b658994065` store, readers, CLI, window, tests, four legacy field removals
- `9dce166f3a98705366fab7377f8a2f1d1ad5a9e3` decision 33, design, README, AGENTS

## Before merging or syncing the cleanup

Do not let a checkout lose its only legacy fields before copying them. I did not migrate or mark anything in a real repo. Coordinate with the owner; agents must not pass `--owner` in real repos.

1. Pause dispatch, retire old window writers and use the new binary (built here at `target/debug/docket`). In each main checkout (dotfiles, skills, docket, form-engine), capture `docket ready --go --json` and check for local or committed `go:` fields. Use the checkout that still carries the approvals, not this cleaned branch.
2. Have the owner run `docket go --migrate --owner` there. It copies marks without modifying Markdown and prints the files still carrying fields. It does not overwrite a live mark. Compare `docket show ID --json` and the queue; include removal of only the listed fields in PRs. This branch already removes the four below. If main no longer has them, use a checkout of the approved base sharing that clone's Git common directory, after confirming they are still wanted.
3. For any `[builds.repos]` caps, have the owner run `docket build-limit N --repo --owner` in the matching checkout before dispatch resumes. Old prefix caps are no longer applied. Retire the obsolete table; `[builds].global` stays in user config. Verify `docket capacity --json`, `docket check` and `docket ready --go --json`. Restart the window with the new binary. No marks or repo cap travel to another machine or fresh clone after cleanup.

Scratch migration of the actual base tickets produced these files under `$(git rev-parse --git-common-dir)/docket/go/`:

```text
docket-dnc.37   {"by":"owner","at":"2026-12-13T21:00:19.561097809Z"}
docket-dnc.37.3 {"by":"owner","at":"2026-12-13T20:59:57.466809794Z"}
docket-dnc.37.4 {"by":"owner","at":"2026-12-13T20:59:58.965789802Z"}
docket-dnc.37.5 {"by":"owner","at":"2026-12-13T21:00:00.343050252Z"}
```

`docket/build-limit` is a decimal u32. `docket/migrated/<id>` remembers the consumed legacy timestamp so clearing a mark cannot revive it from the same legacy field. An unmigrated live legacy ticket refuses ordinary edits rather than silently losing approval. Stale closed marks are hidden; the owner can delete them with `docket check --clean-go --owner`.

## Decision 33

> The record (tickets, questions, notes) is files in Git. Live steering (Go marks and the repo build limit) is files in `<git common dir>/docket/`. Derived data (indexes, caches) may use other storage later, but must be rebuildable and is never the source of truth.

Questions and their publication workflow are unchanged per the accepted follow-up, not the original broader ticket wording.

## Verification

- Red first: linked `ready --go` returned `[]` after a main mark; old batch ignored a read-only store. Green: `python3 crates/docket-cli/tests/commands.py "$PWD/target/debug/docket"` 24 passed, including linked writes, clean status, fast-forward editing the ticket, fresh clone, racing writers, migration, limits, malformed and stale marks. `docket check` and the new binary's `check --all` valid. Both commit hooks passed.
- Base archive in a scratch repo: migration left status clean. After substituting the four cleaned tickets, check stayed valid and `ready --go` SHA-256 stayed `9701cb92086b457d822e597782442ed366a143359e8100b2b04acbae26dde960`.
- Silent workspace 15, isolated runtime/config/state, no hc on PATH. Linked window PID 424192 cleared test-1; main CLI saw an empty queue, then set Go. Same drawer changed from “Mark go” to “Go · clear” without restart. Screenshots compared at `/tmp/d38-ui.OcEdry/zoom.png`. Both statuses clean. Scratch windows closed; only PID 352966 with runtime `/run/user/1000` remained. Recording hc test `input_tests::wake::graph_batch` passed, including one notice across repeated reloads and Undo.
- `scripts/gate.sh` exit 0 (`/tmp/d38gate3`), tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (232 tests, 0 expectations)
Ran 10 tests in 0.270s
OK
```

## Standards

Reviewed against the base. No protected edits, new dependencies or lint exceptions. Store I/O is in core; existing status, limit controls and wake machines retain their transitions.

## Spec

No outstanding brief items. Git resolves common and per-worktree directories. Watches arm before reads, including missing store ancestors. Direct JSON marks and epic inheritance remain distinct. Unknown IDs are checked against the current checkout, so a branch predating a marked ticket can report an unknown ID; do not delete it on that evidence.

## Risk

Cooperating writers take the existing checkout lock and an exclusive common-directory lock; readers share the latter. Two scratch writers agreed on one timestamp or refused a stale snapshot. Batch stages everything, rolls back published files on rename errors, and Undo checks the exact marks. Staged `.tmp` remnants are ignored (tested). This is not a crash journal: a hard kill between individual renames can leave a partial batch and the existing checkout lock may need recovery. No forced process kill during publication or power-loss test. No cross-machine replication.
