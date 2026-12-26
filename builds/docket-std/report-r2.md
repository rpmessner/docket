# docket-std report, round 2 (PARTIAL: no outside client named, and none proven necessary)

## Changes (commit 95b0b9ed on research/docket-std-graphql-allowance)
Note: `notes/2026-12-26-research-github-graphql-second-allowance.md`, path kept (`docs/research/` is rejected by docket check).
1. Counters renamed by call, not by owner: reading R (`gh api rate_limit`) and reading V (the `viewer{login}` call's headers). The claim "counter A is docket's own spend" is withdrawn. Points 1-5 and the recommendation were rewritten.
2. Dated live readings added (26 Dec EST), R / V:
   - 13:09:09 (coordinator): R used 11, reset 1798312132; V used 1050, reset 1798310614.
   - 13:10:09 (this build): R used 58; V used 1194, same resets.
   - 13:20:30 (this build, 10 min later): R used 163; V used 1521, same resets.
   - The permission check did not block either pair this time. Growth over 681 s: V +471 (about 41 points a minute, docket-sized); R +152 (about 13 a minute).
3. The other machine's label is removed ("the owner's other machine keeps its own journal (no refusals in it)").

## Findings
- Two live 5000-point GraphQL windows exist for one user ID, today (resets 1518 s apart) and in the journal (1345-1370 s apart).
- Which window each call reports is not fixed: in the journal R climbed about 30-40 a minute and V was exhausted (V landed on R's window on 9 of 46); today V climbs at docket's rate and R is slow. So neither window can be labelled docket's.
- Docket's steady rate (30-40 a minute) reaches about 2000-2400 an hour, not 5000. The journal's exhausted window needed about 106 a minute on average (opened 23:42:47, refused 00:29), about 65 more than docket's rate. Today's V window is lower than that (1521 at 57 minutes in) and no refusal happened.
- So an outside consumer is NOT proven necessary: docket's own bursts (for example a manual refresh of many repos) are not ruled out. Evidence still missing: slope of both windows through :20-:45 past an hour, with and without docket running.

## Recommendation
Cut or move nothing yet. The owner (or a later build with Go) logs R and V every minute for two hours including a refused stretch, with docket closed for one hour. If the filling window still climbs at about 100 a minute with docket closed, an outside client is confirmed (then check token "last used" dates, other machines, workflow PATs, and move it to its own identity); if flat, the spend is docket's burst and the fix is in docket. Follow-up ticket idea: log R and V together while healthy.

## Review notes
Standards: note only; no tokens, secret paths, account or machine names. Spec: "names the client" is NOT met; the note says so and what would settle it. Risk: none. Unverified: foreman result is static; other agent sessions' `gh` use unmeasured; Actions not read.

## Gate
Command (recorded with `closeout.py gate docket-std`): `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. HEAD 95b0b9ed.

Gate: `python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-std --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` passed at HEAD 95b0b9ed (`gates research/docket-std-graphql-allowance: ok`). A first run failed on one UI test, `input_tests::mermaid::the_design_pack_draws_its_state_charts_and_actor_sequence`, under machine load average about 45 (log `builds/docket-std/gate-fail-2.log`). This branch changes only a note, so I reran it unchanged and it passed.
