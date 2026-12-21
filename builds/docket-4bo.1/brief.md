# Brief: docket-4bo.1 — What do Herdr's machine connections give docket to build on?

## Standing rules
- You are a research session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Read-only: change no file in any repo. Your only output is the report file below. Start no child agents.
- Never push, commit, open a PR or merge.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Send only to your coordinator.
- Never run `hc machine add`, `hc machine login`, `hc machine rm`, `hc machine update` or `ssh`. No machine is added on this computer and adding one is the owner's step. Never run `hc` with XDG_RUNTIME_DIR changed.
- If a safety hook refuses a command, do not work around it: report it to the coordinator.
- A question goes to the coordinator: `hc send t1 "[docket-4bo.1 question] <question, options and recommendation>"`. Then wait; silence is not an answer.
- Write your report to ~/dev/utils/docket/builds/docket-4bo.1/report.md with your file tool. Then run `hc send t1 "[docket-4bo.1 report] ~/dev/utils/docket/builds/docket-4bo.1/report.md"`.
- The docket repo is public: no personal name, host name, address or user name in the report.

## Goal
Facts a design can stand on, for a docket window on this machine that shows another machine's repos through Herdr's machine connections only (no protocol, port or login of docket's own). The ticket is `docket show docket-4bo.1` in ~/dev/utils/docket; the plan it belongs to is `docket show docket-4bo`.

## Find out, each with the command or document that showed it
1. How a command, a file read, a file write and a long-lived stream run on another machine: `hc run`, `hc exec`, `hc file`, anything that streams or follows (`hc wait`, `hc read`, events), each with `--on` or its equivalent. Exact syntax, what comes back, exit codes.
2. Whether one connection is reused between calls or each call connects again, and what Herdr runs on the far side (its own `hc` there, a session, a daemon).
3. What a caller sees when the far machine is unreachable, when the link drops mid-command, when it needs a password or code again, and when it comes back. Which of these are distinguishable from the exit code or JSON.
4. How machines are named and listed (`hc machine ls --json` shape), whether a name is stable, and how `herdr-app` opens a space on a machine.
5. How labels, `hc ls` and `hc send` behave across machines: can this machine list and message terminals on the far one, and how are addresses written.
6. Anything about file watching or change notification on the far side.
7. Cost: with no machine added you cannot time a remote call. Time the local equivalents (`hc exec`, `hc file` reads) ten times each so there is a floor, and say plainly what remains unmeasured until a machine exists, with the exact commands to run then.

Sources in order of trust: `hc --skill`, `hc <command> --help`, `herdr-app --skill`, then Herdr's own documentation if those point to it. Probe locally where a probe is harmless. Mark anything inferred as inferred.

## Report back
At the report path: one section per numbered item, facts first, each with its source; then "What this means for docket" in at most ten lines (which transport shapes are possible, which are ruled out); then "Not known yet". Then send the path.
