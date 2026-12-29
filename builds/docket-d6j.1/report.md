# What decides a project's behaviour today (docket-d6j.1)

## Summary

- A project's rules live in five places: two owner-only docket settings files, its own `docket.toml`, the shared `factory.yaml` in skills, notes in `.factory/imports/house.yaml`, and written instructions.
- The type (production, personal, prototyping) controls two things in code: whether you must Approve, and whether the review stage may be skipped. Its third field, `gate`, changes no command that runs.
- All projects share one stage table. Stage names are also typed into dispatch, docket and the foreman runner, so editing the table alone can't give a project its own stages.
- `factory.yaml` is read as four different copies. The runner stops starting builds after any edit to it, even an unrelated one, until it is rebuilt.
- Changing a type takes effect at the next check, for looser and stricter alike. No build records which rules it started under, so your "looser only for later builds" rule needs a new record.
- Review and the gate can't simply be switched off: later steps look for their evidence. Try it is easier, because dispatch already logs it without proof.
- Install, relaunch, Mac checks and the choice of gate commands are written instructions. An install command could be declared today, but no repo does.
- The files disagree in several places. The one with an effect today: foreman has no usable type, because its entry points at the old folder.

Read on 2026-12-24 at docket `d44c6720`, skills `afbb56ef`, dotfiles `7ee771ed`, foreman `7fc42804`. Claims come from reading code unless marked **Unconfirmed**.

Path shorthand used below:

| Short | Full |
| --- | --- |
| `core/` | docket `crates/docket-core/src/` |
| `cli/` | docket `crates/docket-cli/src/` |
| `win/` | docket `crates/docket-window/src/` |
| `disp/` | skills `skills/dispatch/scripts/` |
| `check_factory.py` | skills `scripts/check_factory.py` |
| `hooks/` | dotfiles `agents/claude-hooks/` |
| `fm/` | foreman `lib/foreman/` |

## 1. Each rule, where it is stored, who reads and writes it

"Live" means the next command, or the next refresh of the window, sees the change.

### Owner settings on this machine (`~/.config/docket/`)

| Rule | Stored in | Read by | Who can write | Takes effect |
| --- | --- | --- | --- | --- |
| Project type | `type` in `projects.toml`; `projects.local.toml` wins | Parsed `core/config.rs:80-149`, `:163-194`. Merge verdict `core/pull/receipt/store.rs:482-505`. Review routing `store.rs:104-127`, used by `disp/closeout.py:1385-1391` and `fm/runner/repo_facts.ex:34`. Settings control `core/config/type_setting.rs:53-67`, `win/view/picker/project_type.rs:77-92` | Owner: the window control (`win/view/picker/project_type.rs:259`) or `docket project-type --owner` (`cli/write.rs:68-86`). Both write only `projects.local.toml` (`type_setting.rs:123`) | Live, both looser and stricter |
| Extra protected paths | `protected_paths`, same files | `core/config.rs:181-191`; added to the shared list at `core/pull/merge_types.rs:138-162` | Owner, by hand. No control exists | Live |
| Which folder an entry means | `path`, `code_path`, `prefix` | `core/config.rs:151-155`, `:534-541`, `:544-611` | Owner | Live |
| Document rules, as a fallback | `docs` | `core/config.rs:534-540`, only when the repo has no `docket.toml` | Owner | Live |
| `github`, `tickets` | `projects.toml` | Not in the parsed struct (`core/config.rs:80-90`). No reader found in the four repos | Owner | No effect found |
| Project is tracked | `repos` in `config.toml` | `core/coordinator.rs:18-20`, `:346`; `hooks/docket-owner.py:276-282`; finding skills for the type table `store.rs:139-163` | Owner | Live |
| Parked | `parked` in `config.toml` | `core/coordinator.rs:199-211`, `:426`; `core/capacity.rs:139-143` | Owner: `docket park --owner` (`cli/write.rs:97-122`) or the window | Live |
| Total builds and project order | `[builds] global`, `order` | `core/capacity.rs:22-30`, `:127-156` | Owner | Live |
| Guard on merge commands | the file `require-merge-approval` exists | `hooks/block-dangerous-shell.sh:665-669` | Owner | Live. If it is missing, the merge hook does not run |

These files have mode 600, but agents run as the same user. The guard hooks do the protecting (`hooks/docket-owner.py:79`, `:1142-1166`, `:1190`), not file permissions.

### Owner settings inside a clone (`.git/`)

| Rule | Stored in | Read by | Who can write | Takes effect |
| --- | --- | --- | --- | --- |
| Per-project build limit | `build-limit` in docket's store | `core/repository/store.rs:154`, `:412`; `cli/slots/window.rs:57` | Owner | Live |
| Temporary work branch | `work-branch` in docket's store | `core/repository/store/work_branch.rs:17-30`, merged at `core/config.rs:392-408` | Owner (`work_branch.rs:37-42`) | Live. If it differs from the committed branch, docket refuses |

Neither reaches a second clone or machine.

### The repo's own `docket.toml`

| Rule | Which copy is read | Read by | Who can write | Takes effect |
| --- | --- | --- | --- | --- |
| `work_branch` | cached `origin/<default>` | `core/config.rs:337-425`, then `core/pull/rules.rs:40-63`; `disp/sync-main.py:38-65`; from there `disp/closeout.py:417-421` | Anyone whose pull request merges | After merge and fetch |
| `work_branch_epic`, `work_branch_until` | same | `core/config/branch_warnings.rs:18-58`, `core/check.rs:369-375` | same | same; warnings only |
| `release_branches` | same | `core/pull/rules.rs:90-100`; refusal at `store.rs:618-625` | same | same |
| `records_merge` | same | `core/config.rs:383-391`; `store.rs:831-861` | same | same |
| `advisory_checks` for records merges | same | `core/config.rs:384-390`, `store.rs:855` | same | same |
| `advisory_checks` for the window and Inbox | **working copy** | `core/forge.rs:9-14`; used at `win/pulls/forge.rs:171`, `core/owner_ops/pull.rs:259`, `cli/inbox/data/pulls.rs:247` | Anyone who edits the checkout | Live, uncommitted edits included |
| `prefix`, `docs` | working copy | `core/config.rs:501-541`; `hooks/branch-ticket.py:29-43` | same | Live |
| `code_repo`, `local_design_pictures` | committed `HEAD` | `core/config/link.rs:81-116`, `core/evidence.rs:17-28` | same | At commit |

The same key, `advisory_checks`, is read from two copies. `docket.toml` is not a protected path.

### Shared factory (skills)

| Rule | Stored in | Read by | Who can write | Takes effect |
| --- | --- | --- | --- | --- |
| What each type requires | `factory/factory.yaml:640-658` | `core/pull/merge_types.rs:35-49`, `:113-171` | Skills pull request with owner Approve | After merge and fetch: docket reads cached `origin/HEAD` |
| Always-protected paths | `factory.yaml:641-645`; the required four are also in `check_factory.py:597` | `merge_types.rs:152-161`, `:179-222` | same | same |
| Stages and edges | `factory.yaml:14-164` | Dispatch `disp/loop_record.py:387-416`; docket's flow map `core/factory.rs:34-60` through `win/model.rs:580-606`; foreman (compiled, below) | same | Dispatch and the map read the skills **working copy**, so live there |
| Runner states and rows | `factory.yaml:167-560` | `check_factory.py:692-792`; `fm/factory_generator.ex`; compiled into `fm/build_machine.ex` | same | New pin, regenerate, rebuild, restart |
| Runner workers | `factory/workers/*/worker.md` | `disp/launch.py:648-668` | same | Next worker launch |

`factory.yaml` therefore exists as four copies at once:

1. Docket's verdict: cached `origin/HEAD` of skills (`merge_types.rs:35-41`).
2. Dispatch and docket's flow map: the skills working copy.
3. Foreman's rules: compiled from the commit in `factory.pin` (`fm/factory_snapshot.ex:7-39`).
4. Foreman's drift check: SHA-256 of the whole live file against the compiled digest (`fm/runner/digest.ex:14-42`).

Copy 4 matters most. **Any** byte change stops new builds, even in the merge-type block the runner never reads. The mismatch latches until restart (`digest.ex:9-12`, `:23`). Today all copies match (`f409a4d5…`).

### Repo factory file and other per-repo files

| Rule | Stored in | Read by | Who can write | Takes effect |
| --- | --- | --- | --- | --- |
| Differences by stage | `.factory/imports/house.yaml`, `x-house.differences` | Shape checked at `check_factory.py:967-1045`; printed by `disp/repo_factory.py:80-86`; invalid file stops `disp/launch.py:1025-1026`. An agent then follows the prose | Pull request; `.factory/` is protected on every type | Next startup or launch |
| Runner mode | `x-house.runner` | `fm/runner/repo_facts.ex:357-374` | same | Next poll, but see section 5: dispatch rejects the key |
| Install command | `.agents/closeout.toml` (`target`, `install`) | `disp/closeout.py:2725-2764`, from the committed copy; `fm/runner/drive.ex:1033` calls it | Pull request. **Not** a protected path | Next install |

No tracked repo has `.agents/closeout.toml`, so `closeout.py install` prints "nothing to install" everywhere. Only skills, dotfiles and docket have a `house.yaml`.

### Per-build records

| Rule | Stored in | Read by | Takes effect |
| --- | --- | --- | --- |
| Gate commands | Typed as `--gate`; kept in `builds/<id>/gates.json` | `disp/closeout.py:1012`, `:1486-1512`, `:1790-1794`. Foreman reads them from the brief's "Done when" (`fm/runner/drive.ex:1435-1447`) | That build only |
| Gate and review evidence | Stage log in `builds/<id>/loop.md` | `merge_types.rs:307-414`, local file first, then the cached records branch | Live |
| One-way door | `**Door:** one-way` in the pull request body | `merge_types.rs:180` (exact line match) | Live |
| Visual change | Ticket label and `Visual change` text | `store.rs:804-821`; `disp/launch.py:384-440` | Live |

### Rules the guards apply to every project alike

| Rule | Where |
| --- | --- |
| Merges must be `--merge`, pinned to a full commit, never `--auto`, squash or rebase | `hooks/merge-approval.py:129-148` |
| Only docket's verdict allows a merge | `hooks/merge-approval.py:71-109` |
| No push to `main` or `master` | `hooks/block-dangerous-shell.sh:49`, `:93`, `:154` |
| Branch name carries a ticket ID | `hooks/branch-ticket.py` |
| Docket's lint files need a question first | `hooks/lint-approval.py:16-19`, for docket only (`is_docket`, `:217-229`) |

- The hooks are live at merge: `~/.claude/hooks` links to the dotfiles folder. Pi and the other harnesses call the same scripts (skills `pi/house-guard/index.ts:36`, `agy-hook.py:72`, `codex-hook.py`).
- The push guard doesn't read `work_branch`, `release_branches` or the default branch name. Release branches are stopped from agent merges by docket's verdict, and from most pushes only because their names carry no ticket ID.

## 2. What assumes one shared table or a fixed list

### Types

| Assumption | Where |
| --- | --- |
| Enum of three types plus Unknown | `core/pull/receipt/explanation.rs:5-21` |
| Allowed reasons named after two types | `core/pull/receipt/store.rs:167-179`, `core/pull/receipt.rs:38-40`, `cli/pull.rs:310-311`, `:386-387`, `:438-439`, `:700-701`, `core/remote/pulls.rs:64-65` |
| No Approve + review always reports "personal"; no Approve + no review always reports "prototyping" | `merge_types.rs:252-256` |
| Missing type means production; `production` skips the table entirely | `core/config.rs:177`, `store.rs:501-503`, `merge_types.rs:67-69`, `type_setting.rs:35-48` |
| Labels and waiting messages per type | `win/pulls/view/project_type.rs:7-10`, `:36-49` |
| Merge guard accepts only the two typed reasons | `hooks/merge-approval.py:103` |
| Close-out accepts only the two typed reasons and has a notice title for each | `disp/closeout.py:1805-1808`, `:1976-1979` |
| Type table shape: three fields, two gate values, `production` required with Approve on | `check_factory.py:593-638` |

A fourth type in the table would be offered in settings and would merge, but it would show as Unknown and be reported under the wrong name.

The `gate` value (`full` or `builds-and-tests`) is checked for spelling and used in wording only (`merge_types.rs:76-80`, `:128`, `:144`). The comment at `merge_types.rs:143` says dispatch picks commands from it; no dispatch code reads it.

### Stages

| Assumption | Where |
| --- | --- |
| Table of procedure and last stage to next stages (about 50 rows) | `disp/launch.py:716-774` |
| Evidence is tied to `build → review`, `review → publish`, `publish → merge-approval` | `disp/loop_record.py:682-683`; docket reads the first two at `merge_types.rs:406-410` |
| Which exits a review result allows | `disp/loop_record.py:977-986` |
| Review coverage and the skip rule look for named stages | `disp/closeout.py:1394-1442` |
| An approval attempt closes only on `merge-approval → integrate` | `disp/loop_record.py:606-611`, `disp/closeout.py:1981` |
| Restart resumes at design, correct or build | `disp/launch.py:949-959` |
| Scores and tallies look for `build`, `publish`, `correct`, `select`, `close-out` | `disp/loop_record.py:483-491`, `:1054-1174` |
| An unknown stage name is refused | `disp/loop_record.py:708-709` |
| Exactly one gate each for Go, design and Approve | `check_factory.py:50`, `:506-538`; `core/factory.rs:22-27`, `:77-82` |
| Every edge needs a runner row, and every row an edge | `check_factory.py:788-792` |
| Every stage must be reachable and reach the end | `check_factory.py:467-485` |
| Two special research edges | `check_factory.py:28-29`, `:453-458` |
| Repo notes may name only shared stages | `check_factory.py:959-965`, `:1033-1045` |
| Foreman's state and stage names typed three more times, outside the generated file | `fm/runner/replay.ex:9-37`, `fm/runner/records.ex:8-19`, `fm/runner/build.ex:9-28` |
| Foreman's stage logic by name | `fm/runner/replay.ex:220-428`, `fm/runner/drive.ex:214-319`, `:891-951` |
| Flow map rows and arrows | `win/graph/factory.rs:37-41`, `win/graph/factory/arrows.rs:22-34`. Unknown stages still get a card (`factory.rs:285-290`), but no arrow |
| Queue status and labels | `win/display_state.rs:36-45`, `win/graph/stages.rs:25-31` |
| A build's start time is `select → prepare` | `core/doc/loop_record.rs:365-374` |

### Where the shared factory lives

- Docket's verdict requires a tracked checkout of one named repo (`merge_types.rs:15`, `store.rs:139-163`). If it is missing, or tracked twice, every type falls back to needing your Approve.
- Repo files must import that same source and path (`check_factory.py:58-59`).
- Foreman has one skills checkout, one compiled machine and one digest for every repo.

### Tests that fix the current shape

- Skills: `scripts/test_check_factory.py:95` and `:515` expect 11 stages. `disp/test_factory_step.py`, `disp/test_loop_record.py` and `disp/test_closeout.py:4729-5325` use stage and type names. The model check in `.claude/skills/verify-factory-stage-log/` is built from the edges and `FACTORY_STEPS`.
- Docket: `crates/docket-cli/tests/receipt.rs:138-827`, `core/pull/merge_types/tests.rs`, `core/pull/receipt/store/tests.rs`, `win/input_tests/graph_factory.rs`.
- Dotfiles: `hooks/test_merge_approval.py:165-203`.
- Foreman: `test/foreman/factory_generator_test.exs`, `test/foreman/runner_test.exs`, and a TLA+ model of the same table (`model/Runner.tla`).

## 3. Which stages depend on each other

| Stage | What later steps need from it | What breaks if it is just turned off | Can it be optional? |
| --- | --- | --- | --- |
| select, prepare | Go, claim, worktree, base commit, loop record, brief | Nothing after it has a build to act on. Docket loses the build's start time | No |
| design | An answered design question for a visible ticket | Launch refuses a design-labelled ticket with no pick (`disp/launch.py:396-443`) | Yes, but switching it off also needs a rule for visible tickets. "The owner described the look" already exists as a bypass |
| build | Commits and report | Nothing to publish | No |
| Gate (a check, not a stage) | A pass at the exact head | Publish refuses with no `--gate` (`closeout.py:1012`). `approved` refuses without a gate record, for every type (`:1855`). Personal and prototyping can't merge without it (`merge_types.rs:249-251`) | Not without a replacement. Which commands run can vary |
| review | A pass at the exact head | Publish refuses unless docket says review isn't needed and the change isn't visible (`closeout.py:1435-1442`). A type with `review: true` never merges. `correct` can't be reached, because its only way in is review | Yes, already works for non-visible changes. For visible ones the dispatch and foreman tables have no path past review |
| correct | Fix commits | Findings have nowhere to go | Only together with review |
| try it | Dispatch: nothing. Foreman: a presenter result at the head | Dispatch logs it on its own at publish (`launch.py:755-757`), so a skipped trial looks done. Foreman refuses to publish (`drive.ex:1383-1411`) | Yes in dispatch; foreman needs a second path |
| publish | The pull request, its head and base | Approve, merge and the notice all key on the pull request URL and head | No, while merging needs a pull request |
| merge approval | A verdict from docket | Turning the wait off is what `owner_approve: false` does. The stage must still be logged, or the approval attempt never closes (`loop_record.py:606-611`) | The wait is optional; the step isn't |
| integrate | A verified merge | Install and close-out refuse without one (`closeout.py:2725-2733`) | No |
| Install (inside integrate) | `install.json` | Nothing in dispatch. Foreman passes the file to its close-out writer (`drive.ex:1033-1046`) | Yes, already optional |
| close-out | Closed ticket, freed slot, published records | Tickets that wait on this one stay blocked from merging (`store.rs:710-744`). A coordinator's own build keeps its slot (`closeout.py:2543-2547`). Another machine can't see the gate and review evidence (`merge_types.rs:437-463`) | No |

Two evidence details for the spec:

- With review off there is no `build → review` move. The verdict then depends on the separate `check: gate` entry (`merge_types.rs:373-386`), which publish writes. A project with a custom path must keep writing that entry.
- Personal and prototyping evidence is written by agents. Docket checks that it names the right commit, not that the commands ran or which ones they were.

## 4. Rules that exist only as written instructions

| Rule | Where it is written | What code does about it |
| --- | --- | --- |
| Which gate commands a repo needs | skills, dotfiles and docket: `house.yaml`. form-engine, gw2, foreman: `AGENTS.md`. docket also: `docs/coordinator.md:101` | Runs whatever is passed as `--gate`; never compares it with the repo's rule |
| Extra checks when certain files change | skills and dotfiles `house.yaml` | Nothing |
| docket install and receipt | docket `docs/coordinator.md:138-155` | `scripts/install.py` exists; nothing calls it after a merge |
| Relaunch the owner's window, on which workspace, after which locks clear | docket `docs/coordinator.md:142-155` | Nothing |
| dotfiles steps after a hook change | dotfiles `house.yaml`, integrate note | Nothing |
| form-engine install needs approval first | form-engine `AGENTS.md:17` | Nothing |
| Addon deploy, reload, never during a raid | the workspace instructions | Nothing |
| Mac results come from work_mac at the exact head | docket `house.yaml`, review note; `docs/specs/mac-routine.md` | Nothing in the verdict |
| Mac pictures come through an owner step | docket `docs/coordinator.md:92-93` | Nothing |
| Test windows open only on workspace 15 | docket `house.yaml`, build note | Nothing |
| docket's protected files need approval | docket `house.yaml`, `docs/coordinator.md:102-103` | Partly: the commit hook covers some of the list (`lint-approval.py:16-19`), not all of `scripts/` or `boundary.rs`. The merge verdict doesn't know the list |
| Scan for secrets before publishing dotfiles | dotfiles `house.yaml`, review note | A pre-commit scan covers staged files only (dotfiles `AGENTS.md:227-228`) |
| No work project names in public repos | instructions only | Nothing found |
| No owner name in public captures | skills `closeout.md`, Owner name check | Enforced, but the list is an untracked environment variable (`closeout.py:615-621`) |
| Same-day pull request when an epic branch ends | docket `docs/coordinator.md:35-38` | `docket check` warns |

Foreman's spec already treats notes on stages no agent works as a missing rule. It keeps a repo out of drive mode until each one is declared (skills `docs/specs/factory-runner.md:518-524`). docket and dotfiles both have integrate notes, so both are affected.

## 5. Settings that contradict each other today

| # | Contradiction | Effect |
| --- | --- | --- |
| 1 | `projects.toml` points foreman at `foreman.old`; `config.toml` tracks `foreman` | `docket repo review-routing --json` in foreman returns `null` for both fields. It always needs review and your Approve, and no type can be set for it. The `fm` prefix looked up from another repo resolves to the old folder (`core/config.rs:564-579`) |
| 2 | gw2 is in `config.toml` but not `projects.toml` | Same `null` result; no type can be set |
| 3 | ui-o-matic is in `projects.toml` but not `config.toml` | Type reads as production, review unknown |
| 4 | Foreman reads `x-house.runner`; the shared checker allows only `repo` and `differences` (`check_factory.py:66`, `:1025`) | Confirmed on a scratch copy: adding `runner: drive` fails with "unknown key 'runner'". Merging it would stop `launch.py prepare` in that repo |
| 5 | docket's `house.yaml` says build from an integration branch, "never into main", and install with `cargo install`. `docket.toml` sets no work branch, so builds target `main`, and `docs/coordinator.md:138-139` says `scripts/install.py` | Agents get two answers for the target and the install |
| 6 | docket sets `advisory_checks = ["mac"]` and `house.yaml` mentions a hosted Mac workflow | No workflow files are tracked in docket, so nothing in the repo produces that check |
| 7 | An empty list of GitHub checks passes in close-out (`closeout.py:1857`) and counts as missing in docket (`core/pull/receipt.rs:143-146`) | In a repo with no hosted checks, `records_merge` can never allow a merge |
| 8 | The merge-types spec, decision 7, lists form-engine, ui-o-matic, wow-addons and we_go_next_dev as personal and foreman as prototyping. Settings have form-engine as prototyping and no type for the rest | The rest act as production, the strict side |
| 9 | The runner spec says form-engine is parked (decision 36); `config.toml` doesn't park it | The setting wins |
| 10 | form-engine's allowed documents differ between `projects.toml` and `docket.toml` | `docket.toml` wins; the other is dead text |
| 11 | `~/.config/foreman/foreman.toml` still holds an older copy of the project list | Docket reads it only for `docket registry adopt` |

Not a contradiction, but a gap: the always-protected list covers the guards and the factory. It leaves out the code that decides or writes evidence:

- docket's verdict (`core/pull/`)
- dispatch's `closeout.py` and `loop_record.py`
- hook registrations (`agents/claude-hooks.json`)
- `docket.toml` and `.agents/closeout.toml`

This is safe today because docket, skills and dotfiles are production. If one were loosened, an agent could change how approval works without Approve. In any personal or prototyping project, a pull request can already drop `release_branches` or change the install command without Approve.

## 6. What this means for the open decisions

These are options for the owner. None is chosen here.

### docket-d6j.4: stages and custom steps

What the code allows with least change:

- **Fixed:** select, prepare, build, publish, integrate, close-out, and a gate of some kind.
- **Switchable, with work:** design, review (with correct), try it, waiting for Approve, install.

| Option | Good | Costs |
| --- | --- | --- |
| A. One shared table; each project sets switches that existing guards read | Matches how review skipping works now. Foreman's compiled table can stay, with new guards | Every allowed skip needs an edge, a dispatch row and a runner row. A switch combination nobody planned isn't possible |
| B. Generate a table per project from a template | Real differences between projects | Dispatch's procedure table, foreman's three name lists, its single compiled machine and digest, and the model check all assume one table |
| C. Keep every stage and log a skipped one as "skipped by settings" | The evidence chain and tools keep working, and history shows what was skipped | A new kind of log entry that docket, dispatch and foreman must learn. Logs get longer |

A and C can be combined.

Custom steps:

| Option | Good | Costs |
| --- | --- | --- |
| Run inside an existing stage, as an extra gate command or an install command | The machinery exists: time limits, logs, pass or fail, receipts | Only commands, not agent work. Shows as part of that stage |
| A real new stage | Visible on the map with its own state | Needs all the edits in section 2 for each one |

Fixed points that already have a hook: before publish (gate commands) and after merge (install). Points without one: after prepare, after review, before merge, after close-out.

A failed step today:

- **Gate:** publish stops. Foreman moves the build back to review (`factory.yaml:428-437`); in dispatch the coordinator decides.
- **Install:** the instructions say to keep the ticket open. Foreman holds the build. The merge is not undone.

Questions to settle:

- Should a visible change be able to skip review? No path exists.
- Must try it leave proof? Dispatch doesn't ask for any; foreman does.

### docket-d6j.6: checks, public repo rules, notices

| Option for gate commands | Good | Costs |
| --- | --- | --- |
| A. Declared list per project, compared by close-out | Ends the gap where any `--gate` counts. Makes the type's `gate` field mean something | Needs rules for checks that depend on changed files, as skills and dotfiles have |
| B. One script per repo (`scripts/gate.sh` style) | Simple; docket and form-engine have it | An agent can edit the script in the same pull request, unless it is protected |
| C. Leave it in the brief | No work | The setting would show something nothing enforces |

- **Blocking or warning:** `advisory_checks` covers GitHub checks only. It has no effect on the personal and prototyping verdicts, which never look at GitHub checks (`store.rs:517-590`); close-out requires all of them to pass (`closeout.py:1856-1859`). A setting needs one meaning for both.
- **Which machine:** nothing records where a check ran. A "must pass on the Mac" rule needs a new evidence entry, or stays an owner step.
- **Public repo rules:** the owner-name check runs at publish and shows the pattern. A work-name list has the same problem: it can't be written in the public repo it protects, so it belongs in owner settings on each machine.
- **Notices:** only "merged without Approve" is sent from code, with one title per type (`closeout.py:1806-1807`). Everything else is instructions, so notice settings start from almost nothing.

### docket-d6j.7: where settings live

| Option | Agents can't edit | Reaches other machines | Costs |
| --- | --- | --- | --- |
| A. Extend `projects.toml` and `projects.local.toml` | Yes, through the hooks already in place | No. No sync was found, so it needs one | Least new code. The two files already mean shared and per-machine |
| B. A protected file in each repo, read from the cached default branch | Yes: needs Approve, as `.factory/` does | Yes, through git | Each change is a pull request, so the window can't apply it at once. Public repos would show the settings. Reverses "types never live in the repo" |
| C. A table in skills' `factory.yaml` | Yes | Yes | Every edit stops foreman's new builds until a rebuild. Lists projects in one shared file |
| D. A separate private settings repo that docket writes for you | Needs a new guard | Yes, with history and undo | A new thing to set up, fetch and keep current. "Stricter at once" waits for a fetch on other machines |

If C is wanted, foreman's digest would first have to cover only the parts it compiles.

**Recording the rules a build started under.** Nothing does this today. Two places fit:

- The loop record. Easy, and foreman and docket already read it. Agents write it, so a build could claim looser rules.
- An owner-side snapshot that docket writes when it grants the slot. Agents can't edit it, but it needs new storage and cleanup.

Either way, the verdict could apply the stricter of the starting rules and the current ones. That gives "stricter at once, looser later" without tracking each change.

**What counts as stricter.** The window's only test today is whether Approve goes from needed to not needed (`win/view/picker/project_type.rs:120-127`). Going from personal to prototyping drops review, yet it isn't treated as loosening. A full settings screen needs a direction for every field:

- Clear: Approve on, review on, more protected paths, more blocking checks, more release branches.
- Not clear: a different gate command, a different work branch, a changed install step. These could count as looser by default.

**Moving over without changing behaviour.** Fix contradictions 1 to 3 first, or the import will copy a wrong or missing entry. Unknown must keep meaning "needs Approve".

## Not confirmed

- **Installed versions.** I read source, not the installed docket binary, and didn't compare the two. The installed `docket repo review-routing` and `docket branch` gave results that match the source.
- **The running foreman watcher.** One is running against skills. I didn't check which build it is.
- **Other machines.** I didn't read settings on work_mac or the other Mac.
- **The "mac" check.** Something outside the docket repo could still post it to GitHub.
- **`github` and `tickets` in `projects.toml`.** No reader found in docket, skills, dotfiles or foreman; other tools weren't searched.
- **How soon the window shows an outside change to the type.** Merge checks reread it each time. The picker rereads it on opening (`win/view/picker/project_type.rs:61`). I didn't trace the pull request list's refresh.
- **Hook coverage.** I read the guard's rules but didn't try to get past them.
