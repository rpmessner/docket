# docket-1ph.10: picture of the failed-delivery tooltip

Captured: 516188591a10d8e2d68710660ac005a625e655b3 9a9f5143abc7401a875fa73a1376207e6084f7ed

Final HEAD `9a9f5143`; the final gate passed there. No product code changed this round.

## Merge

`origin/main` is `51618859`, which contains "Merge pull request #590". The merge (`9a9f5143`, required title) was clean. `git diff --stat HEAD^1 HEAD -- crates/docket-window` is empty, so the merge touches nothing under `crates/docket-window` and the other 14 crops from round 8 stay as they are (their `Captured:` pair was `e769b36a` / `8488665b`).

## The refused-send fixture

The stub `hc` only refused when the `send` arguments were exactly `send --json t42`. The real call is `send --json --if idle t42 …`, so every earlier fixture send fell through to exit 1, which `delivery.rs` classes as timed-out (an arbitrary nonzero exit is uncertain). That is why the earlier tooltip captures were timed-out sends.

New scenario `refused` in `.pi/delivery-capture.py` (the capture script is untracked, in the build worktree): same Atlas data and window, but a stub `hc send --json …` exits 10 with `terminal status changed`, which Herdr treats as a refusal before the paste (`herdr.rs` `Refused`). The undelivered answer count is 1 in both widths, and `docket ui state` reports "Answer “Keep the CSV export in this release?” not delivered to Atlas coordinator (t42). Choose Resend in Questions." on the control surface, so the send really was refused, not timed-out. Other scenarios are unchanged.

## New captures

Before is a separate build of `51618859` (main); After is `9a9f5143`. Crops use the same bounds as the existing tooltip crops (429x163+652+8 and 441x163+100+8). Files in `evidence/`, added to the manifest as `extra` on the existing `tooltip-1198-dark` and `tooltip-658-light` rows (not new changes):

- `before-tooltip-refused-1198-dark.png`, `after-tooltip-refused-1198-dark.png`
- `before-tooltip-refused-658-light.png`, `after-tooltip-refused-658-light.png`

Before shows the coordinator line only ("Coordinator: Atlas coordinator · t42 (role=coordinator)"). After keeps that line and adds "1 answer was not delivered. Choose Resend on the Review desk." That matches the owner's picked tooltip at both widths. Raw captures are in `.pi/r9/`.

## Gate

`cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.10 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `gates feat/docket-1ph.10-failed-delivery: ok`, exit 0, at `9a9f5143`.

## For the PR

The mixed-case rule (timed-out plus refused answers on the tab and footer): main's counted sentence for several answers covers both; the picked sentence appears only when no answer is timed-out.

## Review notes

- **Standards / Spec / Risk:** nothing in the repo changed this round except the merge; the fixture change is in an untracked capture script. The earlier-round reviews stand.
- **Unverified:** live Herdr delivery; keyboard and screen-reader behaviour.

## Try it

Native fixture only. To replay the refused tooltip: `python3 .pi/delivery-capture.py .pi/r9/docket-after .pi/delivery-pointer .pi/r9/try-refused 1198 dark refused` from the build worktree, then open `.pi/r9/try-refused/tooltip.png`.
