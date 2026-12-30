## Summary

A project's chat can now run in agy (Antigravity). Choose an Antigravity model under Model defaults → Chats, and docket starts, focuses and resumes that chat in agy, with the same house guard as Claude Code.

```text
Model defaults → Chats        # now lists Antigravity models (catalog.rs valid_choice)
Start / Focus repo coordinator + chat
  herdr::owner_chat::ensure
    reuse the live agy chat for this project, or
    install the shared house guard (skills' agy-hook.py) into an extra workspace
      under docket's protected settings directory, never in the project
    hc run agy --model … --add-dir <workspace> [--conversation <saved id>]
  agy SessionStart → docket records the exact conversation ID (checked against both workspaces)
answers                       # Herdr reports app=antigravity / program=agy; delivery recognizes it
```

Coordinators, builds and issue chats are unchanged; coordinators in agy are docket-jaj. Nothing changes in skills. Claude Code stays the default.

Tickets: docket-6gu

## Try it

1. In the docket window, open **Projects → Model defaults → Chats**, pick an Antigravity model, and save.
2. On dotfiles, close any existing chat tab (leave the coordinator running), then click **Focus repo coordinator + chat** or **Start repo coordinator + chat**. The `chat` tab opens in agy and knows it's owner-chat.
3. Ask it to remember a word, close only that tab, and reopen it from docket. It still knows the word.
4. Have the chat ask a question and answer it in docket. The answer reaches the agy tab.

Try the guard (bare rm, push to main, merge without Approve) only in a throwaway repo.

## Evidence

No visible change beyond the Antigravity entries in the existing model list, so there are no pictures.

Checked in a scratch project with a real, separate Herdr:

- With an Antigravity model (Gemini Neon, Low) saved, docket opened and focused the `chat` tab in agy. The chat recognized its owner-chat role and filed a test ticket.
- The live guard refused a bare `rm` and a push to main. It refused a pinned merge of a tracked test pull request that had no Approve ("No approval on record … Wait for owner approval of the current head"), and the recording forge got no merge call.
- After the tab was closed, docket reopened the same conversation, the chat recalled its marker, and the answer to a question asked after resuming reached the agy terminal.
- Window tests: 1,246 pass. The one failure is `owner_unfixable_picture_offers_send_back`, which fails the same way on main when the data folder is empty. A regression in `coordinator_controls` found in the full run (an unreadable model settings file refused the launch) is fixed.
- Clippy shows only main's known Rust 1.101 findings, which docket-cc1 fixes. Formatting, the desktop and no-desktop builds, cargo-deny, lint floor, text guard, script tests, Mac script tests and `docket check` pass.

## Merge Danger

**Door:** two-way. Agy is used only when someone picks an Antigravity model for a chat.

**Blast Radius:** small. Chat start and focus. Claude Code chats take the same path as before.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
