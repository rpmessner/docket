# docket-86l: design approval spec

Commit `bca6c5ff610b05bc839b5c1f61d584f725eb193a` on `feat/docket-86l-design-approval-spec`. Added `docs/specs/design-approval.md` and a link from `docs/specs/docket.md`. Spec only. No runtime change, push, PR or ticket close. The pre-existing untracked ticket in the build checkout remains untouched.

## Decisions

- docket-q-2c85ae0b49d79ae0: marked tickets only. No drawing-path check. An unmarked visual change can slip through.
- docket-q-5903725c0b2f9a77: refuse Approve until fixed. Name the gaps on the card.
- docket-q-2480f20d3e3b24cc: one owner pick of a pictured option is enough. Neither and text do not count. Changed proposal, new question.
- Coordinator decision, not an owner answer: same-repo pr-assets with full commit URLs and the existing slideshow. Only made-up data in public repos.

Open for later: where to keep images for private or watch-only repos without that branch. No other pending owner decision on this scope. The card cannot prove a screenshot covers the actual change, or identify an association absent from both branch and pull metadata. Closeout checks the brief and diff.

## Review against 747a92354c80a3a4f39d05d542bff2e43dc9ca21

- Standards: only allowed Markdown files changed. Pickup and card tables describe observations and effects. No open findings.
- Spec: checked all six points against the relayed decisions. Replaced draft Accept wording with single-pick semantics. Covered optionless answers, stale proposals, ordinary fixes, the card refusal and shared viewer. No open findings.
- Risk: strict readers need upgrading before new question writes. Spec binds the selection to proposal evidence and rechecks mutable pull inputs, without changing receipt or merge authorization. No wire or persistence changes shipped in this diff. Runtime enforcement and UI validation belong to the slices, not this review.

## Evidence

`git diff --check` passed. Verified relative links, the three question IDs and launcher example JSON. Plain `docket check` in main returned valid, zero errors, 28 warnings before commit. Extra `docket check --all` failed on 12 unrelated build document paths under docket-1ob, dnc.11, dnc.24, dnc.37.17, dnc.44, ds5, ghb and lqi.7. No repairs attempted.

Full `nice -n 19 scripts/gate.sh` with CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 exited 0 in t1w2 (finished, no live test sessions). Final output:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (566 tests, 0 expectations)
Ran 10 tests in 0.294s
OK
```

## Next

Share `Contract for the launcher` with sk-77y. After review file the six slices at the end of the spec: proposal read/write, pictured answer, dispatch, skills publication, pull review and real handoff. No preview or walkthrough for this docs-only build.
