## Summary

Docket gets about 35,000 lines smaller. This deletes the code that read other machines' tickets, paired windows and checked signed approvals between machines: the window's machine readers and pairing courier, `docket-core`'s remote and signed approval modules, their CLI commands, and their tests. Nothing you see changes. docket-tec (#696) already removed the tabs and the Pairing button.

```diff
 crates/docket-window/src/
-├── machines*        # other machines' tickets, transport
-├── pairing*         # pairing sheet and courier
 crates/docket-core/src/
-├── remote*          # remote snapshots and coordinators
-├── pull/signed*     # signed v2 approvals
 crates/docket-cli
-   docket remote …, docket pull pair / unpair, ui --machine
 kept
   Needs you count (this machine), Herdr routing, enrolled updates,
   Start repo coordinator + chat (coordinator-start --pair), agy coordinator launch (#702)
   ordinary Approve and the merge guard's exact-commit check
```

Old signed (v2) approval files stay on disk and never count as an approval or block one. A normal Approve for the same head still saves and counts. If the usual file already holds an old v2 record, the new approval goes into `<head>.local.json` beside it. The skills coordinator confirmed nothing in skills calls the removed commands. The README and skill text no longer mention other machines or pairing.

Tickets: docket-v33

## Try it

Open docket as usual. The top bar shows **Needs you** with its count, and clicking it opens decisions from every project. Approve a pull request as before. `docket remote snapshot`, `docket pull pair` and `docket pull unpair` now answer `unknown_command`.

## Evidence

- At head 516dcad0 on Rust 1.101.0, these pass with a private empty data folder:
  - formatting, clippy with warnings denied, and the no-desktop build;
  - `cargo deny --locked check`, lint floor, text guard, the script and Mac tests, `docket check`, and `git diff --check`.
- The workspace tests pass apart from main's known `owner_unfixable_picture_offers_send_back`, which docket-4u1 is fixing. The other 1,140 window tests pass.
- Tests that pass at the final head:
  - an old v2 receipt beside a v1 approval for the same head leaves the pull approved, and a v2 receipt alone leaves it unapproved;
  - the exact-head Approve tests in the CLI and window;
  - the linked-merge model;
  - agy coordinator routing;
  - the top bar.
- A scratch window on made-up data showed **Needs you 1**. `ui state` listed the one approval.
- **Not verified:** the cross-guard merge harness in `.agents/skills/verify-merge`. Only its four unit tests ran.

## Merge Danger

**Door:** two-way in code, since Git keeps it. Saved pairing files are left alone.

**Blast Radius:** medium. It's a large deletion across the window, core and CLI, and it touches how approval receipts are read.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
