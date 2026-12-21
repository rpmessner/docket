---
id: docket-fk5
title: "Start coordinator fails with a bare usage line when coordinator-start predates --pair"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-9db"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-16
closed: 2026-12-17
close_reason: "Merged as pull request 295 (owner approved at f66c5361)."
---

## For you
Clicking Start coordinator with a coordinator-start that is older than the window either starts the coordinator anyway or tells you plainly to update coordinator-start. You no longer get a bare usage line in the footer.

Found 2026-12-16 on work_mac: the footer showed "usage: coordinator-start [-h] [--global] [--focus] [--expect ADDRESS]" and nothing started. Cause: since docket-tc8 (54a3dbab, "Start project pairs") the window passes `--pair` when starting a repo. The Mac's configured coordinator_start points at an older skills checkout whose argparse has no `--pair`, so it exits 2. crates/docket-window/src/connection/start.rs has exit-2 fallbacks for `--global`, `--fresh` and `--expect`, but none for `--pair`. It also reports only the first line of stderr, which for argparse is always the usage line, never the "unrecognized arguments" line that explains the failure.

## How to check
Point coordinator_start at a launcher without `--pair` (a stub that exits 2 with argparse output) and click Start coordinator on a repo with no coordinator. Expected: either a retry without `--pair` that starts a plain repo coordinator, or the footer reads "Update coordinator-start …". A failing launcher's footer error shows argparse's diagnostic line ("error: unrecognized arguments: …"), not its usage line. Add a window test next to the existing --fresh/--expect launcher tests in input_tests/wake.rs.

## Visual change
Yes
