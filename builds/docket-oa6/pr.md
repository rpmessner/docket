## Summary

Tickets: docket-oa6
Design: docket-oa6 docket-q-fd46f3296309ff57 e1115c450d184374cb2a591f527035e2f0fae134da28ba852104b3342782861a Inline, all actions visible
Visual change: docket-oa6/narrow-rest: Your steps at 658 wide; a step with structured instructions shows its action count, warning, picture and machine label at rest.
Visual change: docket-oa6/narrow-open: opened at 658 wide, every action is listed with its command, Copy and Expect line.
Visual change: docket-oa6/wide-rest: the same at rest in the split window (1198 wide).
Visual change: docket-oa6/wide-open: the same opened in the split window.

Agents can write a step as ordered actions, each with its own command and what you should see, instead of one paragraph. The card expands in place.

```text
docket step create 'Verify the Coast album export' --ticket app-5 \
  --note 'Run in the demo folder.' --warning 'Preview replaces the demo thumbnails.' \
  --action 'Find the demo album'  --run 'album list --demo'  --expect 'Coast · 12 photos' \
  --action 'Check the originals'  --run 'album check coast'  --expect '12 ready, 0 missing' \
  --image <pinned image url> --report 'Add the export total to your result.' --machine work_mac \
  --then 'I will compare the totals before publishing.'

refused, with a message the agent can fix its call from, and nothing written:
  a command with no expected result · a --run or --expect before any --action · an image link not pinned to a commit

card   "N actions" opens the step in place: numbered actions, each command with its own Copy, an Expect line,
       the warning, pictures in the same slideshow as pull requests, an "On <machine>" label.
       Copy copies one command; it never runs anything or marks anything done. Done finishes the whole step.
```

Existing steps read and display exactly as before (old records round-trip byte for byte). It is drawn in the current look; the Herdr look will restyle it with the rest of the window.

## Try it

After this is merged and installed, I will file a real multi-action step the next time I need you to do something on a machine, so you see it with real content. Until then the captures below are the evidence (made-up steps, rendered offscreen).

## Evidence

Captured: 7e7fbd33e84bcff310ca1537250123953204649d 3a745cf48ba9922caf2ba59d542b3992a85914c5 (the Your steps code is unchanged since; the head is now 1d38652 after merging the current branch and the Mac test fixes) (offscreen renders, made-up steps).

| Change | Before | After |
| --- | --- | --- |
| docket-oa6/narrow-rest | ![before](https://github.com/rpmessner/docket/blob/687953130a983170be9f0c6eee193e7fdffab952/docket-oa6/narrow-rest/inline-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/687953130a983170be9f0c6eee193e7fdffab952/docket-oa6/narrow-rest/inline-after.png?raw=true) |
| docket-oa6/narrow-open | ![before](https://github.com/rpmessner/docket/blob/687953130a983170be9f0c6eee193e7fdffab952/docket-oa6/narrow-open/inline-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/687953130a983170be9f0c6eee193e7fdffab952/docket-oa6/narrow-open/inline-after.png?raw=true) |
| docket-oa6/wide-rest | ![before](https://github.com/rpmessner/docket/blob/687953130a983170be9f0c6eee193e7fdffab952/docket-oa6/wide-rest/inline-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/687953130a983170be9f0c6eee193e7fdffab952/docket-oa6/wide-rest/inline-after.png?raw=true) |
| docket-oa6/wide-open | ![before](https://github.com/rpmessner/docket/blob/687953130a983170be9f0c6eee193e7fdffab952/docket-oa6/wide-open/inline-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/687953130a983170be9f0c6eee193e7fdffab952/docket-oa6/wide-open/inline-after.png?raw=true) |

- Rendered tests with real clicks at both widths: open, collapse, each of the five Copy buttons puts exactly its command on the clipboard and changes no record, Cannot do and cancel, Add result, Done.
- Command-line tests were written first and failed: order, grouping, each refusal with its guidance, no partial record on refusal.
- `scripts/gate.sh` exits 0 at this head, which contains the current integration tip.

**Not verified:**
- Fetching a real picture over the network (tests use a generated chart).
- `--machine` is only a label: it does not send the step anywhere.
- A step written with the new fields needs this version to read it: the command line and the window are installed together.

## Merge Danger

**Door:** two-way until an agent files the first rich step; after that, readers must be this version or newer.

**Blast Radius:** small

The Your steps tab and `docket step create`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
