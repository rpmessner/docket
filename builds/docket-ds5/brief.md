# Brief: docket-ds5 — The window always knows its coordinator, and offers to start one only when none exists

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-coordlink on feat/docket-ds5-coordinator-link. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-ds5 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-ds5/report.md, not inside this worktree. Then run `hc send t1 "[docket-ds5 report] /home/rpmessner/dev/utils/docket/builds/docket-ds5/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: ba3764c57e4db6c0acf7042846f60e53bf49db14 (the split desk branch feat/docket-dnc.37.3-split-desk, which holds everything in the owner window; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.
- One commit per shell command: a hook refuses a line holding more than one commit in this repo.

## Goal
The owner never sees docket deny a coordinator that is running, and can start one from the window only when Herdr truly has none. His words: "we should probably have a way from inside docket in those situations where it can't communicate with a coordinator to launch a coordinator; in foreman those connections were very easily broken and we'd have a coordinator running but foreman would pretend that it didn't exist, I'd prefer to avoid that here; work with Herdr as tightly as you can to ensure that either we connect the Herdr agent with docket, and only show a launch coordinator button if one really does not exist". Read `docket show docket-ds5` in full, including its note with the launcher contract (ticket file is in this worktree, uncommitted: commit it first).

## Read first
AGENTS.md; docs/specs/docket.md decisions 22b, 22c, 33, 33a; crates/docket-core/src/coordinator.rs (the resolver: label, agent, repo, global, ambiguous, unreachable) and how the window refreshes routes; wake.rs and the delivery receipt table; the pickup classification; `hc --skill`, `hc ls --help`, `hc get --help`, `hc label --help` or whatever sets a label on an existing terminal (probe on a terminal you start yourself; if hc cannot label an existing terminal, stop and tell the coordinator); the launcher: ~/dev/utils/skills/skills/dispatch/scripts/coordinator-start (read only).

## Slices, in this order (report after slice 2 if slice 3 hits a wall)
1. Connection state as one declared table per repo, derived from a live Herdr read: Connected (one coordinator found), Choose (agent sessions exist in the main checkout but none or several qualify), Trouble (a coordinator exists and a send failed or is uncertain), None (Herdr reachable and no agent session of any kind in the main checkout or its linked worktrees' parent... define precisely and state it), Offline (Herdr itself not reachable: never treated as None). The config address is only a hint: verified live, and a stale one is reported in words, never used. Re-read Herdr on a short interval, before every send, and immediately before showing Start. A session started outside docket must be picked up within one interval without a restart.
2. What the owner sees: the coordinator's terminal name on the repo (status line when selected, and hover on the repo button); in Choose, a short list of the candidate sessions (name, address, what it is running, how long) each with 'Use this one', which sets role=coordinator on that Herdr terminal through hc and removes it from any other terminal of that repo; in Trouble, the existing wording. None of these states offers Start. No floating cards: use the status line area and the Go tab's top, consistent with existing warnings.
3. Start coordinator, only in None: runs the configured command for that repo (config key, per repo and a global default; default unset means the button is replaced by one plain sentence saying no start command is configured). The contract of the skills launcher is in the ticket note: exit 0 with 'started at <addr>' or 'already running at <addr>', exit 1 with a reason. Run it without a shell, with the repo path as its argument, from the window process; show Starting, then wait for the terminal to appear in Herdr with the label (bounded), then send the one catch-up wake-up through the existing path. On failure show the reason and do not retry by itself. Never start automatically. A second click while Starting does nothing.

## Decisions already made
- docket owns no launch logic: it runs the configured command and reads its exit and output. Do not copy the script's behaviour into docket.
- State machine first: the connection table and the start flow (Idle, Starting, Appeared, Failed) are declared tables with pure steps; effects as data.
- The launcher has never been run from a non-terminal parent: prove it works from the window process against a scratch repo with a harmless stand-in program in place of a real agent (configure the command to a small script of yours that calls hc run with the label), and say whether the real script would work the same way; do NOT launch a real Claude or pi coordinator.
- Tests: recording hc stand-in as the other tests use; cover each state, stale config hint, session appearing between reads, Use this one moving the label, Start success, Start failure, Start refused while Starting, Offline never showing Start.
- Scratch windows only on workspace 15 silent with isolated XDG dirs, launched under the silent rule from the start; terminals you start are yours to kill and remove; never touch terminals you did not start, never label or unlabel a real session. For the real Herdr socket from an isolated window use the scratch-only PATH wrapper approach approved for docket-b1n (restores the real runtime directory before exec of the real hc, restricted to your own probe terminals, never committed).
- No lint or protected file changes. Ask the coordinator before any other visible change.

## Skills
principles (state-machine-skeleton); tdd; ui-patterns for the words; verify-before-claiming; code-review against the base: Standards, Spec, Risk (never deny a live coordinator; never start two).

## Done when
Ticket acceptance holds; captures cl-*.png at 658 and 1198 of Connected, Choose, None with the button, None without a configured command, and Offline; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, the tables, the precise definition of None, Try it for the owner, what was proven with the stand-in and what was not, commit SHAs, gate tail. Then send the path.
