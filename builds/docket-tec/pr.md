## Summary

The window shows this machine only. The machine tabs, the + (Add machine) button, the Pairing button and sheet, and "Pair windows" on pull request cards are gone, and `docket ui --machine` is no longer accepted. In their place, the top bar's **Needs you** button keeps the count and still opens decisions across all local projects. The remote code underneath stays for now; deleting it is the next ticket.

```diff
 top bar
-  [Local 3+] [workshop] [tablet] [+] [Pairing]      All projects · fixture · Projects
+  [Needs you 3+]                                    All projects · fixture · Projects
 pull request card
-  … Pair windows
 docket ui
-  [--machine <name> | --swipe-log]
+  [--swipe-log]
 window start
-  saved tab = another machine → open its remote view
+  saved tab = another machine → open Local Home
```

Tickets: docket-tec
Design: Specified: the owner described the look
Visual change: docket-tec/local-window: the machine tabs and Pairing button leave the top bar; Needs you keeps the count

## Try it

Open docket. The top bar starts with **Needs you** and its count, with no machine tabs or Pairing button. Click it when it shows a number: decisions from every local project open. `docket ui --help` lists `--swipe-log` but no `--machine`.

## Evidence

Captured: cb4a6a98986de5db81d72a12403c184068318dc3 736b2350093071020f5c495df2ef75d2b8067d81

Made-up fixture, same data, normal desktop build, 972 × 595. Only the top bar changes. The "Issue chat unavailable" notice comes from the fixture and shows in both.

| Change | Before | After |
| --- | --- | --- |
| docket-tec/local-window | ![before](https://github.com/rpmessner/docket/blob/dca19ed46049c0d47473a1ffc895ca486cecd032/docket-tec/local-window/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/dca19ed46049c0d47473a1ffc895ca486cecd032/docket-tec/local-window/build-after.png?raw=true) |

At 1642 × 685, before ![before](https://github.com/rpmessner/docket/blob/dca19ed46049c0d47473a1ffc895ca486cecd032/docket-tec/extras/build-before-1642.png?raw=true)
and after ![after](https://github.com/rpmessner/docket/blob/dca19ed46049c0d47473a1ffc895ca486cecd032/docket-tec/extras/build-after-1642.png?raw=true)

- A window last left on the `workshop` tab opened that machine's remote view on main and opens Local Home on this branch.
- Window and CLI tests on Rust 1.101.0 pass after merging main: the local count, answering questions, resolving steps, approving pulls, no pairing actions, and CLI help. Desktop and no-desktop builds, doctests, `docket check`, lint floor, text guard and Python checks pass.
- After merging main cb4a6a98, the pictures were retaken and match the earlier ones byte for byte. The warnings-denied no-desktop build fails only on main's `unused_qualifications` at `connect/ledger.rs:140`, from the #689 merge; PR #698 fixes that on main.
- Clippy stops at main's same eight Rust 1.101 findings (docket-cc1). `cargo deny` fails only on main's new RUSTSEC-2026-0740 and -0741 (docket-pec). The only failing workspace test is main's known `owner_unfixable_picture_offers_send_back`.

## Merge Danger

**Door:** two-way. Git keeps the code, and the remote plumbing is still there.

**Blast Radius:** small. The top bar, pull request cards and `docket ui` flags. Read-only views of other machines' tickets go away.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
