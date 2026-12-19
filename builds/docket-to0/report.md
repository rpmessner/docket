# docket-to0 report: docket stops depending on foreman's names

Branch `feat/docket-to0-docket-names`. The integration tip c314d2df is merged in. The gate passes at **33af7b26**.

## What changed
- **Registry** (`docket-platform/src/lib.rs`, `docket-core/src/config.rs`)
  - `registry_dir()` is now `DOCKET_CONFIG_DIR`, or else the folder holding the window's `config.toml`. That is absolute `XDG_CONFIG_HOME/docket`, or else `~/.config/docket`.
  - Docket reads `projects.toml` and `projects.local.toml` there.
  - The new `legacy_registry_dir()` keeps the old lookup: `FOREMAN_CONFIG_DIR`, or else `~/.config/foreman`.
  - `choose_registry` picks the files:
    - If docket's files exist, they are used.
    - If foreman's files also exist and their bytes differ, one notice says so. Foreman's files are only compared, never parsed, so a broken or missing foreman registry can't fail docket.
    - If only foreman's files exist, they are used, with one notice per process that names each file and where to copy it.
  - Nothing ever writes to foreman's path.
  - The registry format and the merge-by-key overlay are unchanged.
  - A file sitting where the config folder should be (ENOTDIR) counts as "no registry there". An existing window test exposed this case (see Review).
  - **Layout choice.** I put the registry beside the existing `~/.config/docket/config.toml`, so it follows absolute `XDG_CONFIG_HOME` the way the window config does. It is still the agreed `~/.config/docket/projects.toml` by default. Without `XDG_CONFIG_HOME`, it is exactly that path.
- **Author** (`docket-cli/src/write/note.rs`, `catalog.rs`): the order is `--actor`, then `DOCKET_ACTOR`, then `FOREMAN_ACTOR`, then `user`. `FOREMAN_ACTOR` is only read when `DOCKET_ACTOR` is unset. The help text is updated.
- **Lock** (`docket-core/src/repository/write.rs`)
  - Every write takes `.docket-write-lock` and then `.foreman-write-lock`, and releases them in reverse order. If the second lock fails, the first is released.
  - A code comment names docket-m5x as the ticket that drops the old lock. `legacy_registry_dir` and the `FOREMAN_ACTOR` fallback name it too.
  - The new `RepositoryError::is_write_locked()` recognises either lock name. The window's two "Another write has locked this repo" mappings (`model.rs`, `graph/batch.rs`) now use it.
- `docs/platform.md` describes the new lookup. `docs/specs/*` are historical records and are left as they were.

## Evidence
- Tests added or updated:
  - `documents.rs::docket_registry_wins_and_foreman_registry_is_a_noticed_fallback` covers these cases:

    | Case | Result |
    |---|---|
    | Only foreman's registry | Works; exactly one notice naming both copy targets |
    | Identical copies in both places | No notice |
    | Copies differ | Docket's prefix wins and foreman's is ignored, with one notice |
    | Foreman file broken | Still works |
    | `legacy` folder removed ("uninstall foreman") | Works with no notice |
    | Config folder replaced by a file | Falls back to foreman's |

    The test also checks that foreman's file is byte-for-byte unchanged.
  - `write.rs::busy_lock_and_invalid_options_do_not_change_files`:
    - Holding only `.foreman-write-lock` blocks a new writer. This is the case of an old docket or foreman process.
    - Holding only `.docket-write-lock` also blocks a new writer.
    - Neither failure leaves the other lock behind.
    - A later write succeeds and releases both.
  - `write.rs::note_author_prefers_docket_actor_then_foreman_actor` covers the plain, legacy-only and both-set cases.
  - The `directories.rs` platform test covers the default, relative-override and absolute-XDG paths for both registries.
  - Existing tests that write a registry now use the `projects*.toml` names. The write-test fixture writes identical `projects.toml` and `foreman.toml`, so `DOCKET_COMPARE_FOREMAN` still works.
  - The `commands.py` contention regex accepts either lock name.
- Real-machine check, read-only: from `/tmp` I ran `target/debug/docket doc path brief sk-abc` with the real HOME.
  - It printed: `docket: reading foreman's project registry; copy ~/.config/foreman/foreman.toml to ~/.config/docket/projects.toml to stop depending on foreman`.
  - It then resolved `~/dev/utils/skills/builds/sk-abc/brief.md`.
  - Nothing was written.

## Final gate
Run from the main checkout after merging c314d2df:
`timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-to0 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
Output: `check_gate docket-to0: ok` / `gates feat/docket-to0-docket-names: ok`, exit 0, at HEAD **33af7b26**. This is a rerun after the docket-m5x comment change. `boundary.rs` still matches its pinned digest `3a9b3324…`.

Earlier gate runs failed twice; both are fixed:
1. `wake::coordinator_controls` failed with ENOTDIR on `<XDG>/docket/projects.toml`. The test puts a file at `XDG_CONFIG_HOME/docket`. Fixed in eb14b075 by treating ENOTDIR as absent.
2. The `guard-text.sh` checksum failed because I had added `"DOCKET_CONFIG_DIR"` to the owner-pinned `docket-platform/tests/boundary.rs`. Reverted in 4b82d176: the file is back to its pinned digest. The new variable is still read only inside docket-platform. Adding it to the boundary list would need the owner's review, so that is optional follow-up.

## Commits
- c128deff: registry and `DOCKET_ACTOR`. The first commit picked up the actor change while staged, so I amended the message to cover both.
- 28908001: both write locks.
- 4396baba: merge of the integration tip.
- eb14b075: ENOTDIR counts as no registry.
- 4b82d176: boundary list reverted.
- 33af7b26: the `docket-TODO` placeholders now read docket-m5x.

Earlier I also merged the tip from before c314d2df.

## Review
**Standards**
- Clippy is clean under the workspace denies (no `ok()`, indexing or arithmetic).
- One process slip: I wrote one edit to `config.rs` with a python heredoc instead of the edit tool. The content was reviewed afterwards and the guard didn't refuse it. Everything else used edit/write.
- `git commit` hit a transient `index.lock: File exists` several times. A plain retry a few seconds later worked. Something else seems to touch the worktree index briefly; I didn't investigate.

**Spec** (docket-to0 "How to check")
- Docket-only registry: works.
- Foreman-only registry: works, with one notice.
- Author and lock work under the new names, with tests for both names.
- Works with the foreman folder removed.
- "The window lists every project": the window's project list comes from `config.toml`, not the registry. The registry only feeds prefix, document allowances and code_path for repos without a `docket.toml`. The window's notice goes to stderr, once per process, which is invisible when Hyprland launches it. That fits "Design: none".

**Risk**
- *Shared config:* until the owner copies `foreman.toml` to `~/.config/docket/projects.toml`, any command that consults the registry prints one notice line on stderr. That means `doc path` by prefix or from a code checkout, or a repo without `docket.toml`. Stdout and JSON are unchanged. Consumers that require empty stderr were not audited.
- *Persistence/concurrency:*
  - The lock is fail-fast `mkdir`, so taking two locks can't deadlock.
  - As before, a crash or panic mid-operation leaves the locks behind. Now that can be two directories.
  - If releasing the first lock fails after the second lock was refused, the release I/O error is returned instead of the contention error. That is a rare edge.
- *Wire/public API:* new public items are `docket_platform::legacy_registry_dir` and `RepositoryError::is_write_locked`. `registry_dir` keeps its signature but now points at docket's folder.
- Open items: none Critical or Important.

## Readers outside docket (for the coordinator to relay)
- **dotfiles:** no reader of `FOREMAN_CONFIG_DIR`, `FOREMAN_ACTOR`, `~/.config/foreman`, `foreman*.toml` or `.foreman-write-lock` (searched outside tickets, builds and notes).
- **skills:**
  - `skills/to-tickets/scripts/publish-demo.py:32-36` writes `foreman.toml` and sets `FOREMAN_CONFIG_DIR`, but it drives the foreman CLI (`TICKETS=foreman`), not docket. It retires with foreman (sk-k6c) and needs no docket rename.
  - `drafts/` and `docs/specs/factory-runner.md` mention `FOREMAN_ACTOR` and `~/.config/foreman` as prose or plans only.
  - `devserve` uses `FOREMAN_SESSION`, which is unrelated.
- **This machine:** the owner copies `~/.config/foreman/foreman.toml` to `~/.config/docket/projects.toml` (no `foreman.local.toml` exists here). Keep the foreman copy while foreman still serves repos that haven't cut over. If the two copies later differ, docket uses its own and prints one notice.
- **work_mac:** the owner does the same copy there, including `foreman.local.toml` to `projects.local.toml` if present. The Mac scripts (`scripts/mac/*`) don't write either registry, so nothing changes there. Any runner or shell profile that sets `FOREMAN_ACTOR` for docket notes should switch to `DOCKET_ACTOR`. The old name still works meanwhile.
- **Follow-up ticket:** docket-m5x drops `.foreman-write-lock`, the `FOREMAN_ACTOR` fallback and the foreman registry fallback. The code comments name it.

## Remaining work
None for this ticket. No test sessions or terminals were started.
