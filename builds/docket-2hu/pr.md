## Summary

Tickets: docket-2hu
Design: None: nothing a user sees changes.

The footer's Set build limit menu stayed open when you clicked anywhere else; only another click on its own trigger closed it. It now behaves like the Check-ins menu beside it:

```diff
 footer menu open (Check-ins or Set build limit, local or remote machine)
   press inside the menu (+, -, a value)     -> stays open
+  press the other footer menu's trigger     -> switches menus in one click
+  press anywhere else                       -> closes; the press is swallowed (the card behind is not acted on)
+  Escape                                    -> closes; focus returns to the menu's trigger
```

Check-ins keeps its existing behaviour: its mutual-exclusion test is unchanged from the integration tip.

## Evidence

Window tests, failing before and passing now:
- `build_limit_outside_click_closes_without_acting_on_the_card_behind`, plus the Check-ins counterpart.
- `far_build_limit_outside_press_closes_the_remote_menu`: no limit request is sent.
- `build_limit_escape_closes_the_menu` and `build_limit_escape_returns_focus_to_its_trigger`.
- `build_limit_inside_plus_stays_open_and_changes_value`, `build_limit_trigger_press_closes_its_own_menu_once`.
- `checkins_trigger_press_switches_from_open_build_limit_in_one_click`. The existing Check-ins test covers the reverse switch unchanged.

`cargo test -p docket-window -- footer_menus checkins menu machines`: 108 passed. The full gate is recorded with closeout at 221a76b0.

## Merge Danger

**Door:** two-way

**Blast Radius:** footer menus

A press outside an open footer menu is now consumed to close it, so the first click after opening a menu never reaches what's under it. Check-ins already worked this way.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
