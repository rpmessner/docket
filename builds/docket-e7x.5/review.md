# Review: docket-e7x.5 (unlinked project keeps design pictures local)

Coordinator t5cg, 2026-12-22. Report: `builds/docket-e7x.5/report.md`, head `f5050519ed71f06843f2fe2bb0fc5ac8f9515a19`.

Accepted. One selector (`Source::for_repo`) reads the committed `docket.toml` `local_design_pictures = true`; off by default, linked projects unchanged. The tests failed first (core, CLI and window) and pass now; verify-merge and the gate pass. No protected files and no contract row (a project TOML key, not a guard key). Stalled 16h awaiting a merge-main round (process gap routed to skills: sk-xr6.77). docket-1ph.12 consumes it. On merge: send work_mac/t28 the head and the setting name (ticket note).
