# docket-ynu — phone inbox spec round

## Changed

- `docs/specs/phone-inbox.md`: draft contract for the owner queue, question and step actions, exact-head Approve, and the owner-only input boundary.
- `docs/specs/phone-inbox.design.md`: current transitions from source, proposed checked statechart, two flows, and text captures of the terminal states. No product code, desktop or Herdr changes, rollout, or owner records written.
- Commit `9aff0b625e7b4588471778b0e95c07f8f1f82820` on `feat/docket-ynu-phone-inbox-spec`, based on synced integration tip `793ad20291e89ba9098e58b966c2a83f140f1ef5`.

## Evidence

- Desktop OSC probe: I started scratch terminal `t3b2`, emitted `OSC 7501;state=<state>:app=docket-inbox` with ST termination, and read back `idle → blocked → working → idle → error → idle` in `hc get`, each with `reported: true` and app `docket-inbox`. Kill finished the terminal and cleared status. This proves local core recognition, not phone placement or notifications.
- `statechart` ran on the scratch model linked in the pack: 212 states, 1,378 steps, no broken rules. It checks owner gating, confirmation before save, at-most-once settlement, same head at validation, and incomplete reads never reporting idle. It does not validate deployment permissions or live GitHub races.
- Spec/pack links and fences checked; `git diff --check 793ad202...HEAD` passed. Main-checkout `docket check` returned `valid: true`, no errors, and unrelated backlog/claim warnings; the commit hook also passed.

## Review findings

- **Standards:** Ready for spec review. Compared the requested base `c314d2df61865feccc134c2da6867d15e3f8397c` and separated the incoming integration changes from this commit's two Markdown files. Explicit interaction states, named guards, effects, and source citations. No implementation or lint-policy changes to review. Corrected the sample queue count to include its desktop-only design row. Text-capture critique only; rendered phone layout is not verified.
- **Spec:** Ready for owner review, not implementation. The cold builder read left the two owner decisions below. Clarified that the window can skip a live PR fetch for an unmarked pull; the phone must not. The new UI must recheck current inputs and must never turn approval at A into approval at B. The existing verdict and merge pin still decide whether a merge may run. No new writer, push API or desktop change.
- **Risk:** No runtime change from this commit. Local OSC handling was exercised, and current Docket write/lock boundaries were checked in source. The proposed authorization boundary is unproved; SSH login is not per-keystroke proof, and the current shared setup must not enable phone writes. GitHub can advance after the final read; only the old head can be recorded, and the existing verdict and merge pin still control the new head. The model does not prove system isolation or implementation behavior. Before any rollout, run the scratch permission and head-movement tests in the spec.

## Remaining owner checks

1. The numbered question round is with the coordinator. Both decisions remain pending: require a demonstrated owner-exclusive input/write environment (recommended), and keep pictured design questions listed but desktop-only (recommended). No phone writes in an unproved environment. Owner spec approval, then any implementation ticket and pictured design approval, come later.
2. **Phone-only notification check for the coordinator to file as an owner step:** with the app connected over the owner's SSH, have the operator run a fresh labelled disposable OSC terminal (no Docket data or writes). While the app is open, emit idle then blocked and note Inbox placement and any banner. Reset to idle, put the app in the background or lock the phone, and have the operator emit blocked again. Record phone platform, app version, whether anything appeared before reopening, and whether the terminal is in Needs you after reopening. Then stop the probe. No push or background behavior is promised either way. No preview or walkthrough applies to this docs-only round.

## Final gate

From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-ynu --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Recorded command list (in order): `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. Gate output: `check_gate docket-ynu: ok`; `gates feat/docket-ynu-phone-inbox-spec: ok`. Exit 0. `builds/docket-ynu/gates.json` records passing HEAD `9aff0b625e7b4588471778b0e95c07f8f1f82820` and base `793ad20291e89ba9098e58b966c2a83f140f1ef5`.

Scratch terminals for coordinator removal: `t3b2` (OSC probe, killed), `t3bj` (gate, exited 0). No scratch window or agent session started.
