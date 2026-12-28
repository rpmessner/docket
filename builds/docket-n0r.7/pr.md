## Summary

```text
Ticket page (projects that follow settings)
  Ticket rules card: project value vs this ticket's value, Stricter/Looser, "Set by you"
  Change rules -> Review ticket rule change -> Save ticket rule
docket ticket-rules show|set|clear <ticket>
  agents may tighten; loosening and clearing are owner only
  record: <data>/docket/settings/projects/<project>/ticket-rules/   (guarded, not in ticket Markdown)
merge judge
  build's saved rules vs current project rules, then an owner exception for that ticket
  one-way changes and protected folders still need Approve
  merge card and `docket pull show` name a deciding exception; JSON reason stays settings_allowed
```

Tickets: docket-n0r.7
Design: docket-n0r.7 docket-q-c058a0b11b40a254 40bbc29453f866440435154e3b90ccea796ffb1d042810aa6379bc6662f8c2fc A: rules inline on the ticket page
Visual change: docket-n0r.7/none-1600: Ticket rules card with no exceptions
Visual change: docket-n0r.7/stricter-1600: a stricter ticket rule
Visual change: docket-n0r.7/looser-1600: a looser ticket rule set by the owner
Visual change: docket-n0r.7/both-1600: one stricter and one looser rule
Visual change: docket-n0r.7/save-preview-800: reviewing a looser change before saving, narrow dark window
Visual change: docket-n0r.7/merge-answer-1600: the merge answer names the ticket exception

The owner can loosen or tighten one ticket's rules without changing the project's. An exception applies to that ticket's running build too, only when its head, evidence and changes qualify.

## Try it

`VERIFY_SAVE=1 python3 /var/tmp/docket-n0r.7-ticket-rules/capture.py save-preview merge-answer` seeds a scratch project and a made-up pull, saves a looser Approve through the window, and prints `UI save verified via CLI` and the `CLI explanation` naming the exception. Your own settings aren't touched.

## Evidence

Captured: 02e88714d4faddf3f32f05234f6a55849075099d 23b63147dc86d5731c32d7cbf66b22254b0e5f88

- **Before:** no ticket rules; the merge answer used project rules only.
- **After:** `only_the_owner_can_make_approve_looser`, `owner_approve_exception_applies_to_a_running_build_and_agent_review_is_stricter`, `merge_names_the_ticket_exception_and_keeps_protected_changes_waiting`, `ticket_rules_set_show_and_clear_are_scoped_to_one_ticket`, `card_shows_none_stricter_looser_and_both_in_the_settings_words`, `stale_preview_cannot_overwrite_a_saved_exception`, `agents_cannot_clear_a_ticket_exception` (each failed first). The followed-settings guard probe found no mismatches through Python, shell and Pi. Captures from the real window in a private headless compositor with made-up data; the cards match the picked mockups pixel for pixel apart from the Building spinner frame, and the merge answer's fixture has one real document link. `scripts/gate.sh` and the verify-merge suite passed at the pinned head.


## Merge Danger

**Door:** two-way

**Blast Radius:** medium

It changes the merge judge. An owner exception can only loosen Approve for one ticket. One-way changes and protected folders still wait, and agents can only tighten. The guard already covers the new folder and both commands that change it. Exceptions don't sync to other machines yet.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
