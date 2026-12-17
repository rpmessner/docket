# docket-uh3 · Design round only

**Recommend header.** The project line names the checkout and work branch while you read tickets. If the checkout disappears, you see why code work stopped without opening Pull requests. It costs one row. The pulls option saves that row but hides problems until you open Pull requests.

Throwaway commit `e933f9e655218d6ef24e1edd5a3591e356c09c70` on `design/docket-uh3-linked-repo`. Do not merge. No product implementation, live windows or child terminals. Coordinator published `bcc6dfdae8da6cb5a1dd1233ff111f706a71c198` and filed `docket-q-3ef054976dde2a74`.

## Design pack

Data: skipped, no table or column changes. State: skipped, static render variants with no events or transitions. Flows: skipped, both data and state skipped.

UI: The existing project tabs identify the ticket folder (`view/picker/shortcuts.rs`, `project_header`); `pulls/view.rs` puts the forge link beside Pull requests. Both options retain those identities when connected. Missing and unreadable replace code controls with “Pull requests are unavailable. You can still read tickets.” The path and recovery hint appear in the chosen location. No new loading or empty state: retain the linked line while refreshing or showing “No open pull requests.” Partial availability is the two failures pictured below. Unlinked projects have no new line.

## Evidence

Folder `~/dev/utils/docket-linked/.pi/design/docket-uh3/`. Local `<option>/<change>.png` maps to published `<change>/<option>.png`. Headless whole-window `Request::Shot`, fictional alpha ticket project, ./darkroom checkout, develop work branch. Each option has the same eight changes.

### header · Below the project picker

working-dark-658 — Tickets alone with the code path and branch above the board.
Image: https://github.com/rpmessner/docket/blob/bcc6dfdae8da6cb5a1dd1233ff111f706a71c198/docket-uh3/working-dark-658/header.png?raw=true
working-light-1198 — Project-wide context above tickets and the GitHub source.
Image: https://github.com/rpmessner/docket/blob/bcc6dfdae8da6cb5a1dd1233ff111f706a71c198/docket-uh3/working-light-1198/header.png?raw=true
missing-dark-658 — Check the configured path without leaving Tickets.
Image: https://github.com/rpmessner/docket/blob/bcc6dfdae8da6cb5a1dd1233ff111f706a71c198/docket-uh3/missing-dark-658/header.png?raw=true
missing-light-1198 — Missing checkout above the board and unavailable pulls.
Image: https://github.com/rpmessner/docket/blob/bcc6dfdae8da6cb5a1dd1233ff111f706a71c198/docket-uh3/missing-light-1198/header.png?raw=true
unreadable-dark-658 — Folder permission hint above readable tickets.
Image: https://github.com/rpmessner/docket/blob/bcc6dfdae8da6cb5a1dd1233ff111f706a71c198/docket-uh3/unreadable-dark-658/header.png?raw=true
unreadable-light-1198 — Unreadable path and permission hint above both panes.
Image: https://github.com/rpmessner/docket/blob/bcc6dfdae8da6cb5a1dd1233ff111f706a71c198/docket-uh3/unreadable-light-1198/header.png?raw=true
working-light-658 — Light ticket board with linked header.
Image: https://github.com/rpmessner/docket/blob/bcc6dfdae8da6cb5a1dd1233ff111f706a71c198/docket-uh3/working-light-658/header.png?raw=true
working-dark-1198 — Dark split view with linked header.
Image: https://github.com/rpmessner/docket/blob/bcc6dfdae8da6cb5a1dd1233ff111f706a71c198/docket-uh3/working-dark-1198/header.png?raw=true

### pulls · Under the GitHub source

working-dark-658 — Local checkout and work branch beneath the GitHub link.
Image: https://github.com/rpmessner/docket/blob/bcc6dfdae8da6cb5a1dd1233ff111f706a71c198/docket-uh3/working-dark-658/pulls.png?raw=true
working-light-1198 — Code details confined to the right pane.
Image: https://github.com/rpmessner/docket/blob/bcc6dfdae8da6cb5a1dd1233ff111f706a71c198/docket-uh3/working-light-1198/pulls.png?raw=true
missing-dark-658 — Missing path and docket.toml hint with Tickets still available.
Image: https://github.com/rpmessner/docket/blob/bcc6dfdae8da6cb5a1dd1233ff111f706a71c198/docket-uh3/missing-dark-658/pulls.png?raw=true
missing-light-1198 — Missing folder message alongside the ticket board.
Image: https://github.com/rpmessner/docket/blob/bcc6dfdae8da6cb5a1dd1233ff111f706a71c198/docket-uh3/missing-light-1198/pulls.png?raw=true
unreadable-dark-658 — Permission hint in place of the pull list.
Image: https://github.com/rpmessner/docket/blob/bcc6dfdae8da6cb5a1dd1233ff111f706a71c198/docket-uh3/unreadable-dark-658/pulls.png?raw=true
unreadable-light-1198 — Unreadable path beside the unaffected board.
Image: https://github.com/rpmessner/docket/blob/bcc6dfdae8da6cb5a1dd1233ff111f706a71c198/docket-uh3/unreadable-light-1198/pulls.png?raw=true
working-light-658 — Light narrow pull list with local and remote identities.
Image: https://github.com/rpmessner/docket/blob/bcc6dfdae8da6cb5a1dd1233ff111f706a71c198/docket-uh3/working-light-658/pulls.png?raw=true
working-dark-1198 — Dark split view with source details under Pull requests.
Image: https://github.com/rpmessner/docket/blob/bcc6dfdae8da6cb5a1dd1233ff111f706a71c198/docket-uh3/working-dark-1198/pulls.png?raw=true

## Implementation plan after selection

1. In `docket-core/src/config.rs`, add one resolver per project load/refresh or CLI invocation. Read the optional link (checkout path and required work branch) from the ticket main checkout’s committed docket.toml before looking for origin. Resolve relative paths there. Keep the ticket root and a separate code result: unlinked, linked checkout, or unavailable with configured path and reason. Verify the Git top level is the target itself: an empty ignored folder must not resolve upward to the ticket repo. Never fail ticket loading or fall back to the ticket remote on a broken link.
2. Keep `Config::load`, the project key, ticket documents, questions, steps, Go and all Docket writes anchored to the ticket checkout/common dir. For unlinked projects retain `Repository::branches`’ cached origin/HEAD and origin/default:docket.toml behavior. For links use the code checkout’s cached refs for default and branch validation, with the link’s branch authoritative. No fetch or lazy object downloads.
3. Feed that same code target to worktree enumeration, branch reads, `pulls/forge.rs` remote discovery and pull reads. Key the UI by ticket root, invalidate stale responses on retarget/failure. Keep the launcher’s coordinator identity and cwd on the ticket side; pass code context separately to build tooling. Read only from the linked repo, with optional Git locks disabled. No init, config writes, worktree add, branch creation, or Docket records there. If isolated build writes are needed, use a separate disposable clone, not a Git worktree that writes the source common dir.
4. Test a remote-less ticket repo with an ignored nested checkout and different default/work branches, missing/empty and permission-denied targets, recovery, and unlinked parity. Compare code files and Git metadata before/after. Defer approval policy, publication records, local evidence and merge proofs to v2x/f92/3tw/q4v.

## Review notes

Compared `1c1937b2ec5bd116ee19a7dfde5bf93d5a3cb497...e933f9e6` in session.

- Standards: no open findings. Test-only scene data; no new lifecycle or lint exemptions. Composition and typography: fixed the 658 inline header orphaning develop by giving the line its own row. Hierarchy and density: pulls hides errors on Tickets; prefer header. Color and affordance: no visible issues in the new line; plain labels, text plus warning color, only the existing GitHub link looks clickable. Brand skipped (no brand files).
- Spec: both placements and all three states pictured within 16 captures. No open mockup gaps. Real filesystem failures, long names, permission handling and branch resolution are not implemented or verified in this round.
- Risk: no persistence, wire, shared settings or public API changes. Test scene is thread-local; existing project/combined pull ordering passed without it. No Critical or Important findings. Discard prototype after selection.

## Final checks

`LINKED_SHOTS=$PWD/.pi/design/docket-uh3 RUST_TEST_THREADS=1 nice -n 19 cargo test -j4 --locked -p docket-window --lib capture_linked`: 1 passed, 0 failed. Existing `project_and_combined_order`: 1 passed, 0 failed. Checked all 16 PNG dimensions and visual contact sheet; 16/16 byte-identical to published Git blobs. `cargo fmt -p docket-window --check` and `git diff --check` clean. Main checkout `docket check`: valid true, errors [], seven unrelated claimed/idle warnings. Clean worktree. No full product gate or Try it for this design-only round.
