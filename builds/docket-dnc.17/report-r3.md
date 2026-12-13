# docket-dnc.17 round 3: closed stdout

Commit `e9f849b4b466a75d55be4b396a6035614b0b62bc` on `feat/docket-dnc.17-help`, ready for the coordinator to push to PR #23. Clean worktree.

All CLI output paths now distinguish stdout errors from repository and stderr failures. Only `BrokenPipe` on stdout exits quietly with status 0. Both `docket help | head -4` and `docket ui --help | head -5` reproduced exit codes `2 0` with a diagnostic before the fix and `0 0` without one afterward.

New Rust tests close the help reader after one line and also close it before spawn to force EPIPE. They cover text and JSON, verify a note was saved exactly once, and check that invalid arguments still fail. The help tests failed before the fix and passed afterward. `scripts/gate.sh`, `docket check`, `git diff --cached --check` and the commit hook passed.
