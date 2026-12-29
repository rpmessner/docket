# Project settings: stages, approvals, checks and releases per project

Status: approved by the owner on 2026-12-25 (docket-q-b9f60f3566fe6a31). Ticket: docket-d6j (wayfinder map). Owner answers: docket-q-7cdecb79205f96d9 (scope), docket-q-6d52ee662160dc5a (approvals), docket-q-f818da014e51328f (stages), docket-q-c007d6e7b74a7486 (releases), docket-q-a8a0e87e76db053e (checks), docket-q-7b3cc48e77222767 (storage), docket-q-375584c9ba986faf (layout), docket-q-a92fd499cdb19042 (moving over). Research: docket-d6j.1 (what decides behavior today), docket-d6j.2 (what other tools offer). Design pack: [project-settings.design.md](project-settings.design.md).

## Goal

Each project has a settings screen in docket where the owner chooses its approvals, stages, checks, notices, branches and releases, starting from a template, and every tool that acts on the project follows those choices.

## Why

The three project types differ in three fields, and one of those does nothing. The owner wants to decide per project which steps run, when they are asked, and what happens after a merge, and expects to need settings nobody has named yet. Research found the largest unnamed gaps after the merge: nothing records what is live, how to go back, or that a check never ran.

Success: the owner changes how a project works in one place, sees the effect before saving, and never has to loosen a whole project to get past one problem. No project behaves differently on the day it moves over.

## Non-goals

- Choosing models and accounts per session (skills sk-0kq).
- A free-form workflow editor, or a language for conditions.
- Steps done by an agent, or custom steps at other points than the two in decision 13.
- Several approvers, gradual rollouts, spending limits, a merge queue.
- Isolating secrets from builds. A release step can say which named keys it uses, but agents run under the owner's account, so this is not protection.
- Anti-goals, each a failure even if the rest works: an agent can loosen a rule; a project gets looser by moving over; a setting shows on screen that nothing enforces; a skipped step looks as if it ran.

## Decisions

### Templates and changes

1. (user) Production, Personal and Prototyping become starting templates. Every setting can be changed, and a changed setting shows the template's value beside it with a way back.
2. (user) A new project starts from Production.
3. (user) When a template changes, settings the owner never touched follow it, after a preview of the projects affected. Changed settings stay.
4. (agent call) Docket ships the templates. A project records which template version it follows, so a docket update alone changes no project.
5. (user) "Defaults for all projects" covers only notices, cleanup times, the private word list and the starting template for new projects. It never changes approvals, stages, checks or releases. A project's own value wins over the default.

### Approvals

6. (user) Settings and choices, strictest first:

   | Setting | Choices | Production | Personal | Prototyping |
   | --- | --- | --- | --- | --- |
   | Starting work (Go) | every ticket; epics cover their tickets; bugs and chores start alone | epics | epics | epics |
   | Design pick | the owner always picks; the agent picks and shows it afterwards | owner | owner | owner |
   | Approve before merging | always; only for risky changes; never | always | never | never |
   | Try it | always; only for risky changes; never | always | always | always |

   (agent call) "Bugs and chores" means tickets of type bug or chore that are not visual. Design and Try it apply only to visual changes, whichever choice is set. Try it is on in all three templates because every visual change goes through it today, whatever the project's type.
7. (user) A project's risk checklist: visual changes; hard to undo; named folders; new outside dependencies; pull requests over a size. All ticked except size. One match is enough.
8. (agent call) How docket reads each one: visual is the ticket's Visual change answer; hard to undo is the pull request's one-way mark; named folders are paths, checked on both sides of a rename; a new outside dependency is an added entry in a dependency file docket knows; size is lines added plus removed, not counting tickets, build records and lock files. A file docket cannot read counts as a match.
   Not every fact exists at every stage, and a fact that does not exist yet is not "can't tell":
   - Design uses the ticket only: visual, and hard to undo if the ticket says so.
   - Review and try it use the ticket and the finished build's changes. The builder states whether the change is hard to undo in its report, not only in the pull request.
   - Approve uses the pull request as it stands at merge. If it now matches a risk, and review or try it was skipped because it did not, the build goes back to the skipped stage before it can merge.
9. (agent call, flagged for the owner) "Never" keeps today's Personal and Prototyping behavior: changes marked one-way, and changes to the project's protected folders, still need Approve. The screen says "Never, except one-way changes and protected folders".
10. (user) When several rules match, the strictest wins. When docket cannot tell whether a rule matches, it asks the owner. Waiting never counts as approval.
11. (user) Anyone can make one ticket stricter than its project. Only the owner can make one looser. The ticket shows the difference and who set it.
    (agent call, flagged for the owner) The owner's exception for one ticket applies at once, even to a running build. It is the one thing decision 38 does not override, and it cannot touch the always-on protections.
    (agent call) Agents write a ticket's type, its Visual change answer and a change's one-way mark. Docket keeps the answers the build started with, and a later edit counts only if it is stricter, unless the owner makes it. A wrong answer given before the build starts is still possible, as today; review looks for it.

### Stages and custom steps

12. (user) Design, review (with fixing its findings), try it, the wait for Approve, and install can be turned off or limited to risky changes. Select, prepare, build, publish, merge and close-out always run. Review for visual changes has its own switch: it stays on unless the owner also turns on "visual changes can skip review". Templates: review is on for Production and Personal, off for Prototyping.
13. (user) Custom steps are commands at two points: before the pull request opens, and after the merge. Each has a name, a command and a time limit; running out of time is a failure.
14. (user) A failed step before the pull request stops it and sends the build back. A failed step after the merge keeps the merge, leaves the ticket open and tells the owner.
15. (user) A skipped stage is logged as "skipped by settings", with the setting. It never leaves the same record as a stage that ran.
16. (agent call) Stages stay one shared table for every project. Settings choose between edges that table already allows; the table gains the edges it lacks today for a visual change that skips review or try it.
    (agent call, flagged for the owner) Try it means the change is running and recorded for the owner to try. It does not wait for the owner by itself: the owner tries it when asked to Approve. An agent makes the record. Today dispatch logs this step without any record; for builds started after the move, docket refuses to open a visual change's pull request without one. The record stays good when only change documents were added, or the base merged cleanly without touching the tried files.
    (agent call) Install is not a switch of its own. It is a custom step after the merge, and off means there is no such step. A project whose install is written instructions today shows "Written in the project's instructions" until the owner turns it into a step. When a project gets release targets, the target replaces the install step.

### Checks

17. (user) A project lists its checks. Each has a command, when it runs (always, or when named files change), must pass or warn only, and optionally the machine it runs on. At least one must-pass check always applies.
18. (user) Docket refuses to open a pull request whose must-pass checks did not all pass at that commit. (agent call) A pass carries over exactly as today: when only change documents were added after it, or the base merged cleanly without changing the tested files. Must pass and did not run blocks. Warn only and did not run shows "not checked", never a pass. The result records where it ran. (agent call) If the pull request changes the script a must-pass check runs, it needs Approve.
19. (agent call) Until a project has a list, its checks stay "as written in the brief", as today, and the screen says that docket does not enforce them. This and a written install (decision 16) are the only settings allowed to be unenforced, and neither can be chosen again once replaced.
20. (user) Emergency override: the owner alone can skip one named check, once, for one exact commit, with a reason that stays on the record. The carry in decision 18 does not extend an override. It cannot skip the always-on protections.

### After the merge

21. (user) A project lists targets. Each has a release step, a check that it worked, an undo step or "can't be undone", an approval setting, and optionally the target it follows. Off until the owner adds one.
22. (user) The approved commit moves from target to target. A host that deploys from a branch is a kind of release step, not a different model.
23. (user) A release step is a fixed script docket starts, or the project's own host or build service. No agent runs one by hand. (agent call) Each target belongs to one machine, which runs its releases one at a time and keeps its record. Close-out asks for the release after the merge, so no window has to be open. Other machines can show the target and ask for a release, an undo or a hold. If the target's machine is off, the release waits.
24. (user) Each target shows its live version, since when, and its last good version. "Released" means the target reported the version.
25. (user) Undo puts back the last good version, pauses automatic releases to that target, and files a ticket for the fix. (agent call) Only the owner ends the pause, and the version that was undone is never released again by itself: that takes a newer version, or the owner releasing it.
26. (user) A step marked "can't be undone" asks for approval unless the owner says otherwise.
27. (user) Hold releases needs a reason and may have an end time. An optional "safe to release?" command can also refuse. Undo works during a hold.
28. (user) With targets, a ticket finishes when the change is live on every target marked required. Without targets, it finishes at the merge. (agent call, flagged for the owner) Until then it shows "Merged, not live yet", its build slot and work folder are freed, and tickets that depend on it can go ahead. A failed step after the merge still holds them back, as a failed install does today.
29. (user) Versions are the commit, or a number the owner chooses for things others download. A tag is added after the release passes its check.
30. (user) Fixed: one release per target at a time; an older version never replaces a newer one except by undo; a failure stops the targets that follow.
31. (agent call) The branch settings a project has today (where work lands, the epic that ends a work branch, release branches, records merges) show on the screen under Merge. They stay in the repository's own file until targets are built, and are read-only on the screen until then, with a line that says where they are set. Once targets exist, the owner's settings hold them, and a differing value in the repository is a warning, never a rule.

### Privacy, notices and cleanup

32. (user) A private list of names and words stops a public project's pull request on a match in its text or changed files. The list never appears in the project, its pull request or its logs; the message names the file and line only. Pictures still need a look in review.
33. (user) Notices have three levels: interrupt, Inbox, log only. Defaults: interrupt for a failed release, an undo, and a decision that blocks work; Inbox for a merge without Approve; log for the rest.
34. (user) Leftover work folders and old installed versions are cleared after 14 days by default. (agent call) Close-out still removes a finished build's folder straight away, as today; this catches the ones it missed. Unmerged work, records, and the current and last good versions are always kept.

### Where settings live and when they apply

35. (user) Settings live in a small private repository that docket writes on each save. Each machine has a small local file for exceptions. Projects that exist only on the work Mac keep all their settings there.
36. (user) Agents cannot write either one. The guard that protects today's settings files covers both, and saves come only from docket's window or the owner's own command. (agent call) The guard ships before the first settings file is written.
37. (user) A stricter change applies at once. A looser one applies only to builds that start afterwards.
38. (user) When a build starts, docket saves a copy of its rules where agents cannot edit it. At merge, each setting takes the stricter of the copy and the current rules. (agent call) Lists take both sides together: every risk tick, protected folder and must-pass check on either side applies. A build with no copy needs the owner's Approve.
39. (user) A change whose direction is not obvious counts as looser. (agent call) These are: a different command, branch, release step, target order or time limit.
40. (user) If settings are missing, unreadable or cannot be fetched, docket uses the last good copy and says how old it is. With no copy, everything needs Approve.
41. (agent call) Before a merge without the owner's Approve, docket fetches the settings once. If that fails, decision 40 applies.
42. (agent call) If two machines change the same setting before either syncs, the stricter value applies and the owner is asked which to keep. Changes to different settings are combined.
43. (user) Every save shows a preview first, split into stricter (now) and looser (later builds), with its effect on open pull requests and running builds. A restore is saved as a new change. History shows who, when and why.
44. (user) Always on, for every project: agents cannot change settings; a merge uses the exact commit that was checked; changes to the guards need Approve.
    (agent call) The guards are today's shared list plus the code that decides or records approval: docket's verdict and rules, dispatch's close-out and stage log, and the hook registrations. The three repositories that hold them are Production, so this changes nothing on the day they move. A project's own branch and install files join the list through skills sk-cmw, a separate change that lands first.

### One answer for every tool

45. (agent call) Docket works out a project's rules in one place, and answers "what applies to this ticket or pull request, and why" as data. Dispatch, the merge guard, the runner and the window read that answer. None of them reads the settings files.
46. (agent call) A merge allowed by settings gets a new reason in docket's verdict. The merge guard and close-out learn it before docket returns it, and refuse reasons they do not know, as today.
47. (user) Until foreman's runner can read settings, it leaves alone any project whose stages differ from its template, and the coordinator handles those builds. The screen says which of the two handles the project.

### Moving over

48. (user) A project's type becomes its template with nothing changed. Docket shows before and after for each project and switches only when the owner confirms. A project whose type cannot be read moves over as Production.
49. (agent call) Extra protected folders move over with it. A project that has not switched keeps using today's files and types; both ways work side by side until every project has switched. Running builds get a copy of today's rules at the switch, and finish under them.
50. (agent call) Setting up the private repository is one owner step. Until it is done, settings are saved on this machine only, and the screen says so.

### The screen

51. (user) Layout D: the steps a change goes through, in order, on the left; the chosen step's settings on the right, with "What will happen" examples under them. It opens from a Settings button in the Projects menu, which replaces the type button.
52. (agent call) "What will happen" shows three sample tickets (a small bug fix, a visual change, a new outside dependency) worked out by the same code as decision 45, so it cannot disagree with what really happens.
53. (agent call) States and their words:

    | State | What shows |
    | --- | --- |
    | Loading | "Loading settings…" |
    | Nothing changed | "Nothing changed" beside the template |
    | Changed | "N changed"; each changed setting shows the template's value and "Use this" |
    | Unsaved | "N unsaved changes", Discard, Preview and save |
    | Preview | "Stricter: starts now" and "Looser: only for builds that start later", each with its effect; optional reason |
    | Changed elsewhere | "These settings changed on another machine. Here is the new preview." |
    | Save failed | "Couldn't save: <reason>. Your changes are still here." |
    | Saved, not synced | "Saved here. Not on your other machines yet." |
    | Can't be read | "These settings can't be read", the last good copy and its age, no editing, Try again, Go back to a version |
    | No targets | "Nothing is released yet" and Add a target |
    | Locked | the protection, its reason and "Always on" |
    | Narrow window | the steps first; choosing one replaces them, with a way back |

54. (agent call) The owner can do everything the screen does from the command line, under the same rules and with the same preview.

### Order

55. (user) Three parts, each usable by itself: first the screen with approvals and stages (decisions 1 to 16 and 35 to 54); then checks, notices, privacy and cleanup (17 to 20 and 32 to 34); then releases, undo and branches (21 to 31). A step whose part is not built yet shows what happens today and has no controls.

### State: changing settings

| State | Event | Next | Effect |
| --- | --- | --- | --- |
| Viewing | change a setting | Unsaved changes | |
| Unsaved changes | change another | Unsaved changes | |
| Unsaved changes | discard | Viewing | edits dropped |
| Unsaved changes | Preview and save | Preview | read stored settings, work out effects |
| Preview | keep editing | Unsaved changes | |
| Preview | save, stored settings unchanged since the preview | Viewing | write a new version |
| Preview | save, stored settings changed | Preview | new preview |
| Preview | save fails | Unsaved changes | say why |
| any | settings can't be read | Can't be read | show the last good copy |
| Can't be read | readable again | Viewing, or Unsaved changes if there were edits | |

Rules: a save writes exactly what the last preview showed. Nothing can be saved while settings can't be read. Edits are lost only by discarding them.

### State: one release target

| State | Event | Next | Effect |
| --- | --- | --- | --- |
| Up to date | a change merges | Newer version waiting | |
| Newer version waiting | no hold, no approval needed | Releasing | start the release step |
| Newer version waiting | no hold, approval needed | Asking you | ask for that version |
| Asking you | a newer change merges | Asking you | ask for the newer version |
| Asking you | the owner approves, no hold | Releasing | start the release step |
| Releasing | the target reports the version | Checking | run the check |
| Releasing | the step fails or times out | Stopped | tell the owner, stop later targets |
| Checking | passes | Up to date, or Newer version waiting | record last good, tag, let the next target start |
| Checking | fails or times out | Stopped | tell the owner, stop later targets |
| Stopped | Undo | Undoing | pause automatic releases |
| Up to date, Newer version waiting, Asking you or Waiting for a fix | Undo, an earlier good version is kept | Undoing | pause automatic releases |
| Undoing | works | Paused after undo | file the fix ticket, last good is live |
| Undoing | fails | Stopped | tell the owner |
| Paused after undo | the owner resumes, a newer version than the undone one exists | Newer version waiting | |
| Paused after undo | the owner resumes, the undone version is still the newest | Waiting for a fix | |
| Waiting for a fix | a change merges | Newer version waiting | |
| Stopped, Paused after undo or Waiting for a fix | the owner releases again, no hold | Releasing | the newest version; the pause ends |

Rules: a target that asks never releases a version the owner did not approve. Nothing releases by itself while paused. Nothing starts during a hold, but undo always can. Last good is always a version whose check passed. Only undo goes to an older version. The undone version goes out again only when the owner releases it.

## Acceptance checks

1. For every tracked project, docket's answer for a fixed set of recorded pull requests is the same before and after moving over: approved or not, and what is missing. So are the stages a visual and a non-visual ticket go through. Baseline: today's verdicts and stage logs, saved before the change. The one allowed difference is the trial record in decision 16.
2. An agent session that tries to write the settings repository, the local exceptions or a build's rule copy is refused by the guard, through each harness the guard covers.
3. With a build running, change Approve from always to never and save: that build's pull request still waits for Approve, and a build started afterwards does not. Change it from never to always: the running build's pull request waits.
4. Turn review off for a non-visual change: the ticket's history says "skipped by settings", and docket's record does not contain a passed review.
5. A pull request that adds an outside dependency in a project set to "only for risky changes" waits for Approve and names the reason; one that only fixes a bug merges without it.
6. Make the settings unreadable: the screen shows the last good copy and its age, and a merge that settings would have allowed follows that copy. Remove the copy too: the merge waits for Approve.
7. A must-pass check that never ran stops the pull request from opening. After the owner's override for that commit, it opens; one more commit that changes code, and it is stopped again.
8. Release a version whose check fails, then undo: the last good version is live by the target's own report, another merge does not release, and after Resume it does.
9. Undo works while releases are held; a release does not start.
10. A word from the private list in a public project's pull request stops it, and the word appears in no log, pull request or record.
11. From outside docket: after each part is installed, the owner changes a real project's setting in the window, starts a ticket, and sees the build do what "What will happen" said.

## Verification plan

- Test seams, all existing: docket's merge verdict and command-line output; the window's simulated-input tests for the screen; dispatch's close-out tests; the merge guard's tests. One new seam: the function in decision 45, tested with a table of settings, ticket and pull request against the expected answer.
- Property test for decision 38: for any two rule sets, the combined set never allows what either refuses, except where the owner made an exception for that ticket.
- The state tables are checked with models (design pack, State). Keep the release model checked against the code after the build, because a wrong step there puts a bad version live.
- Pictures of every state in decision 53, wide and narrow, light and dark.
- Checks 2, 6 and 8 run on a scratch project before a real one switches.

## Ask-first boundaries

- Switching any real project over, or changing any project's current type.
- Creating the private repository, or putting anything in a public one that names a private project.
- Editing the shared stage file in a way that stops the runner before its rebuild is ready.
- Anything that lets a merge through on evidence the current types would refuse.
- Installing or changing anything on the work Mac.
- Adding a setting not listed here.

## Left to the builder

- File names, format and layout of the settings repository, and where local exceptions and rule copies are kept, within decision 36.
- How often docket fetches settings, beyond decision 41.
- Which dependency files are known first.
- Splitting the parts into tickets, and keeping or retiring the type command once every project has switched.
