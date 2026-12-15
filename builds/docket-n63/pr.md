## Summary

First slice of design approval (docs/specs/design-approval.md): docket can now record a pictured design proposal and say whether you approved it. Nothing in the window changes yet, and nothing enforces it yet; later slices add the card, the launch gate and the pull request check.

```text
docket question new --kind design --ticket T --option A --option B \
    --design-options '{"A": {"Board": ["<pinned image url>", ...]}, "B": {...}}' [--supersedes <question>]

docket question show <id> --json      (design questions only gain three keys)
  design_approved   true only while your pick of a pictured option is the current answer
  proposal          64 hex: the hash of exactly what you were shown
  approved_option   the option you picked

approval is lost by: reopening, picking "Neither", a written answer, a replacement proposal
refused: agents answering; images not pinned to a commit; more than 16 images; options and
         pictures that do not match; a design stored anywhere but the shared store; broken or forked chains
```

Other question kinds read and write byte for byte as before, and the merge check is untouched (the external comparison still reports 0 discrepancies).

## Evidence

Nothing for you to try in the window: this slice is command line and records only.

- **Before:** `question new --kind design` is an unknown kind.
  **After:** nine end-to-end tests in temporary stores walk one proposal through not approved → approved (Blue) → reopened → Neither → replaced, each reading back the expected `design_approved`.
- The build found and closed one real hole while testing: an old tracked question file could have supplied a design answer. It is now rejected when read, with a regression test.
- `scripts/gate.sh` exits 0 at this head (596 Rust tests), which contains the current integration tip. `verify-merge`: 441 file sets, 136 command checks, 0 discrepancies.

**Not verified / know before merging:**
- An older docket cannot read a store that contains a design question: `question ls --json` fails outright. Nothing creates one until the later slices, and I will install this build and restart your window right after merging, before any design question exists.
- Image links are checked for shape only, not that the picture exists.

## Merge Danger

**Door:** two-way while no design question has been created; after the first one, every reader of the store must be this version or newer.

**Blast Radius:** small

A new question kind in the shared question store; one filter arm in the Answered tab so the new kind compiles.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
