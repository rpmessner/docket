# Mac checks and ports to work_mac

**Draft for docket-9db. Wait for the owner to approve this text before using it, including the dry run.** The owner accepted the five recommendations in docket-q-ddb5dd960b58ed10. That answer sets the scope, not permission to start.

## Goal

Check Mac changes on work_mac and carry selected skills and dotfiles fixes into the matching forks without losing work-specific behavior.

## Why

Hosted CI can't tell us how a change behaves on work_mac. The owner shouldn't have to relay test results or repeat setup. A coordinator on this PC should be able to tell which revision passed and where each proposed port stopped.

## Non-goals

No tracker migration, changes to foreman repos, bulk sync, live setup, new service or shared approval store. A demo project doesn't prove that any real project uses Docket. Never assume an app, agent, checkout or return route is ready because it worked last time.

## Decisions

### 1. Give each repo one home (user)

| Repo | This PC | work_mac |
| --- | --- | --- |
| docket | Owns upstream tickets, builds and merges | The local Docket coordinator runs requested checks only. It doesn't pick up upstream work. |
| skills | Owns upstream work and proposes skills ports | One local skills agent checks upstream revisions and prepares selected PRs on the skills fork. |
| dotfiles | Owns upstream work and proposes dotfiles ports | One local dotfiles agent does the same for the dotfiles fork. |

On this PC the live initiative coordinator handles its tickets, otherwise the repo coordinator does. An existing build stays with its launcher. The repo coordinator owns the merge queue under the [initiative rules](epic-coordinators.md). The owner alone reviews and merges fork PRs on work_mac.

Git carries tickets and notes. Go marks, questions, steps, holds and approvals belong to the clone ([decision 42](docket.md)). Never replay them on another machine. A request delegates one task, not a second claim. If two sessions claim the same scope, stop until the owner identifies one. On handoff, reconcile outstanding requests before taking new work.

### 2. Check the exact change before merge (user)

For a Mac-specific change in any upstream repo, require both normal CI and a passing work_mac result for the proposed head. A changed head needs a new check. The work_mac result is the Mac check: its docket session runs the `macos.yml` steps, including the full suites, on the exact head and reports pass or fail per step under a request ID. Coordinators don't dispatch the hosted macOS workflow (owner, 2026-12-17: "we shouldn't be using that, we have a mac right here"). Changing or removing that workflow file, including its automatic run on pull requests, goes to the owner as a normal pull request. The repo coordinator verifies both before merge, separately from owner approval. If only a live install can answer a check, ask the owner before deferring it. Record the exception, keep the ticket open and check the installed revision after merge. Deferral doesn't authorize installation.

- In Docket, the local coordinator may run only Docket's own Mac scripts and tests in its checkout. Use made-up data, isolated config, state and runtime, and a disposable install if needed. Drive only Docket windows and the terminal for focus. Confirm any required focus permission first. The bounded exception on docket-lqi.5 doesn't change the [Mac rules for builds](macos.md).
- In skills and dotfiles, the matching local agent runs only reviewed Mac checks from that repo. Use a disposable checkout at the requested upstream revision, fake inputs and isolated settings. Don't apply the configuration, control the desktop or touch another repo. Testing upstream doesn't authorize a port.

For Docket, the former workflow steps now live in [`scripts/mac/check.sh`](../../scripts/mac/check.sh). Run `scripts/mac/check.sh --full` on work_mac for the proposed head and report each step under the request ID. See [M16](macos.md) for toolchain setup and failure handling.

Review what the command actually writes before running it. If isolation isn't possible, stop. Never run `hc` with a changed runtime directory. Clean up only the test's own windows and disposable files.

### 3. Send one request and record the reply (agent call)

The PC coordinator appends dated notes to the source ticket. Give each attempt a unique ID made from the upstream ticket, check name and attempt number. Record the full upstream SHA, reviewed command, expected observations, exclusions and next review time. Use the same ID in every message and in the local agent's private record.

Confirm the intended session and return address with a round trip over `hc send` before asking for work. Use current addresses, never a terminal number copied from a past run. If either direction fails, record the unmet prerequisite and don't start. Otherwise send the recorded request to the matching agent on work_mac. The agent replies directly to the requesting coordinator on this PC by `hc send`. The owner never carries messages. Don't fetch a remote screen or transcript to recover a lost reply.

| From | Event | To | Who acts |
| --- | --- | --- | --- |
| New | PC records the attempt | requested | PC checks the route and sends the request. |
| requested | Agent verifies the revision, scope and isolation and acknowledges the ID | running | Agent runs once. PC records the acknowledgement. |
| requested or running | Agent needs a decision or hand action | unchanged | Agent pauses. PC records the ask and relays the answer before work resumes. |
| running | PC verifies a complete passing reply for that ID and revision | reported | PC records the evidence and acknowledges receipt. |
| requested or running | Refusal, unmet prerequisite, failed check or confirmed loss of the run | failed | Agent reports the stopping point if reachable. PC records what failed and what didn't run. |
| requested or running | Owner cancels | abandoned | PC tells the agent to stop and records remaining work and cleanup confirmation. |

Only `reported` satisfies the check. A partial pass isn't a pass. The agent keeps the result until acknowledged. On duplicate requests, return the existing status, don't run again. On silence, recheck the route at the recorded review time and ask for status by ID. Silence proves neither success nor termination. Keep the merge blocked. Reconcile lost acknowledgements and late replies with the agent before retrying. Never reopen a terminal state or let a stale reply satisfy another request. Start a new attempt only after confirming the previous run stopped.

For an otherwise unclaimed Go ticket waiting on a fact, use a reasoned hold, recheck each wake and release when resolved. For an owner decision use one question. For a hand-only action use one step with what to open, do, expect and what resumes afterward. Before any Mac ask, the PC Docket coordinator updates docket-lqi with confirmed setup and gaps in plain terms. Distinguish the demo from real use. Ask only about what the owner can see. Never assume a particular session is open. An existing question, step or PR is already the ask. Don't add a duplicate or an owner hold.

### 4. Keep private evidence local (user)

Return only the request ID, upstream SHA and sanitized status. For a check, status includes pass, fail or not run for each requested observation and a short description of any mismatch. For a port, report milestones. PC records each update and the next action. Keep captures, raw output, machine details, accounts, paths, work repo names, ticket contents, fork revisions and PR links on work_mac. If useful detail would identify work, report only the blocked stage.

### 5. Port one selected fix (user)

1. At each upstream skills or dotfiles merge, the PC coordinator checks the diff for Mac or shared behavior. Note the merged SHA and why to propose or skip it. Check previous notes to avoid proposing a port twice.
2. For each candidate, ask the owner once whether to port that fix. Explain the behavior and risk. Record a decline as skipped. On acceptance, use decision 3's round trip, ID and receipt rules for the port. Send the ID, upstream SHA, intended behavior and reviewed checks to the matching local agent. A changed scope needs a fresh choice.
3. The agent checks privately for an equivalent fix or existing PR. Report `already present` or resume the existing PR instead of duplicating it. Otherwise start a clean branch from the fork's current default tip in a disposable checkout. Leave local edits, including untracked files, untouched. Don't stash, reset, force-push or merge upstream wholesale.
4. Apply only the selected change. Compare the branch with its fork base. Stop on conflicts, missing dependencies, unclear intent or any risk to work-specific behavior. Report `blocked` and seek a local decision without exporting the diff.
5. Run the reviewed checks against the base and port with isolated fixtures. Verify the intended improvement and unchanged work-specific behavior. Record the base, tested head, comparison and request ID privately. Report `tested` only on success. Push only the new branch to the fork and open a PR against the fork's default branch. Record its link privately and send `PR open`.
6. The owner reviews and merges there. If the head or base changes, repeat the comparison and checks before review. The agent verifies the PR outcome and reports `merged` or `closed without merge`. PC records the outcome against the upstream SHA. An open PR isn't a completed port. Don't install or relink anything.

## Acceptance checks

- From PC notes alone, another coordinator can reconstruct both attempts, distinguish CI from the real Mac result and match the port to one upstream fix.
- A failed, missing or wrong-head result blocks merge. A duplicate request doesn't launch a second check.
- On work_mac the owner can match the same ID to the fork PR, inspect the limited diff and confirm existing edits and work-specific behavior survived. No private artifact appears on this PC.

## Verification plan: one dry run after approval

1. In docket-9db note the approved draft revision. For the [M6 file watcher](macos.md) record the current published docket integration SHA and ID `docket-9db-watch-1`. Confirm the return route and send that ID, SHA and the following command to the local Docket coordinator.

   ```sh
   cargo test --locked -p docket-platform --features window --lib mac_watch::tests::edits_during_read_rename_removal_and_recreation_rearm_each_source -- --exact
   ```

2. On work_mac verify the checkout matches the SHA, acknowledge and run from its root. The test uses temporary files. Require exit zero and exactly one passing test, including edit, replacement, removal and recreation. Zero tests is a failure. Return the ID, SHA and result. PC records the transitions and acknowledges. This checks native watching, not window behavior.
3. In skills or dotfiles pick the latest merged Mac or shared fix with a reviewed isolated regression check and no recorded port. In the PC source ticket record the full SHA, check command and expected before/after results. Use the source ticket ID plus `-port-1` as the request ID. Ask the owner to select that fix. If none qualifies or the owner declines, record why and leave the trial incomplete.
4. Follow decision 5 on that one fix. If it's already present, record the skip and return to step 3 for the next candidate. Require the regression on the fork base, a pass on the port and unchanged local behavior. Have the owner inspect and merge the fork PR there. Record the agent's verified outcome on the PC source ticket. In docket-9db record only the trial IDs and sanitized outcomes.
5. Have a second reader trace both histories on this PC against the acceptance checks. If either trail is incomplete, leave the trial open and name the missing evidence.

## Ask-first boundaries

Stop before changing permissions, using real data, accessing other apps or repos, altering live settings, installing, widening a port or transferring ownership. No approval here overrides a guard or permits exporting private evidence.

## Left to the builder

Choose current session addresses, disposable locations, the review interval and the smallest reviewed check that demonstrates the requested behavior. Keep those choices within the limits above.
