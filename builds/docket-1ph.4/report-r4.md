# docket-1ph.4 — Captures at the merged publish head

Reviewed the `crates/docket-platform/Cargo.toml` resolution in `3131ee0c` against both parents. The merged `rustix` feature list is their union (`event`, `fs`, `net`, `process`, `termios`), preserving raw terminal support and main’s networking support. No correction was needed.

## Evidence

`cargo build -p docket-cli --no-default-features --locked` and the private Foot/Sway capture both exited 0 at `3131ee0cbbb5c75ce7697ee452767cc809a261f9`. Same fictional records, 40×36 dark and 60×36 light, same crops and shared-states collage. `magick compare -metric AE OLD NEW null:` returned zero for every row before the new After files replaced the manifest paths:

| Change | Different pixels |
| --- | ---: |
| queue | 0 |
| queue-wide | 0 |
| partial | 0 |
| pr-detail | 0 |
| owner-refusal | 0 |
| desktop-handoff | 0 |
| shared-states | 0 |

The manifest is unchanged. Before stays `new`: base `29730edbf4c0191cd17c404208c147a63857b16d` has no inbox. In `builds/docket-1ph.4/pr.md` I changed only:

```text
Captured: 29730edbf4c0191cd17c404208c147a63857b16d 3131ee0cbbb5c75ce7697ee452767cc809a261f9
```

The rebuilt `docket pull check-body` against those exact SHAs and the assembled seven-row draft exited 0: `{"version":1,"complete":true,"gaps":[]}`. This was an offline shape check with a placeholder image commit; the publisher supplies the real asset URLs. `docket check --json` returned `valid: true`, zero errors and 26 existing warnings. No gate ran this round; publish gates.

## Try it

From `~/dev/utils/phoneinbox`, run `python3 -B .pi/try-inbox.py --40` in a terminal or in Herdr. The fixture uses a scratch Git checkout and fake forge, with no database. Down then Enter opens the pictured question full-screen; Esc returns to the same highlighted row. No web preview unit, URL, walkthrough JSON or browser recording applies.

## Review notes

- **Standards:** The feature on the brief’s base `ee9052dd` was reviewed in round 2. For this round, `git diff --check` passed against that base; the merge preserved both parents’ required features and did not change the inbox or its terminal adapter source. No findings.
- **Spec and UX:** All seven recaptures are pixel-identical to the previous approved-shape evidence. No new visible behavior. Native handset not re-tested.
- **Risk:** The locked CLI build and captures exercise the merged terminal features. No new persistence, wire, API or concurrency changes by this round. Remote asset readability and the full gate belong to publication.

No further build work. I did not make a commit, merge, push or open a PR. Capture terminal `t62z` exited 0; its private compositor exited.
