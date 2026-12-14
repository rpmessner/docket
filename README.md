# docket

A fast local ticket tracker over plain Markdown ticket files, with a dependency graph, a
dashboard of what is building, and first-class questions for the person making decisions.

Run `docket help` for the command list, `docket ready --help` for examples,
or `docket --skill` for the agent workflow.

## Set up this checkout

With Rust stable and Cargo's bin directory (normally `~/.cargo/bin`) on `PATH`, run from the repo root:

```sh
cargo install --path crates/docket-cli --locked
docket --version
git config --local core.hooksPath .foreman/hooks
docket check
```

The hook setting applies to all worktrees of this clone.
The existing hook directory keeps its name; its pre-commit hook runs `docket check`.

## What the window shows

`docket ui` opens one window over every repo in its config. Screens, from the bottom bar:

- **Board** and **Graph**: tickets by status and by dependency. On the Graph a ticket being worked
  has a slow ring, with a dot travelling along each edge to what it unblocks. Nothing moves when
  nothing is in progress.
- **Questions**: decisions waiting on the owner, answered in place. The asking terminal is told.
- **Timeline**: tickets by age and idleness.
- **Pull requests**: open pull requests read from GitHub with `gh`. Click a row for its description
  and screenshots; **Approve** records the owner's assent in docket. It does not merge or submit
  a GitHub review. GitHub stays the source of truth.

Badges on the repo buttons count open questions and waiting pull requests. While the window is
open, each new one also raises a desktop notification.

## Merge approval on the Pull requests screen

Open the pull request with “What to try” steps in the body, then stop. The owner
clicks **Approve** on the **Pull requests** tab. If the repo isn't listed, name the
pull request to the owner in chat or ask for the repo to be added. Do not file a
question for a merge.

`docket question new` requires `--ticket` and refuses `--pull`. You can cite a
GitHub pull request as evidence for another decision. If its URL appears in the
title, ask or evidence, the command refuses questions with the whole word
`merge`, `approve`, `land` or `ship` in the title or ask, regardless of case.

The window records a `confirm` question with the
pull request URL in `pull` and `evidence`. The owner's `accept` answer satisfies
the merge-approval hook.

The repo's coordinator receives `[docket question <id>] answered accept. Run: docket question show <id>`.
For terminals in `done` or `error`, the notice says `answered.` without the answer.
Run `docket question show <id> --json` before merging. Merge only if `kind` is
`confirm`, `status` is `answered`, `answer` is `accept` and `pull` exactly matches
the pull request URL.

## Keeping work moving

The owner approves work ahead of time; a coordinating agent picks it up.

```sh
docket go app-1 --owner          # approve a ticket, or an epic and everything under it
docket ready --go                # approved, unblocked, not yet started
docket build-limit 3 --owner     # how many builds may run at once (--repo for one repo)
docket capacity --json           # limit, running builds, and the approved tickets that fit
```

The window sends the coordinator a one-line notice when a ticket enters the approved queue and
when a listed pull request merges or closes. docket launches nothing itself, and `--owner` is an
assertion, not authentication: agents are told never to pass it.

### Start a coordinator

List the repo in [`repos`](#configure) first. That entry covers its linked worktrees,
including paths written with `~` or a symlink. Without a matching entry, Docket sends
no Herdr notices, even to the original asker or a labeled coordinator. The CLI still
saves answers and prints `not a configured repo: no notice sent`.

Open one top-level Herdr agent session in the repo’s **main checkout**, not a linked
worktree. Start with `docket capacity --json` to see which approved tickets fit.
No terminal address or label is needed. Run `docket coordinator --json` to see which
terminal the window will notify and why.

The window looks first for `role=coordinator` in that folder, then for a single
foreground agent with no parent terminal or `ticket` label. If two agents qualify,
it sends nothing. Pick one with `hc label t7 role=coordinator` (replace `t7` with
its address). If neither rule finds a session, the window tries the optional
per-repo address, then the global one. It never saves a discovered address.

Keep the window open. When a new coordinator appears, it gets one line listing
ready Go marks. If notices are waiting, look for `!` on the repo button and the
reason under Builds. `docket check` and `docket ui state` also report delivery warnings.

The CLI and window send answers to the original asking agent first. If that
terminal is gone or renamed, the coordinator gets a pointer, not the answer text.
If delivery fails, the answer stays saved. Choose **Resend** in Questions for a
window answer. The CLI warns on stderr and reports `"delivered": false` in JSON.

### Troubleshooting a missing Go notice

Check the coordinator terminal for an unsent draft. Herdr can hold a notice for
up to 60 seconds by default while you type. Submit or clear the draft. A busy
agent alone doesn’t prevent delivery.

Docket waits up to 75 seconds for Herdr to acknowledge a send. If a check fails
before the paste or Herdr explicitly refuses it, the window retries a ready Go
notice after 1, 2 and 4 seconds. If the paste might have happened, Docket won’t
repeat it. Ask the coordinator to run `docket capacity --json` to see the queue.

### Where approvals live

All worktrees of one clone share Go marks and the repo build limit. Git does not track them.
A fresh clone or a second machine gets **no marks and no repo limit**. The global limit stays
in your user config. To inspect the live files, run `git rev-parse --git-common-dir` and look
under `docket/go/<ticket-id>` (owner and UTC timestamp) and `docket/build-limit` (a number).
Closing a ticket clears its mark. `docket check` warns about leftover marks on closed tickets.
Only the main checkout warns about marks for missing tickets: a linked worktree may predate
them. Run `docket check --clean-go --owner` in the main checkout to remove both kinds.

**Upgrading:** Before removing any `go:` lines, have the owner run `docket go --migrate --owner`
in each main checkout with the new binary. It copies the marks and lists files to clean in a PR,
without editing them. Older branches still read legacy fields, but a cleared migrated mark stays
cleared. If you used `[builds.repos]`, have the owner reapply each cap with
`docket build-limit N --repo --owner` before resuming dispatch. Remove the old table; it no
longer controls capacity. Verify with `docket ready --go` and `docket capacity --json`.

## Configure

`~/.config/docket/config.toml`:

```toml
repos = ["~/code/app", "~/code/site"]
coordinator = "t1"                 # optional fallback for listed repos
notifications = true               # desktop notifications; false turns them off
owner_name = "Alex"                # optional; used in window copy only

[coordinators]                     # optional per-repo fallbacks
"~/code/site" = "t7"

[builds]
global = 3
```

Notices go through Herdr's `hc`; without it docket still records everything
and sends nothing. Host integrations sit behind one crate: `docs/platform.md` lists them and what
a macOS port needs.

## Watch a window

Run `docket ui`, then in another shell:

```sh
docket ui state
docket ui send graph
docket ui shot graph.png
docket ui events --summary --follow
```

`docket help ui send` lists the read-only actions. Each process listens on
`$XDG_RUNTIME_DIR/docket/<pid>.sock` (0600). With multiple windows, set
`DOCKET_WINDOW_PID` to choose one. No command starts a missing window.
`shot` uses GPUI's headless renderer with the live view, not a desktop capture.
The caller creates a new file. Pan is in hundredths of a logical pixel.

Window activity stays in `$XDG_STATE_HOME/docket/events.jsonl` (default
`~/.local/state/docket/`). At 4 MiB the window keeps one previous file as
`events.jsonl.1`. Both are shared by all windows. Filter by `pid` and `time`
(Unix milliseconds). Records include repo names, ticket and epic IDs, pointer
actions, navigation, sizes, and reloads or view builds through paint over 50 ms.
A wheel burst ends after 150 ms of quiet or a new action. Scroll records give
net delta and final pointer position; graph wheel bursts give the final zoom
and pan instead of per-tick events. Drag ends include movement in logical
pixels and resulting pan. `--summary` prints one line per action, skipping
resize noise and duplicate hits. Omit it for raw JSON lines.
No typed text or ticket contents are logged. Delete both files to clear history.

## Build options

Cargo installs a release build with `docket ui`. Add `--no-default-features` to the
install command for a CLI-only binary.

For CLI development, skip GPUI without replacing the installed binary:

```sh
cargo build --locked -p docket-cli --no-default-features
cargo test --locked -p docket-cli --no-default-features
```

Keep `-p docket-cli`: a workspace build also selects `docket-window` directly.
The project builds with or without sccache. Configure it per machine to reuse
compiled dependencies across worktrees. Keep each worktree's `target` directory
separate so parallel builds don't wait on the same lock.
