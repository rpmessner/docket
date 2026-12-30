# docket-xsr merge round 4

Merged `origin/main` at `c2415b87` (#655) in `09a9e3cb`. `docket show` retains the `not_found` JSON refusal for a missing ticket and Foreman run status on successful reads.

**Contract files:** No changes relative to the merged `origin/main`. The README, `consumer_contract.json`, released snapshots, and contract code and tests are all unchanged from #655. `connect` is outside the launcher/guard inventory and has its own schema. `show` retains every listed field; its optional `foreman` field is not a launcher or guard dependency. No version bump or v3 snapshot. The separate `connect.schema.json` is byte-for-byte unchanged from before the merge and matches the CLI output.

**Verified:** Workspace Clippy with warnings denied, formatting, `docket check`, 13 connection tests, 9 CLI contract tests, 4 core contract tests, CLI and core slot suites, `verify-slots`, ticket-state and question tests. Both reported house-guard hook files are absent; I made no changes to the hook installation. Nothing was pushed.
