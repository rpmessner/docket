## Summary

A project that follows settings now merges by its approval setting. No project follows settings yet: moving a project over is docket-n0r.10, so nothing merges differently today.

```text
docket pull show URL
  owner's Approve at the pinned head        -> owner_approved   (always wins)
  project has no follows marker             -> today's answer, unchanged
  marker, no rule copy for the build        -> missing (waits)
  marker + rule copy: stricter(copy, current settings)
    always  -> waits
    risky   -> merges unless: new dependency, named folder, one-way, visual ticket, size over limit, or any of those unknown
    never   -> merges unless: one-way change or protected folder
    and gate + review pass at the pinned head -> settings_allowed (approved, approved_at null)
```

`pull show --json` keeps the same six keys the merge guards check; why it merged or waits appears in the plain `pull show` text. The dotfiles guard and pi house-guard already accept `settings_allowed`.

Also fixes docket-tjf: #607 broke `cargo build -p docket-cli --no-default-features`. The interaction-log helpers move to a module that builds without the window, and `scripts/gate.sh` gains that build (owner-approved in docket-q-7d292952c9947a20).

```diff
 crates/docket-platform/src/
-  desktop.rs: journal_options, journal_dir, state_home   (window only)
+  journal_open.rs: the same three                         (client)
 scripts/gate.sh
+  no-desktop: cargo build --locked -p docket-cli --no-default-features
```

Tickets: docket-n0r.3 docket-tjf

## Evidence

Nothing to try yet: no real project follows settings until docket-n0r.10. On a scratch project the test below runs the real binary end to end.

- `crates/docket-cli/tests/receipt.rs::a_followed_project_merges_by_its_settings_with_the_same_six_keys`: no marker gives `missing`; with the marker and `approve=never` it gives `settings_allowed`, approved, with the usual six keys; saving `approve=always` gives `missing` again.
- Owner wins: `the_owners_approve_at_the_pinned_head_wins_over_a_settings_wait`, `an_owner_approve_for_an_older_head_does_not_turn_a_settings_wait_into_approved`.
- The verdict tables for always, risky and never; property tests that the stricter of two rule sets is never looser than either.
- verify-merge runs followed cases through the dotfiles guard, its shell wrapper and pi house-guard: 79 receipt, 5 carry and 7 followed cases, 0 mismatches; `settings_allowed: exact`. A pinned merge is allowed only at the head settings approved; another pin, `--auto` or a bare merge are refused.
- `cargo build --locked -p docket-cli --no-default-features` passes (it failed on main).

Known: with "Pull requests over 800 lines" ticked, a risky project waits on every pull request, because docket can't read the size yet (docket-n0r.11).

## Merge Danger

**Door:** two-way

Nothing follows settings until docket-n0r.10 writes a project's marker, so merges behave as today after this lands.

**Blast Radius:** merge-approval

🤖 Generated with [Claude Code](https://claude.com/claude-code)
