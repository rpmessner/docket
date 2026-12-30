Follow-up commit `1457f87c` replaces `String::from_utf8_lossy` in the receipt test with the file's existing strict UTF-8 decoding pattern. No lint allowance or production change.

Workspace Clippy with all targets and `-D warnings` passed. All 66 CLI and 11 core receipt tests passed. Formatting and `docket check` passed, with existing ticket warnings only. The full workspace gate was not rerun.
