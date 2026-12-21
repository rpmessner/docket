## Summary

Tickets: docket-a56

After some clicks (a project's "needs you" badge, an inactive project tab, answering a question while its editor is focused, an empty Graph or Timeline), focus stayed on an element that was no longer drawn. GPUI then sent keys only to the window root, so every shell key stopped working: `/`, Escape, copying selected text, history keys and Tab.

```text
after each painted frame (deferred, so newly focused editors keep focus)
  if nothing is focused, or the focused handle was not painted
    focus the shell's desk handle (always tracked on the shell root)
painted handles, including text editors, are never disturbed
```

- The shell root always tracks one desk focus handle; reading a ticket or document focuses it instead of swapping in a second handle.
- List hands focus to its search field like Graph and Timeline; Graph and Timeline only take focus when their pane will paint.
- The Hide or Show decisions button passes Tab along like the top bar and footer.
- docket-nm3's window shortcut interceptor (Close, Quit, Hide, Minimize) is unchanged; its test now focuses a never-painted handle directly.

## Evidence

- Red first: 5 new real-window-input tests failed before the fix (Tab after a badge click, history keys, copy and Escape of selected text, `/` in List after a focused editor disappears, `/` and Escape in Answered after a project click). A sixth checks a painted text editor keeps focus and editing.
- Green: the stale-focus, kit rail, check-ins and nm3 shortcut tests pass.
- Full gate recorded with closeout at the head, in 6m41s. An earlier draft spun a test for 11 hours; this version finishes normally.

Nothing a user sees changes except that keys keep working, so there are no captures.

## Merge Danger

**Door:** two-way

**Blast Radius:** keyboard focus

Focus is reclaimed after every frame in which the focused element wasn't painted. If a pane relies on focusing something it never paints, that pane loses focus to the shell; the tests cover the known panes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
