# Time and fix round on Home cards

**A · On the status line.** Under the title, read `Fix round 3 · 4 h` or `Building · 2 min`. A new build has no fix-round label.

**B · In a corner badge.** Keep `Fixing` or `Building` under the title. Scan the upper-right badges for `Round 3 · 4 h` or `2 min`. The badge is not a button.

**Pick A.** Stage, round and time read together, and the title stays the strongest text. B makes times easier to spot down the right edge, but separates them from the stage they describe. Its badge can also look like a control. On narrow cards both options drop the ticket number before the stage, time or round.

| Change | Current main | A | B |
| --- | --- | --- | --- |
| `docket-boo.10/wide` — Compare a new build, a four-hour third round and a running build with no record. | [Wide](design/before-wide.png) | [Wide](design/A-wide.png) | [Wide](design/B-wide.png) |
| `docket-boo.10/narrow` — Open the review desk to narrow the Building cards without resizing the window. | [Narrow cards](design/before-narrow.png) | [Narrow cards](design/A-narrow.png) | [Narrow cards](design/B-narrow.png) |

All six pictures are 1600 × 1000 in the same dark theme and release profile. Before is main at `5ba95034` (#680); it already prints raw time and round facts. All cards come from the same fictional Harbor data in private Sway, with an isolated Herdr fixture and a stub forge.

| Ticket check | What the prototype shows |
| --- | --- |
| Use build records; leave unknown facts out. | The recorded stage times produce `2 min` and `4 h`; the ramp’s record supplies round 3. The gauge has no record and shows just `Building`. A separate replay with a record missing both fields looked the same. |
| Restart the time on a new stage or round. | In a separate replay, a new design-stage entry showed `Designing · 31 s`. A new fix round with a fresh stage entry showed `Fix round 4 · 1 min` instead of `4 h`. |
| Give up the ticket number first. | Wide cards show `harbor-12` and `harbor-27`. In A and B’s narrow pictures both numbers are gone while the titles, time and round remain. The gauge has no added facts and keeps its number. |

The prototype only changes Home card rendering. The build still needs to verify the command, live refresh and the number’s hover and copy behavior.
