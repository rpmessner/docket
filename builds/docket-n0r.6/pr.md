## Summary

```text
Settings screen
  History (replaces the details pane; steps stay)
    versions newest first: local date, reason, "You", "Restored version N"
    Preview restore -> Save restore   (appends a version; preview writes nothing)
  settings unreadable
    last good version + its age, Try again, browse-only history
    no good copy -> no substitute settings; followed projects need Approve
  stale save (settings changed elsewhere)
    writes nothing; different settings combine
    same setting -> "Which … setting should stay?" + new preview; stricter value applies meanwhile
  newer shipped template -> preview and Apply, keeping the owner's own values
docket settings history | restore | resolve | template-update   (changes owner only)
```

Tickets: docket-n0r.6
Design: docket-n0r.6 docket-q-2422d9f16ec74c4c 43a9dc16655659fe24adb2b835878edf04bd5c76343098a6f20e34f93644a674 A: History in the details pane
Visual change: docket-n0r.6/history-1600: History in the details pane
Visual change: docket-n0r.6/empty-1600: History before any version is saved
Visual change: docket-n0r.6/restore-1600: previewing a restore before saving it
Visual change: docket-n0r.6/unreadable-1600: unreadable settings show the last good version and its age
Visual change: docket-n0r.6/no-copy-1600: unreadable settings with no good copy
Visual change: docket-n0r.6/stale-1600: a save that met newer settings asks which value to keep
Visual change: docket-n0r.6/template-1600: previewing a newer template

**The template picture uses made-up data.** "Production 2" exists only in the scratch capture; no newer template ships and no real default changed. The flow is ready for when one does.

## Try it

Install, open Projects → a project's gear → History. Your saves are listed newest first with your reasons. Pick an older version → Preview restore → Save restore: a new version appears marked "Restored version N", and nothing older is removed.

## Evidence

- **Before:** History was a raw list (ISO times, "owner"); unreadable settings showed a parse error; a stale save had no merge.
- **After:** core and window settings tests (61 and 27), including `history_takes_the_details_pane_and_restore_appends_only_after_save`, `a_read_failure_during_save_keeps_edits_but_requires_a_new_preview`, and the stale and template tests, each failing first. Native checks on real scratch files: restore made version 4 from version 2; a stale save and the choice wrote nothing until the final save; the template preview wrote nothing until Apply. `verify-merge.py` agreed across Python, shell and Pi with no mismatches. The CLI refused `resolve` without `--owner`, and `template-update` against the shipped catalog. Captures from the real window with made-up data; `history` and `template` match the picked mockups pixel for pixel, and the others differ only where real wording or the shipped screen replaced the mockup's made-up counts. `scripts/gate.sh` passed at the pinned head.

Captured: d02f13f66a3dc0b55b537eb8b63d813c083ed621 7cebfe1d9654873dcb4598edc1714f686975754c

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Versions are only appended; a restore never removes one. A stale save writes nothing, and an overlap uses the stricter value until the owner chooses. With no readable settings, followed projects wait for Approve.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
