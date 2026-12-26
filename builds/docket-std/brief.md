# Brief: docket-std

## This build
- Ticket: docket-std
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-std-graphql-allowance on research/docket-std-graphql-allowance
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-std-graphql-allowance
- Base: 3d5e5f8e448db275bdadbfc3ab6ef33d63c7da5e
- Report: ~/dev/utils/docket/builds/docket-std/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
docket-std: find which program spends the second GitHub GraphQL allowance that keeps refusing docket's reads, and recommend whether to cut it or move it. This is research. The output is a note, not a code change.


## Read first
- `AGENTS.md`; `docket show docket-std` in `~/dev/utils/docket`.
- `~/.local/state/docket/events.jsonl`, entries with kind github_refused (each has the `rate_limit` reading and the refused call's own headers).
- Where docket records refusals: `crates/docket-window/src/pulls/forge.rs` and `forge::refusal`.
- GitHub's documentation on rate limits (primary source): which limits are per user, per app and per token, GraphQL vs REST, and what `x-ratelimit-resource` says.


## Tickets
docket-std

## Skills
- `research` (primary sources only), `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Reads only. No account, token or settings changes; anything like that is a recommendation for the owner.
- The note shows the two counters side by side for at least one refused hour and names the client that moves the second one, or says what evidence is still missing and how to get it.
- Candidates to check: gh's own login vs the token docket uses (`gh auth status` names the account and token type, never print a token), other apps' tokens, GitHub Actions, the foreman runner, other machines using the same account. Compare `x-ratelimit-resource` and reset times across calls.


## Scope and boundaries
- Write the note at `docs/research/github-graphql-second-allowance.md` in this worktree and commit it. Stay in this worktree and branch; never push.
- Never put a token, a secret file's path, or the owner's account names or work machine names into the note. Say "the owner's account" and describe machines generically.
- Keep extra GitHub calls few: at most one `gh api rate_limit` and one header read per probe, spaced out.
- Running siblings: docket-n0r.5 (design round), docket-ivk (publish filter), docket-n0r.4 (regating).


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The note exists and is committed, with its evidence and a recommendation.
- Gate: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, recorded with `closeout.py gate`.
- Report at the report path: findings, evidence, recommendation, commit SHA and gate output.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-std --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-std-graphql-allowance. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
