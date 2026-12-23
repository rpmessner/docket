## Summary

Tickets: docket-1ph.11
Design: docket-1ph.11 docket-q-e56d7e6fe74758e8 f8e85eab4f96d0641b30419090c8df66135e43f9cd7fe39e15ce7adb994c9631 Hide chat, notice at top
Visual change: docket-1ph.11/pull-1198-dark: a pull request card drops Chat about this when the launcher can't start issue chats, at 1198 dark
Visual change: docket-1ph.11/question-1198-dark: a question card drops it too, at 1198 dark
Visual change: docket-1ph.11/pull-658-light: the pull request card at 658 light
Visual change: docket-1ph.11/question-658-light: the question card at 658 light
Visual change: docket-1ph.11/notice-1198-dark: one notice below the top bar says issue chat is unavailable and what to update, at 1198 dark
Visual change: docket-1ph.11/notice-658-light: the notice at 658 light

On a machine whose coordinator-start can't start an issue chat, the window used to offer Chat about this and Retry chat, which failed every time. Now it hides them and says once, below the top bar, what to update.

```diff
 window startup
+  read ~/.config/docket/consumer-contract/launcher.json once (never runs the launcher)
+  match its "executable" to the effective launcher (project override or PATH; skips non-executable files)
+  issue_chat: true  -> chat buttons as today
+  otherwise         -> hide Chat about this / Retry chat on question, step, pull request and reader cards
+                       one notice: "Issue chat unavailable. Update Skills to install a newer coordinator-start, then reopen Docket."
   Open chat still focuses a verified live chat; it never launches on an unsupported launcher
 launcher.json v1
+  optional "executable" (absolute path) and "issue_chat" (bool); {"version":1} stays valid; other unknown keys still fail
```

The CLI's launcher warning now uses the same reader, so a Skills install that writes the new keys isn't warned. The guard hook's reader is unchanged. The PATH lookup with its permission check lives in `crates/docket-platform/src/herdr.rs`, and `boundary.rs` is unchanged. Skills has to write the two keys after checking the launcher (sk-xr6.73; contract fields in docket-nwi.47).

## Try it

Until Skills declares issue chat, every machine shows the notice and no chat buttons. After installing, open a project with a pull request or a question: the notice sits below the top bar, and the cards have no Chat about this. Once Skills writes `"issue_chat": true` with the launcher's path and you reopen docket, the buttons come back and the notice goes away.

## Evidence

Captured: 679b574191c8939b34a607dca786712578865c73 c14cfbe4cc515e948df58979869fe902ab12bd1b

Captured in a private headless Sway with a made-up "Atlas" project and fake `gh`, `hc` and `coordinator-start`, never the owner's window. The launcher log stayed empty in every capture, so nothing was started.

- **Before:** the base offered Chat about this with a version-only declaration.
- **After:** the chat action is hidden, and one notice shows at both widths and themes. Approve on Local and Accept keep their places. With support declared, the four card crops are pixel-identical to Before.
- **Tests:** these failed first and pass now:
  - window `unsupported_launcher_hides_chat_on_the_review_cards` (the chat action was still visible), now 3 chat tests. They cover an unmatched project override, the default PATH, transient retry, verified live focus, and no launch after an unsupported window's live chat ends.
  - CLI `ready_go_accepts_only_the_named_launcher_additions` (the old reader warned), now 4 contract tests;
  - platform `launcher_search_skips_non_executable_path_entry`.

  The boundary test and the gate pass at the head.
- **Not verified:** a real Skills install writing the new keys; native macOS rendering.

## Merge Danger

**Door:** two-way

**Blast Radius:** issue-chat

Until Skills declares support, issue chat is hidden on every machine, including ones whose launcher could start it. That's intended: a hidden button beats one that always fails. It returns as soon as Skills writes the declaration.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
