# Review: docket-n0r.3 (+ docket-tjf)

Coordinator t805, 2026-12-25. `report.md` (977d5646) and `report-r2.md` (a9bc8d45). Accepted after one fix round.

- Merge answer follows the approval setting only for projects with the `follows` marker; without it, behaviour is unchanged (receipt tests pass unchanged). `settings_allowed` is returned approved with `approved_at` null only when settings allow at the pinned head, gate and review pass, and a rule copy exists; marker without a rule copy waits.
- `pull show --json` keeps the guard's six keys; why shows only in the human text (my call, so docket merges don't depend on a guard change).
- Round 1 gaps fixed in round 2: the owner's Approve at the pinned head beats a settings wait, and an older-head Approve doesn't (tests); verify-merge now runs followed cases through the dotfiles guard, the shell wrapper and pi house-guard: 7 cases, 0 mismatches, `settings_allowed: exact`.
- Known: with the size tick on, every pull request waits on a risky project, because the size can't be read yet. Filed docket-n0r.11.
- docket-tjf: #607 broke `cargo build -p docket-cli --no-default-features` (I reproduced it at 5f087a6b; 72d3ad76 passed). Fixed by moving the journal helpers to a client-gated module; `scripts/gate.sh` gains the no-desktop build, owner-approved in docket-q-7d292952c9947a20.
- Marker path and format for docket-n0r.10: `<data>/settings/projects/<project>/follows`, containing `follows\n`.
- Gates: gate.sh, verify-merge unit tests and verify-merge.py all ok at a9bc8d45. Publish reruns them.
