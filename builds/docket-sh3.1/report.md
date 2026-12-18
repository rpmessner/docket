# Report: docket-sh3.1

## Summary

Implemented desktop Linux agent-user preparation tooling for Rule 1 (`docket-sh3.1`) without touching the live host or running `sudo`:

- [`scripts/agent_user.py`](~/dev/utils/docket-agentuser/scripts/agent_user.py): core state-check engine, idempotent setup planner/executor, and manifest-driven undo planner/executor. Zero personal names, home paths, or hostnames; derives owner/paths at runtime from CLI flags, `SUDO_USER`/`getent`, and `docket guard paths --json` (with XDG defaults).
- [`scripts/agent-user-check`](~/dev/utils/docket-agentuser/scripts/agent-user-check): read-only state check (runs without `sudo`, `--json` and human output) reporting `Today`, `Dual`, or `Separated` from `getent`, `lstat`, recursive `getfacl` (extended/default ACLs), and `/proc` agent/Herdr processes. Refuses macOS.
- [`scripts/agent-user-setup`](~/dev/utils/docket-agentuser/scripts/agent-user-setup): idempotent setup script, dry-run by default (`--apply` to execute), prints every command and file write it would perform, refuses macOS and refuses `--apply` without root. Records a manifest (`/var/lib/docket-agent-user/manifest.json` by default) tracking only resources created by setup.
- [`scripts/agent-user-undo`](~/dev/utils/docket-agentuser/scripts/agent-user-undo): matching manifest-driven undo script, dry-run by default (`--apply` with root), refuses macOS, refuses without a valid manifest, refuses while `agent` has live running processes, removes only what setup created (never deletes pre-existing users/groups or non-empty shared directories), resets repo group ownership before `groupdel` to avoid orphaned GIDs, and preserves stricter owner-only permissions on owner records per spec.
- [`scripts/test_agent_user.py`](~/dev/utils/docket-agentuser/scripts/test_agent_user.py): 32 unit and CLI tests (automatically discovered by `scripts/gate.sh`) driven against temporary directories, fake `getent`/process seams, real `os.lstat`/`os.chmod`, and real `setfacl`/`getfacl`.

## Design choices (group name and shared-directory layout)

- **Shared group (`docket-agent`, overridable via `--group`)**: dedicated system group containing only `<owner>` and `<agent>`. Keeps `agent` completely out of the owner's primary group and all privileged/boundary-crossing groups (`wheel`, `sudo`, `root`, `adm`, `input`, `uinput`, `tss`, `video`, `render`, `docker`); both setup and check explicitly refuse if `agent` belongs to any forbidden group.
- **Shared checkout root (`/srv/docket-work`, overridable via `--shared-dir`)**: placed outside `/home/<owner>` and `/home/<agent>` (setup and check explicitly refuse paths inside either home or critical system roots). On Omarchy/Arch, `/home/<owner>` is `0700`, which is currently the outer boundary protecting `~/.config/*`, `~/.local/share/*`, `~/.bash_history`, and other `0644`/`0755` dotfiles. Keeping `/home/<owner>` strictly `0700` avoids exposing private owner files, while `/srv/docket-work` gets `2770` (`<owner>:docket-agent`) plus access and default POSIX ACLs (`u:<owner>:rwX,g:docket-agent:rwX,m::rwx,o::---`) so both `<owner>` and `agent` retain group write across new files, branches, and sibling worktrees (`core.sharedRepository = group`).
- **Agent user & toolchains (`agent`, `/home/agent`)**: created via `useradd --system --create-home --home-dir /home/agent --user-group --groups docket-agent --shell /bin/bash` with `0700` home (excluded from GUI greeters, password locked, private primary group). Toolchains install under `/home/agent` via system `mise` (`/home/agent/.local/bin/mise` symlink, `.config/mise/config.toml` trusting `<shared-dir>` with `rust = "stable"` and `node = "lts"`, `rustup component add rustfmt clippy`, `cargo install cargo-deny --version 0.22.3 --locked`, `.profile` + `.bashrc`, and `safe.directory` via `git config --fixed-value --replace-all`). Every `runuser` step uses `env -C / runuser -u agent -- env -C /home/agent ...` so running `sudo scripts/agent-user-setup --apply` from inside a `0700` owner home never fails `getcwd()`.
- **Owner records**:
  - `data_root` (`~/.local/share/docket`: approvals, pulls, remote, `requests.json`, `sent-back`, `signed-approval`, `install-receipt.json`, `updater`) and `config_dir` (`~/.config/docket`: `config.toml`): hardened to `0700` (`go-rwx`, `<owner>:<owner_primary>`, ACLs stripped).
  - Shared repo `<git_common>/docket` (covering all `git_common` guard paths: `approvals`, `build-limit`, `go`, `hold`, `kept`, `migrated`, `questions`, `steps`) and legacy checkout `questions`/`steps`: created if absent and hardened to `0750` / `u+rwX,g-w,g-s,o-rwx` owned by `<owner>:<group>` with ACLs stripped, so `agent` can read tickets/status (`docket ls`, `docket show`, `docket check`, `docket pull show`) while writes (`docket go --owner`, forging receipts) fail with `EACCES`.
- **State classification (`Today` / `Dual` / `Separated`)**:
  - `Today`: `agent` user, group, or `shared_dir` missing/misconfigured, `agent` in a forbidden group, or any checked owner record / ancestor fails owner-only checks (fail-closed on any regression).
  - `Dual`: user/group/shared_dir ready AND all owner records owner-only, while owner still runs `herdr-core`/agent processes (`pi`, `claude`, `agy`, `codex`, `opencode`), both users run them, or no `agent`-owned processes are observed yet (fail-closed).
  - `Separated`: user/group/shared_dir ready AND all owner records owner-only AND at least one `agent`-owned agent/Herdr process is running with zero owner-owned agent/Herdr processes (`herdr-app` GUI excluded).

## Evidence

- **TDD red-green trail** (`python3 -m unittest discover -s scripts -p 'test_agent_user.py' -v`):
  - Slice 1 RED (`'' != 'Today'`) -> GREEN (missing agent user reports `Today`).
  - Slice 2 RED (`'Today' != 'Dual'`) -> GREEN (ready layout + owner `herdr-core` reports `Dual`).
  - Slice 3 RED (`'Dual' != 'Separated'`) -> GREEN (ready layout + agent-only `herdr-core`/`pi` reports `Separated`).
  - Slice 4 RED (`'Separated' != 'Today'` on group-writable `owner_home`) -> GREEN (non-writable ancestor checks added).
  - Slice 5 (`LiveSystem`, `getent` parsers, real `setfacl`/`getfacl` detection in `/tmp`, `agent-user-check` CLI), `SetupTests` (8 tests), and `UndoTests` (8 tests): all 32 tests passing in `0.298s`.
- **Real read-only desktop verification** (no sudo, zero host changes):
  - `scripts/agent-user-check`: exited `0`, reported `State: Today`, `User ready: no`, `Owner records owner-only: no`, listed active owner `herdr-core`/`claude`/`agy`/`pi` processes and exact `0755`/`0644` findings under `~/.local/share/docket` and `~/.config/docket`.
  - `scripts/agent-user-setup` (default dry-run): exited `0`, printed every planned command and file write, made zero filesystem changes.
  - `scripts/agent-user-setup --apply` (non-root): refused with non-zero exit and `root` error message.
  - Real tool semantics verified in `/tmp`: `setfacl -x` on absent entry exits `0`; `env -C` changes working directory; `git config --fixed-value --replace-all` is idempotent.
  - Privacy grep (`rpmessner|ryanpc|/home/rpmessner|my_mac|work_mac`) across all 5 new files: `CLEAN` (zero matches).

## Review findings

### Standards
- **Fixed during review**:
  1. `runuser` invoked from inside a `0700` owner checkout would fail `getcwd()` inside `mise`/`git`/`cargo`. Fixed by wrapping all agent commands with `env -C / runuser -u <agent> -- env -C <agent_home> ...` (and similarly in `query_guard_paths` under root).
  2. `re.escape` in Python 3.14 escapes `-`, producing `docket\-work` in `git config --replace-all`. Fixed by switching to `git config --fixed-value --replace-all`.
  3. Non-login interactive bash shells (future Herdr terminals) source `~/.bashrc`, not `~/.profile`. Fixed by writing `/home/agent/.bashrc` sourcing `~/.profile` and tracking it in `manifest.created_files`.
  4. `getfacl` was spawned per file and duplicated base `group::`/`other::` mode bits alongside `st_mode` findings. Fixed by running `getfacl -R -p -P` once per directory tree and filtering `_acl_grants_access` to extended user/group and `default:` ACL entries.
- **Open**: None.

### Spec
- **Open**: None. All `docket-sh3.1` requirements satisfied; Herdr, GitHub tokens, window, and `my_mac` left untouched.

### Risk
- **Open / Known POSIX boundary note (for `docket-sh3.6`)**: Inside a shared repo checkout, `<repo>/.git` must remain group-writable for `agent` to commit, fetch, and manage worktrees. Without the sticky bit on `.git`, POSIX permits a member of `docket-agent` to rename `<repo>/.git/docket` inside `.git`; adding `+t` to `.git` is not viable because `rename(new, old)` over owner-owned `.git/index`, `.git/HEAD`, or `.git/packed-refs` fails with `EPERM` for `agent`. By contrast, `~/.local/share/docket` (signed-approval trust store, pairing file, action journal, watched approvals, install receipts) and `~/.config/docket` sit outside Git under owner-only parents and are fully protected against parent replacement. Flagging this for `docket-sh3.6` (Rule 1 probe) and any future move of tracked-repo v1 approval receipts outside `.git`.
- **Not verified**: Live `sudo scripts/agent-user-setup --apply` and `sudo scripts/agent-user-undo --apply` on the real desktop (explicitly prohibited during build; left for owner review and execution).

## Remaining work

1. Owner reviews `scripts/agent-user-setup`, `scripts/agent-user-undo`, and `scripts/agent-user-check` (can run `scripts/agent-user-setup` without sudo first to inspect exact commands).
2. Coordinator files the owner step to run `sudo scripts/agent-user-setup --apply` (and after placing/cloning shared checkouts under `/srv/docket-work`, re-run `sudo scripts/agent-user-setup --apply` to configure `core.sharedRepository`, ACLs, and owner-only `.git/docket`, then verify `scripts/agent-user-check` transitions from `Today` to `Dual` and that `scripts/gate.sh` passes as `agent` while writes to `~/.local/share/docket` and `.git/docket/go` fail).
3. Follow-on tickets `docket-sh3.2` (Herdr/sessions as `agent`) and `docket-sh3.3` (push-only agent GitHub token).

## Commits and gate

- **Branch**: `feat/docket-sh3.1-agent-user`
- **Commit SHA**: `af4aba0c6d96a64bab6b8e8c56ab0a0b062ea81c` (`feat(rule-1): add desktop agent-user setup, undo, and state check (docket-sh3.1)`)
- **Clean merge check against `783567ea`**: `git merge-tree --write-tree 783567ea HEAD` exited `0` (zero conflicts; 5 new files in `scripts/`).
- **Child terminals started**: none.
- **Final gate command** (run from `~/dev/utils/docket` under shared lock):
  ```sh
  flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-sh3.1 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 600 scripts/gate.sh'
  ```
- **Passing HEAD**: `af4aba0c6d96a64bab6b8e8c56ab0a0b062ea81c`
- **Final gate output**:
  ```
  check_gate docket-sh3.1: ok
  gates feat/docket-sh3.1-agent-user: ok
  ```
