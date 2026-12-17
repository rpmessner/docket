## Summary

Tickets: docket-tzs

Design: None: nothing a user sees changes.

Follow-up to pull request 303, which merged before this commit reached it: the spec still says skills updates remain separate. This adds the paired skills and dotfiles updates you decided in docket-q-a1219f68ee32ddfe. It also records your answer on docket-iim (docket-q-64921f1ae64ea5c5): a running window no longer relaunches by itself; it shows an update indicator and relaunches only when you click it, like Chrome and Firefox. The indicator's look comes later, from pictures on docket-iim.

The spec covers how a new Mac or Linux box gets docket: one route from a fresh machine to a working window, CLI, Herdr link and (where it coordinates) the launcher, and how the pieces stay compatible afterwards. Nothing is built from it yet.

```text
docs/specs/bootstrap.md
  roles        project home (desktop) | viewer (my_mac) | Mac checks (work_mac)
  setup        README -> one script in the checkout (dotfiles task calls it)
               checks tools by role; never sets up credentials
  pairing      viewer -> home first; home -> viewer only if you allow it
  updates      other machines poll the desktop's install receipt and build that SHA in the background;
               a running window shows an update indicator and relaunches only on your click; a closed one updates on disk
               work_mac enrolled once by the owner; failures report back; far tab shows both versions
  paired       each docket revision declares the skills and dotfiles revisions it was tested with, per role;
               the whole set is checked before switching, the old set kept on failure; nothing else follows
               work_mac uses owner-reviewed fork versions, waits "for fork" until they exist; no shell/config relinking
  removal      removes only what the script installed; unpairing is separate
```

The owner answered all eight choices yes (docket-q-3569b000cf910f25), including automatic updates, and the four on paired skills and dotfiles updates (docket-q-a1219f68ee32ddfe); the spec records them as decided.

## Evidence

- Covers every point the ticket lists (source, entry point, dependencies, pairing, updates, personal versus work machines, removal), with the one-home rule, work_mac rules (docket-e7x) and the far setups in docket-jm4 and docket-hp6.
- Spec only: one new file, `docs/specs/bootstrap.md`; no scripts, config or other repos changed.
- Not tried: the owner's dry run on my_mac from the README alone, which is the check once this is built.

## Merge Danger

**Door:** two-way

**Blast Radius:** docs

🤖 Generated with [Claude Code](https://claude.com/claude-code)
