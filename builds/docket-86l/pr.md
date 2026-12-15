## Summary

A spec, no code: how docket records that you approved a design, how that gates dispatch, and how a design pull request without captures is refused. Written from your four answers today. Nothing in the window or CLI changes with this pull request.

```text
docs/specs/design-approval.md

which tickets        ticket label "design", set at filing; marked tickets only          docket-q-2c85ae0b49d79ae0
                     accepted risk, written down: an unmarked change to the look is not caught mechanically
design approval      a ticket question of kind "design": options, each with named changes and their images
                     you pick a pictured option; that pick is the approval, no second Accept      docket-q-2480f20d3e3b24cc
                     "Neither", a text answer or a changed proposal never counts; a changed proposal is a new question
dispatch             a marked ticket with Go but no pick is not picked up:
                     docket ready --go --json  ->  "pickup":"needs_design","why":"missing|incomplete|pending|not_approved"
pull request card    for a marked ticket the body must name the design answer, state each visual change in the
                     Summary (not under "Not verified") and show a before/after pair per change;
                     otherwise the card lists what is missing and Approve is unavailable          docket-q-5903725c0b2f9a77
images               the repo's pr-assets branch, pinned by commit (coordinator decision, existing practice)
launcher contract    what the skills launcher and closeout read (for skills ticket sk-77y)
```

It ends with six build slices; the visible ones each start with their own design pass.

## Evidence

Nothing to try: documentation only.

- Replayed against today's case in the spec's opening: pull request 158 showed badge captures while its colour sweep was named only under "Not verified"; under these rules its card would have listed the missing before/after pairs and refused Approve.
- Links, the three question ids and the launcher example were checked; `scripts/gate.sh` exits 0.

**Not verified:**
- Nothing is enforced until the slices are built. Until then the rule is held by the coordinator and the skills-side refusal (sk-77y).
- Where proposal images live for a private or watch-only repo without a pr-assets branch is left open for a later slice.
- The card can check that captures exist and belong to the approved proposal; it cannot prove a screenshot covers everything a diff changed.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

One new spec file and a link to it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
