## Summary

An audit of what docket's projects cost on GitHub, after GitHub refused every GraphQL request on 2026-12-25. The note is `notes/2026-12-25-research-github-usage.md`.

- The biggest cost is one mechanism, not one project. Each docket window lists pull requests (`gh pr list --limit 1000` with check rollups and files) for every readable repo every 60 seconds, even when the Pull requests screen is closed and for parked repos.
- Measured with one window open: about 26 GraphQL points a minute, ~1,570 an hour, about 30% of the account's 5,000.
- GitHub Actions in the last 30 days: we_go_next_dev 31 runs, ui-o-matic none; the other projects have no workflows.
- Why GraphQL refused while `rate_limit` showed points left is still unknown; the note gives the likely candidates.

Tickets: docket-zoc

## Evidence

- Measurements: `gh api rate_limit` (`.resources.graphql.used`) 2,034 at 17:57:19 UTC and 2,058 at 17:58:14 UTC, one `docket ui` process running; `actions/runs?created=>=2026-11-25` for each repo with a workflow.
- Call counts come from code: `PERIOD` in `crates/docket-window/src/pulls/refresh.rs`, `fetch_pulls` in `pulls.rs`, the fields in `forge.rs`.
- Not measured: points per repo, the coordinators' and builds' share, Actions minutes, usage at the time of the refusal.

Nothing to try: a docs note only.

## Merge Danger

**Door:** two-way

**Blast Radius:** docs

🤖 Generated with [Claude Code](https://claude.com/claude-code)
