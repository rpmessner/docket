## Summary

Tickets: docket-ocg
Design: Specified: the owner described the look

Visual change: docket-ocg/far-pull-1198-dark: far pull request card shows Open on GitHub ↗ in its header
Visual change: docket-ocg/far-pull-1198-light: far pull request card shows Open on GitHub ↗ in its header
Visual change: docket-ocg/far-pull-658-dark: far pull request card shows Open on GitHub ↗ in its header
Visual change: docket-ocg/far-pull-658-light: far pull request card shows Open on GitHub ↗ in its header

> all I really need is a link to it

This is the replacement for the parked signed far approval (docket-sh3). A pull request card from another machine, such as work_mac's seen from the desktop, now has the same "Open on GitHub ↗" link as local cards. It opens the pull request in the browser, where it can be reviewed and merged from any machine.

```diff
 Shell::github_link(t, id, url, cx)        # extracted from the local reader's link
   pull_link (local reader toolbar)        -> github_link("host-pull", …)   unchanged
+  read_only_pull (far card header, right) -> github_link("far-host-pull-<url>", …)
```

It uses the same label, style and opener as the local link. A far card has no reader toolbar, so the link sits at the right of the card header. The remote snapshot already carried the URL, so there's no wire change.

## Evidence

Captured: 5cf1ebd33cd9c206b39aa89dd656e4e6031d1427 0edb2bca98d873e054a5b8abe4dc6fcba0bcd75a

- `far_pull_card_opens_github` failed before the change and passes after. A far card at 658 and 1198 shows the link, and pressing it opens `https://github.com/demo/alpha/pull/42` through the existing opener seam.
- Whole-window captures with made-up data are embedded below.
- The full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** far cards

Local cards, the Approve flow and the parked signed far-approval code are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
