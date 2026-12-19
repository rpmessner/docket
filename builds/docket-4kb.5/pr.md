## Summary

Tickets: docket-4kb.5

Design: docket-4kb.5 docket-q-7e5469e8c004fb86 1a31e4210478472a80311878e4b4788286e3e73e200754318efb2e49f12e6435 Idle chart, clearer

Visual change: docket-4kb.5/timeline-658: narrow Timeline: one card per open ticket with title, number, state, a coloured day strip under numbered days, a legend, and the idle time in words.

Visual change: docket-4kb.5/timeline-1198: the same in the wide split.

The Timeline is the same idle chart, made readable. You said "the board and timeline tabs could use a redesign"; this builds your pick, "Idle chart, clearer".

```diff
 Timeline (open tickets, longest idle first)
+  one card per ticket: title, number, state, and "11d idle" in words
+  a strip of days under numbered day headings that line up with it
+  a legend whose marks are the same as the cells: Created, Status since, Last note, Last commit, Idle
+  when the span is long, days are grouped to fit; wheel over the day numbers to zoom, drag to pan
```

What it shows is unchanged: open tickets and the dates docket already has. No history of events was added; you did not pick that.

## Try it

After this is installed: Tickets → Timeline. The longest-idle tickets are at the top, each with its strip and "Nd idle". Click a title to open the ticket.

## Evidence

Captured: fc0a46123a261ad082f3d2939200f7b954163b76 9c2884eb0f967606a151930a28f0d1b0bba02203

Offscreen renders of the whole window with thirty-three made-up open tickets.

| Change | Before | After |
| --- | --- | --- |
| docket-4kb.5/timeline-658 | ![before](https://github.com/rpmessner/docket/blob/1ac6cd26722300242118e9d7f99398067b145d5f/docket-4kb.5/timeline-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1ac6cd26722300242118e9d7f99398067b145d5f/docket-4kb.5/timeline-658/built-after.png?raw=true) |
| docket-4kb.5/timeline-1198 | ![before](https://github.com/rpmessner/docket/blob/1ac6cd26722300242118e9d7f99398067b145d5f/docket-4kb.5/timeline-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1ac6cd26722300242118e9d7f99398067b145d5f/docket-4kb.5/timeline-1198/built-after.png?raw=true) |

- Tests with thirty-three open tickets over two weeks: order is longest idle first; each strip's cells match the ticket's dates; the legend names every colour used; opening a ticket and Move to Backlog still work.
- `scripts/gate.sh` exited 0.

**Different from the picture you picked:** only the strips' cell edges, by 1 to 2 px: the mockup's "created" edge took layout space and pushed later cells along; the build draws it inside an even column. Text, order, legend and scale are the same.

**Not verified:** not tried in your real window.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

The Timeline tab.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
