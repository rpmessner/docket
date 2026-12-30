Committed as `4aa9aaa9` on `feat/docket-uba.11-foreman-close`; not pushed.

- `checks` records passes at the live work head and leaves the usual `gate-results.json` draft for Foreman to publish. Docket can use the pass immediately without changing how `pull show` reads Git evidence.
- `records: true` accepts only the existing `records_only` verdict in the same tracked repo. It checks the head and base across file pagination and leaves the card and existing approvals alone.
- `finish.after_merge` closes only after the approved work head has merged. No report keeps the existing manual handoff if a step is required. `finish.commit` is the approved PR head, not the integration commit. The next records round publishes the closure. The schema and conversations remain wire v2; deploy capable Docket before Foreman sends the fields.

**Verified:** the core, CLI (no window), and wire suites passed (1,411 tests). The final connect suite passed all 33 tests, including Production, missing or failed checks, protected and one-way changes, records mixed with code, an advancing base, retained work approval, and install close-out. Workspace Clippy with `-D warnings`, formatting and `docket check --all` passed. To try the cases in a scratch repo: `cargo test -p docket-cli --no-default-features --locked --test connect`.

**Separate check:** `verify-merge` passed the linked and records models, then stopped at `v2-missing-fields`. I reproduced the same refusal on both base `56536123` and this commit: Docket ignores retired v2 receipts (`missing`, still not approved), but the fixture expects `malformed`. No harness or policy change made. Live Foreman, GitHub, and install execution were not exercised.
