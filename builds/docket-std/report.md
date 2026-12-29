# docket-std report (PARTIAL: the client is not yet named)

## Findings
- Note: `notes/2026-12-26-research-github-graphql-second-allowance.md` on branch `research/docket-std-graphql-allowance`, commit b7cf5c65. The brief asked for `docs/research/...`; docket's own check (`docket doc path note research <slug>`) rejects that path, so it lives under `notes/` with the date prefix.
- Both counters are shown side by side for six refused hours (46 log entries). Counter A (`gh api rate_limit`) is docket's own spend: about 1000-1450 points an hour, `core` 2. Counter B (the refused call's own headers) is a separate 5000-point GraphQL window for the same user ID. Its resets are 3600 s apart and reopen within seconds of each other, 1345-1370 s earlier than A's. That is a steady consumer of about 90-100 points a minute.
- The same token reaches both: within one minute the same fixed `viewer{login}` call lands on B (refused) in 37 of 46 entries and on A (served) in 9.
- GitHub's docs say a user's PAT, OAuth app and GitHub App user tokens all share one 5000-point allowance. The only documented exception is a higher 10,000-point allowance for Enterprise Cloud org-approved OAuth apps, and both buckets report 5000. So B is unexplained by the docs.
- Ruled out: docket's own use, build sandboxes (empty `GH_CONFIG_DIR`, tokens unset), the foreman runner (no GitHub use in its code or environment; static evidence), local timers and `gh` processes, a second login on this machine (only one).

## Evidence still missing
- The client that moves B. Two things were not possible: other machines, other apps' tokens and workflow PATs cannot be inspected from here. The one live `viewer{login}` header probe was blocked by the session's permission check and I did not retry it, so there is no new B reading beyond the journal. One `gh api rate_limit` ran (graphql used=743 of 5000).

## Recommendation
Do not change docket. The owner reads each authorized token's "last used" date in GitHub (OAuth apps, GitHub Apps, PATs), lists pollers on other machines, and runs the slow hourly probe described in the note, stopping suspects in turn. Once named, give that client its own identity (GitHub App installation or machine account) or cut its polling. Optional follow-up for the coordinator to file: log a periodic B reading while healthy so the next note sees B rising.

## Review notes
Standards: note only, no code; no tokens, secret paths, account or machine names in it. Spec: "names the client" is NOT met; stated plainly above and in the note. Risk: none (docs only). Unverified: foreman result is static; Actions workflows not read.

## Commit and gate
- Commit: b7cf5c65 (note only).
- Gate: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` via `closeout.py gate docket-std`, terminal t87w. Result: see the line below.

Gate command: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, recorded with `closeout.py gate docket-std`. Passing HEAD b7cf5c65: `gates research/docket-std-graphql-allowance: ok` (terminal t883). The first run (t87w) hit the 1800 s timeout at load average about 39 on 16 cores, with no test failure; the change is one markdown file, and the rerun passed.
