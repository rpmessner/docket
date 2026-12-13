# Loop: docket-dnc.28 (factory blueprint pilot)

- build docket-fallback t5h, worktree ~/dev/utils/docket-fallback, branch feat/docket-dnc.28-idle-fallback, base e090cde9a75facd578698a24c84be07e7dc60496, model openai-codex/gpt-6.3-astra, brief /home/rpmessner/dev/utils/docket/builds/docket-dnc.28/brief.md, report /home/rpmessner/dev/utils/docket/builds/docket-dnc.28/report.md, fix rounds 0
- select: ready list read (4 tickets ready, all already built or in review; this ticket filed from accepted question docket-q-28d705f75f3e63b8). Gate dispatch_slice: taken as satisfied by that acceptance, not by a separate named-build approval (blueprint difference 1).
- prepare: claimed in_progress, stage set with docket stage.
- build: report received with file; review: gate re-run by coordinator, passes; no leftover windows. try-it: installed at fb3b045 and shown in the main window on dotfiles Timeline.
- try-it: Ryan, "look good" (2026-12-13), on the installed build in his main window.
- publish: pull request 46 (combined with docket-dnc.29). Stage now merge-approval.

## Where the blueprint and the real flow disagreed (pilot notes)
1. select / dispatch_slice: the blueprint wants a separate "launch this named build?" approval. In practice Ryan's acceptance of the question that defined the scope was the approval; a second ask would have been noise.
2. Stage writes: `docket stage` edits the ticket file in the main checkout. Each stage change is an uncommitted edit that needs a branch and a pull request to become the record; I set prepare, build, try-it and merge-approval by hand and skipped review and publish. The stage is not yet a reliable record.
3. try-it: the blueprint assumes a devserve preview owned by try-it-<ticket> plus a recording. For a native window the real step was: install the branch, relaunch Ryan's main window on its workspace, tell him what to look at. No recording.
4. One slice at a time: the blueprint takes one slice to close-out before selecting the next. Two builds ran in parallel on the same base and were published as one combined pull request, because separate ones kept conflicting as others merged.
5. merge-approval: the blueprint has the coordinator ask a confirm question naming the pull request. Ryan merges on GitHub himself, so that question is only needed when the coordinator is to merge.
6. close-out: closing the ticket is another ticket-file commit, which needs its own pull request after the merge; the blueprint treats it as one step.
