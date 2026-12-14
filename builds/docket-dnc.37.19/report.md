# Decisions tabs: choose A, B or C

**I recommend C if you can spare 20 px of pane height.** At 300 px you can see all five counts and click any tab directly. To keep 13 px labels, I put counts below them at every width. If the row must stay 48 px tall, pick B.

Compare 300 px first, then 489 against 491. Each group shows A (scroll), B (More), C (short labels) in that order. The fixture shows 12 questions, 3 owner steps, 4 pull requests, 2 Go and 56 answered. It prints 12 literally to stress the badge; the app normally caps it at 9+.

### 300 px

![A 300](cand-a-300.png)

![B 300](cand-b-300.png)

![C 300](cand-c-300.png)

### 420 px

![A 420](cand-a-420.png)

![B 420](cand-b-420.png)

![C 420](cand-c-420.png)

### 489 px

![A 489](cand-a-489.png)

![B 489](cand-b-489.png)

![C 489](cand-c-489.png)

### 491 px

![A 491](cand-a-491.png)

![B 491](cand-b-491.png)

![C 491](cand-c-491.png)

### 658 px

![A 658](cand-a-658.png)

![B 658](cand-b-658.png)

![C 658](cand-c-658.png)

## UX critique

**A · Major: hidden work and weak scroll cue.** At 300 the fade cuts Pull requests before its badge. At 420 only a faint A hints at Answered. At 489 and 491 you can see Answered but not its full count. With Answered active, all 12 questions disappear. Full tabs have generous 31 px tall pointer targets, but a clipped fragment does not. Add a clickable edge arrow with a pending count and snap to whole tabs if choosing A.

![A with Answered selected](cand-a-last.png)

**B · Major: the total hides which items need you.** More 62 is easy to find, but 56 are history. At 420, More 58 conceals just two Go items among those 56. Keep the total and add a distinct pending indicator when hidden owner work exists. The menu makes each count clear in one extra click. Its full-width rows and More are about 31 px tall. The active tab stays visible, though selecting Answered at 300 displaces both leading tabs.

![B with More open](cand-b-open.png)

![B with Answered selected](cand-b-last.png)

**C · Minor: shorter names and a taller row.** Steps loses the ownership cue. Keep “Your steps” in the panel heading. The row costs 20 px even at 658, but no count can disappear behind overflow. The smallest target, Go, is about 39 × 50 px. Keep the label and badge clickable as one target (Fitts’s law), including when the count is zero.

All three pass for selected-state visibility: the blue underline identifies Questions without relying on text color alone. Fully shown controls exceed the 24 px desktop pointer minimum. No size jump is visible in the 489/491 pairs.

## Stage 1 checks

- Standards: against `5aa1ac3`, only the supplied ticket is committed (`a823062`). No protected changes. The throwaway debug contact sheet remains uncommitted in `crates/docket-window/src/view/panes.rs`. It uses the real GPUI tab, dot, group and theme, the repo switcher’s horizontal scroll pattern and a local More menu. I found no reusable menu.
- Spec: inspected 15 native `ui shot` crops at the requested widths and three extra states. These are fixed-width instances, not a divider drag. Menu-open and last-active examples are seeded states. No interaction or keyboard verification yet. The prototype uses fixed fixture widths, not production text measurement.
- `cargo build --locked -p docket-cli`, `git diff --check` and `docket check` passed. Existing warning: stale Go mark on closed `docket-b1n`. Both scratch windows closed; no remaining docket PID uses the scratch runtime.

Ready for the owner’s pick. The production fix, spec, drag regression test and gate wait for stage 2.
