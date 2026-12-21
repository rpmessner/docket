# docket-p9m.15 conflict round

Merged cached integration tip `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc` into the ticket branch. The merge commit is `236ff2543f0cb003c1be1248bcac27072339a9ab`. The worktree is clean; nothing was fetched, pushed or merged on GitHub.

## Conflicts resolved

- `crates/docket-core/src/pull/receipt/store.rs`: kept integration's release-target preflight ahead of receipts or records-only. Linked preflight uses the lazy Rule 5 check. Only a locally clean carry that passes Rule 5 when applicable reads the GitHub base ref. All second parents must be on both first-parent lines.
- `crates/docket-cli/src/pull.rs`: kept lazy linked freshness and the one exact GitHub ref read. The store decides when preflight or a receipt needs freshness, so the CLI does not repeat the local carry check.
- `.agents/skills/verify-merge/SKILL.md`: combined integration's release-target and default-work-branch records rules with GitHub corroboration and system-attribute isolation.

`crates/docket-core/src/pull/carry/git.rs` merged automatically. Both local and pinned history checks use the same isolated graph; Git commands retain p9m.18's `GIT_CONFIG_NOSYSTEM=1` and `GIT_ATTR_NOSYSTEM=1`. Neither side's tests were dropped.

## Evidence

- `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-core --locked --test carry`: 14 passed. Bubblewrap was installed, and the system-attributes regression passed.
- `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features --locked --test receipt`: 30 passed. Includes cached-only and incomplete-chain refusals, unreadable GitHub pins, genuine carries, exact-head call counts, and release-target refusals.
- `python3 -B -m unittest discover -s .agents/skills/verify-merge`: 4 passed. Full `verify-merge.py` with the local Claude hooks and Pi guard exited 0 within 600 seconds: 76 receipt cases, five carry cases, and both the 10,080-state linked and 9,072-state records models had zero mismatches. Python, shell and Pi were switched; shell and Pi carried approval were enabled.
- `docket check` in the main checkout: valid, no errors; unrelated warnings remain.

## Review findings

- **Standards — Ready.** Inspected the brief-base diff (`9a9b2936`) and isolated the ticket patch against `9d4c274f`. No open findings in the patch; `git diff --check 9d4c274f...HEAD` passed. Two blank-at-EOF notices against the old head came from unchanged integration briefs. Unrelated integration changes were not re-audited.
- **Spec — Ready.** Release preflight, records-only, linked freshness and blocker order are preserved. System attributes cannot make a conflict carry; a clean local carry cannot pass without all second parents on GitHub's base line. No open findings.
- **Risk — Ready.** The real verdict and CLI fixtures exercise the approval boundary (level 4): they reject cached-only parents and unreadable live evidence, and preserve the six-key exact-head and seven-key carry JSON. A GitHub tip absent locally fails closed. The check still observes a snapshot, not an atomic base-branch pin at merge time. No live PR merge or browser check was run.

## Final gate

Both commands were run after committing, from the main checkout. The second reused the recorded pass at the same head:

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.15 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.15 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh')
```

Exit 0 for both:

```text
check_gate docket-p9m.15: ok
gates feat/docket-p9m.15-carry-github: ok
```

`builds/docket-p9m.15/gates.json` records exit 0, integration base `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc`, and passing HEAD `236ff2543f0cb003c1be1248bcac27072339a9ab`.

No implementation work remains. Publication and fresh owner approval belong to the coordinator. Scratch command terminals `t3sg`, `t3sk` and `t3t5` have exited; no child agents or scratch windows were started.
