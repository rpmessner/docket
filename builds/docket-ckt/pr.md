## Summary

Work approval slice 1: the one shared check that says which of the six required answers a ticket has. Nothing uses it yet, so nothing you see or run changes; slice 2 (refuse at the command) and slice 3 (the card) will both call it, which is what keeps them from disagreeing.

```text
docket_core::work_approval::check(&ticket) -> Verdict { answers, gaps }

  answers   the six parts found, in the spec's order:
            For you · Why now · Touches · Leaves alone · How to check · Risk or cost · Visual change
  gaps      each missing or wrong part, as a closed list whose text is the spec's exact wording

  counts as an answer   a real heading at the start of a line with text under it
  does not count        the same words inside a code block, a list item, or the Notes section;
                        an empty answer; answers out of order; "Visual change" that is not Yes or No;
                        Yes without the design label, or the label without Yes
```

## Evidence

Nothing to try: no command or screen calls it yet.

- **The case that started this:** the badge ticket that removed the colours (docket-av0) is parsed from the repo and reports every one of the six parts missing; the three example tickets in the spec, including a short chore, pass.
- Every row of the spec's refusal table is a test. The build's own review found and fixed one real hole: a heading nested inside a list was being counted as an answer.
- `scripts/gate.sh` exits 0 at this head.

**Not verified:**
- It reads ticket Markdown as docket writes it; unusual HTML or deeply nested blocks are not exhaustively covered.
- The spec still marks slice 2 as a visual change; the build kept that and added a sentence saying command-line wording counts as visible under the spec. I filed slice 2 as not needing a design pass; say if you want its wording shown to you first.

## Merge Danger

**Door:** two-way

**Blast Radius:** none

One new module in core with no callers.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
