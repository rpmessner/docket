## Summary

Tickets: docket-xg4.14
Design: docket-xg4.14 docket-q-05a05fac36f20bec 12dc67f7765ba3a4f7ab52805e3d37d9012891bf5c6e956185e3363b5ee8847e Header note
Visual change: docket-xg4.14/1198-dark: the Approve and Send back explanation sits as one muted line under the waiting count and Refresh, above the cards; 1198 dark.
Visual change: docket-xg4.14/1198-light: the same at 1198 light.
Visual change: docket-xg4.14/658-dark: the same at 658 dark.
Visual change: docket-xg4.14/658-light: the same at 658 light.

```diff
 Pull requests
   2 waiting · read 0s ago                       [Refresh]
+  Approve records your assent in docket; Send back asks the coordinator for a fix. Neither merges or changes the pull request.
   [card #42]
-  Approve records your assent …   (floated under the last on-target card)
   [card #41]
```

## Evidence

Captured: 20a275bb2f500a0759ac8e7eacf4417d186e349e 1399422bae36f031e49d6cb9998a8ef3c29203ea

Made-up data (harbor), 658 and 1198, dark and light.

- New real-render window tests in `input_tests/pull_buttons/header_note.rs` place the note under the header and above the first card.
- `decision_places_survive_reload_and_hidden_panes` now scrolls to Approve in its 480px viewport, because the note moves the card down.
- Full gate recorded with closeout at the head.

## Merge Danger

**Door:** two-way

**Blast Radius:** Pull requests

Layout only; the wording is unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
