# docket-p9m.15 integration merge

Merged cached integration tip `dc42cf17fe42e06d889b8d1fddb80f3866857361` into `feat/docket-p9m.15-carry-github`. Merge commit: `15993833faaa7fae92afbfd2989e0337936642b2`. The worktree is clean. No rebase, fetch or push.

## Conflict resolutions

- `crates/docket-cli/src/pull.rs`: kept typed approval's live metadata and file-list checks, along with the lazy, single GitHub base-ref read for an owner carry. The store decides when linked freshness is needed; the CLI does not rerun the carry walk.
- `crates/docket-core/src/pull/receipt.rs`: exports both `PullChanges` and `PullHead`.
- `crates/docket-core/src/pull/receipt/store.rs`: preserved precedence: release preflight, exact owner approval, corroborated owner carry, typed approval, then records only. Applicable linked freshness runs once, before live carry corroboration or allowing a linked verdict. An unreadable GitHub pin cannot fall through to a typed or records approval. Typed review carry keeps integration's existing local check; it does not read the GitHub base ref.
- The auto-merged `carry_model.rs` now checks every returned second parent as well as the nearest approved head. Updated `verify-carry/SKILL.md` to describe the live check and the richer model result.

## Evidence

- `timeout 600 bash .agents/skills/verify-carry/verify-carry.sh`: 15 Git fixtures, 3 model tests, and 41 CLI receipt tests passed. This includes the system-attribute isolation check and fake `gh` cases for genuine carries, cached-only parents, a partially corroborated chain, and unreadable pins.
- `python3 -B -m unittest discover -s .agents/skills/verify-merge`: 4 passed.
- `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"`: exit 0. Zero mismatches in 79 receipt cases, 5 carry cases, 10,080 linked model states, and 9,072 records model states. Python, shell, and Pi were switched; shell and Pi carry guards were enabled.
- Main checkout `docket check`: valid, no errors; unrelated warnings remain.

## Review

- **Standards:** No open findings in the ticket diff. Reviewed against brief base `9a9b2936` and isolated the ticket changes against `dc42cf17`. `git diff --check dc42cf17...HEAD` passed. The brief-base comparison flags whitespace in four unchanged integration build documents; those were not edited. Unrelated integration changes were not re-audited.
- **Spec:** No open findings. Every second parent must be on GitHub's base first-parent line to carry an owner receipt. A readable line that omits a parent yields `stale`; missing evidence yields `unavailable`. Non-carry paths do not get the added base-ref request. Typed review and records-only trust are outside this ticket.
- **Risk:** No open findings. The real store and CLI fixtures reach the verdict boundary (proof level 4) and check refusals, call counts, typed and release precedence, and unchanged JSON contracts. An absent local GitHub tip fails closed. GitHub's base is a snapshot, not an atomic base pin at merge time. No live PR merge, browser check, or capture was needed for this round.

## Final gate

Ran both commands in order after the merge commit. The second reused the passing receipt for the same head.

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.15 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.15 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh')
```

Both exited 0 and printed:

```text
check_gate docket-p9m.15: ok
gates feat/docket-p9m.15-carry-github: ok
```

`builds/docket-p9m.15/gates.json` records exit 0 for `15993833faaa7fae92afbfd2989e0337936642b2` against `dc42cf17fe42e06d889b8d1fddb80f3866857361`.

No build work remains. Publication belongs to the coordinator. Scratch command terminals `t487`, `t489`, and `t48f` exited; no child agents or scratch windows were started.
