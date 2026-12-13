---
id: docket-dnc.23
title: "Core tests: kill the surviving mutants"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "merged in PR #40: 477 of 498 viable mutants caught (95.8%), survivors listed with reasons"
---

## What to build
Mutation testing on docket-core at main c0c2437+ (cargo-mutants 27.1, tests of docket-core and docket-cli): 547 mutants, 397 caught, 81 missed, 4 timeouts, 64 unviable: 82% of viable mutants caught. The missed list is in builds/docket-dnc.11/evidence/mutants-missed.txt (untracked). Most are in question/record.rs (18), graph/layout.rs (13), layout.rs, config.rs, codec.rs (8 each), repository/write.rs (6), doc.rs (5).

Add tests at public seams that fail for each surviving mutant, or state why a mutant is equivalent. No test that asserts on private structure.

## Acceptance
- [ ] A re-run reports at least 95% of viable mutants caught; each remaining one is listed with the reason it is equivalent or not worth a test
- [ ] `scripts/gate.sh` passes
