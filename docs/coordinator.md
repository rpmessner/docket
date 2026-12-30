# Coordinating Docket

Follow the shared `dispatch` guide. Use these Docket-specific instructions for work branches,
pictures, and the owner's installation.

## Work and release branches

- Work normally lands on `main`. Read `docket branch --json` in the main checkout. If it names an
  epic work branch, use that branch instead of `main` as the build base and pull request target.
- Use a separate work branch only for an epic that must land all at once. In `docket.toml` on
  `main`, set `work_branch` to a name containing the epic ID, set `work_branch_epic` to that ID,
  and set `work_branch_until` to `epic-close` or a `YYYY-MM-DD` date in UTC.
- Keep the main checkout on `main`. While the epic work branch is active, keep a separate
  worktree beside the main checkout for integrating and installing it. A blocker counts as done
  after close-out, including any required install or release.
- Bring `main` into an epic work branch when it is three days behind. When the epic closes or
  its end date arrives, open its pull request into `main` that day. Remove the three work branch
  settings in that pull request.
- List release branches separately in `release_branches`. Agents never merge into them.

## Close-out

Run `docket pull show <url>` to record the live pull outcome for a scheduled card. It does not
replace the merge guard's exact-head check. A merged pull stays in Review. If installation or
release cannot proceed, record a regular `docket hold` with the recovery action. Once all required
work is verified, run `docket close <ticket> --reason '<what was verified>'` in the main checkout.
This moves the card to Done and clears its dependency. Foreman can still close at merge when the
project has no applicable post-merge step.

## Pictures

The `pr-assets` branch is public and has its own worktree. Use pictures of sample data only.
Never publish a capture of the owner's real window or private work on `work_mac`.

If a check needs a native Mac picture, ask the owner through a step on the Mac. Name the screen,
how to reach it, the appearance, the size, and where to save the original PNG. The owner takes the
picture by hand. See M15 in [Mac desktop and release](specs/macos.md#desktop-and-release).

## Switch a project to the board

This is a one-way switch for the project, not a window preference. Update the CLI and window first. Stop legacy launchers for this project, including old windows and any coordinator or Foreman client that starts from Go. Let pending launches settle; live runs may continue.

1. In the project's main checkout, run `docket column preview --json > /tmp/board-preview.json`. Read the proposals and the `uncertain` list. Epics and planning maps only group cards.
2. The owner records a column for each uncertain card in a JSON object, for example `{"app-2":"backlog","app-3":"review"}`. If a pull head or proposal changes, preview again before proceeding.
3. Only the owner runs `docket column switch /tmp/board-preview.json --owner --legacy-stopped --resolve /tmp/board-resolutions.json`. Omit `--resolve` if the list is empty. Commit `tickets/.board-cutover.json`; it saves the initial columns and marks the switch. Do not remove it or run an older launcher afterwards.
4. Use `docket ready` to read the saved Ready column and `docket capacity` for slot grants. `docket column wait` and `docket column clear` replace coordinator holds. The owner schedules cards in the board. Open questions, steps, merge receipts and build history are not rewritten.

## Install and relaunch the owner's Linux window

Foreman reads [`.agents/closeout.toml`](../.agents/closeout.toml) at the merge commit and runs `install`
from the fast-forwarded main checkout. For manual close-out, use the same install command from a
clean checkout at the verified tip. The [consumer contract](../README.md#consumer-contract) still
applies; stop if the install fails, `HEAD` moves or the checkout becomes dirty.

The freshly installed binary runs `docket ui relaunch <sha>`. It finds the window's Hyprland
session and opens a replacement on the same workspace without taking focus. It waits for each
registered project's `.git/.docket-write-lock` and takes the same locks before stopping the old
window, so it cannot interrupt an answer being saved. It keeps the old window if the replacement
cannot be verified. Success means `docket ui state` has confirmed a new PID at `<sha>` and Docket
has published the install receipt.

If no window is running, start the installed binary with `docket ui` on the Docket workspace.
Then retry `docket ui relaunch <sha>`. Use a separate XDG runtime, config, state and data directory
when testing. Never test on the owner's window.
