# Review

## Round 1 (2026-12-23, coordinator t5cg)
Accepted. Read the diff: a cargo that already runs under launchd PATH is kept; only a failing shim is swapped for `rustc --print sysroot`/bin/cargo, and enrollment refuses plainly when neither runs. Builds put the recorded cargo folder first on PATH. Alias check is case-insensitive in enroll and --check. Not verifiable here: real asdf on work_mac (owner re-enroll as work_mac after merge).
