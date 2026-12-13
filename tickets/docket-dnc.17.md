---
id: docket-dnc.17
title: "Help a person or an agent can discover the whole command line from"
type: task
status: closed
priority: 1
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "merged in PR #23: help, per-command help, --skill and helpful errors, verified by the coordinator; Ryan's read and a fresh-agent run are follow-up checks"
---

## What to build
Ryan, 2026-12-13: "we should make sure the cli for docket has very good help, foreman didn't and it kinda killed being able to make much use of it as an actual command line tool; something that agents will be able to discover with as well as humans". Today `docket --help`, `docket help` and `docket new --help` all print an error.

- `docket`, `docket --help` and `docket help`: what docket is in one line, every command grouped by job (read, write, documents, questions, window) with a one-line purpose each, and where to go next.
- `docket help <command>` and `docket <command> --help`, including nested ones (`question answer`, `dep add`, `doc path`): usage line, every argument and option with its accepted values and default, two or three real examples, what it prints on a terminal versus piped, and exit codes.
- `docket --skill`: one page written for an agent, as `hc --skill` is: the ticket model, the usual sequences (pick work, start, note, close; raise a question and wait), output and exit-code contracts, and the rules (what only Ryan may do).
- Errors help: an unknown command names the nearest one; a missing or bad option prints that command's usage line and points at its help. No bare "unexpected argument".
- Help cannot drift: commands, options and help text come from one declaration that the parser also uses. Whether that is a hand-written table or a library within deny.toml is the builder's choice; say which and why.

## Acceptance
- [ ] A test walks every command and subcommand and fails if one lacks help, an example, or an option that the parser accepts but help does not list
- [ ] Help exits 0 and prints to stdout; usage errors exit 2 and print to stderr
- [ ] `docket help` output fits 80 columns
- [ ] An agent given only `docket --skill` and `--help` completes: find ready work, start it, add a note, close it, raise a question and wait for the answer (run as a scripted check in a fixture repo, and once by a fresh agent session reported by the coordinator)
- [ ] Ryan reads `docket help` and one command's help and says they are clear
