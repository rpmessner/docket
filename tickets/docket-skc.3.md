---
id: docket-skc.3
title: "Delete dead scripts/agent_user.py and one-off trial/proof scripts in scripts/"
type: chore
status: closed
priority: 2
parent: docket-skc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-31
closed: 2026-12-31
close_reason: "Retry PR #733 at unchanged head 2ab412be191923477f43bdcd149c93d859a275b2 after the first runner timed out. The complete gate passed locally at this commit; the shared gate queue has cleared."
---

## For you
Removes ~2,000+ lines of unused Python and shell scripts from `scripts/` and stops `scripts/gate.sh` from running unit tests for abandoned scripts on every build.

## Why now
`scripts/agent_user.py` (1,619 lines) and `scripts/test_agent_user.py` are referenced by nothing outside the test itself. `scripts/tickets-branch-trial.sh` (104L, one-off `docket-5qz` trial), `scripts/prove-phone-owner.sh` + `scripts/prove_phone_owner.py` (182L), and `scripts/check-herdr-no-autostart.py` (100L) are also unreferenced one-off scripts left behind in `scripts/`.

## Touches
- Delete `scripts/agent_user.py`, `scripts/test_agent_user.py`, `scripts/tickets-branch-trial.sh`, `scripts/prove-phone-owner.sh`, `scripts/prove_phone_owner.py`, and `scripts/check-herdr-no-autostart.py`.
- Remove any stale doc or test references to those deleted files.

## Leaves alone
- Active gate scripts (`scripts/gate.sh`, `scripts/lint_floor.py`, `scripts/guard-text.sh`, `scripts/guard_text.py`, `scripts/gate_slot.py`).
- Updater and collision scripts tracked separately in `docket-uba.17.7` and `docket-uba.17.9`.

## How to check
- `scripts/gate.sh` passes (including `python3 -m unittest discover -s scripts -p 'test_*.py'`).
- `rg "agent_user|prove_phone|tickets-branch-trial|check-herdr-no-autostart"` returns no code or active-script hits.

## Risk or cost
Low; none of these scripts are called by `docket`, `foreman`, `skills`, or `dotfiles`.

## Visual change
No
