# Brief: docket-std

## This build
- Ticket: docket-std
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-std-graphql-allowance on research/docket-std-graphql-allowance
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-std-graphql-allowance
- Base: 3d5e5f8e448db275bdadbfc3ab6ef33d63c7da5e
- Report: ~/dev/utils/docket/builds/docket-std/report-r2.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
docket-std: find which program spends the second GitHub GraphQL allowance that keeps refusing docket's reads, and recommend whether to cut it or move it. This is research. The output is a note, not a code change.


## This round
Review findings on the note (b7cf5c65). Fix these, recommit, rerun the gate, and send the report again.

1. A fresh reading contradicts "counter A is docket's own spend". The coordinator took one pair at 13:09:09 EST, 26 Dec, with docket's window running:
   - `gh api graphql -i -f 'query={viewer{login}}'` headers: limit 5000, used 1050, remaining 3950, reset 1798310614 (13:23:34 EST), resource graphql.
   - `gh api rate_limit` graphql: used 11, remaining 4989, reset 1798312132 (13:48:52 EST).
   The viewer call's window was about 46 minutes in with 1050 used. That's about 23 points a minute, which matches docket's own refresh. The rate_limit window was about 20 minutes in with 11 used, so it is not counting docket's calls. The resets are 1518 s apart. Rework points 1-5, the table's headings and the recommendation so they fit both the journal and this reading. Don't claim which counter is docket's beyond what the evidence shows. Say plainly whether an outside consumer is still needed to explain the refusals, and what reading would settle it. Add this pair to the note as a dated reading.
2. Remove the other machine's label. "`farview-work_mac.jsonl`" names a machine; docket is public. Write "the owner's other machine keeps its own journal (no refusals in it)".
3. Keep the `notes/` path (docket check rejects `docs/research/`).
4. One more live pair is allowed if you can run it: at most two `viewer{login}` header reads and two `rate_limit` reads, at least 10 minutes apart. If the permission check blocks it again, don't retry; say so.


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
- The note matches the evidence, including the new pair. The report says partial or complete plainly.
- Gate as before, recorded with `closeout.py gate docket-std`. Then send `[docket-std report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-std --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-std-graphql-allowance. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
