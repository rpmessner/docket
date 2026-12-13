# Brief: docket-dnc.36 — Host link on the Pull requests screen; GitHub behind a forge seam

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-forge on feat/docket-dnc.36-forge-link. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.36 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.36/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.36 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.36/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 12f0b783b264945ba72d52eb9b340b2743e3eb92 (current main plus this ticket; you are already on the branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
The Pull requests screen always carries a link to the selected repo on its host, and all host-specific code sits behind one forge interface with GitHub as the only implementation. Read `docket show docket-dnc.36`: the owner's words and the acceptance list are the contract. Product text says owner, never a person's name. A sibling build (docket-dnc.34) is adding a repo health state and failure messages on the same screens: keep edits to shared view code small and expect a merge.

## Read first
AGENTS.md; `docket show docket-dnc.36`; crates/docket-window/src/pulls/ (gh.rs and everything that names GitHub: list, state, image fetch, URL checks, the pull request card's link); the pull question code in docket-core and the CLI's `--pull` URL validation; docs/platform.md and crates/docket-platform (a seam built the same way: read how it names interfaces for what docket needs); spec decision 22c; the principles skill on seams and on not abstracting before a second case exists.

## Decisions already made
- One forge interface, named for what docket needs, not for GitHub's API: identify a checkout's host repo from its remote; web links (repo home, pull requests page, one pull request); list waiting pull requests; one pull request's outcome; fetch an image referenced by a description; recognise and canonicalise a pull request URL. GitHub is the single implementation. Keep it an enum or a small trait with one implementor, whichever the lint tables and existing style favour: say why. No plugin system, no config for hosts, no second implementation, no speculative methods.
- Where it lives: the window owns reading; docket-core and the CLI own URL validation for `--pull`. Put the URL shape knowledge in one place both can use without the core gaining a window or network dependency, and delete the duplicate.
- Remote resolution: from `git remote get-url` for the remote the current branch tracks, else `origin`, run off the UI thread at repo load and when the repo reloads; parse ssh (git@host:owner/name.git), ssh:// and https forms; no network. Unknown host or no remote is a normal state with its own copy: "No remote" / "<host> is not supported yet (GitHub only)".
- The link: in the Pull requests heading row, always present for a supported repo: "owner/name on GitHub ↗" opening the pull requests page, through the platform seam's open function. Same place in every state (loading, empty, error, list). Theme colours; reads as a link, not a primary button.
- Stored data stays as it is: pull question files keep full URLs; the merge-approval hook is not touched.
- The boundary test for OS names is pinned by checksum and is not yours to change. Add a separate workspace test that fails when GitHub URL shapes or `gh` invocations appear outside the forge module (allow-list tests and docs).
- Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs.

## Skills
codebase-design for the seam; tdd for remote parsing and the states; verify-before-claiming; code-review (Standards, Spec) against the base.

## Done when
Acceptance in the ticket except the owner's own click; tests cover each remote form, no remote, unsupported host, link present in every screen state, the forge-boundary test going red on a planted violation; `scripts/gate.sh` passes; scratch window on workspace 15 silent, closed and verified.

## Report back
The interface as built and why that shape, what moved, tests, commit SHAs, gate tail. Captures as PNG under builds/docket-dnc.36/evidence/ in the main checkout (heading before/after, empty state, unsupported host, full window), stub data only. Then send the report path.
