# docket-p9m.14: carry proof found a counterexample

Written by the coordinator: the build (t39m) found the counterexample and saved the evidence, then its model stopped on a content filter before writing this report.

## Finding

Decision 9 is broken in unchanged product code at 793ad202. The existing conflicting-merge carry test passes normally. But with a system Git attributes file containing `a.txt merge=union`, the carry check's re-merge comes out clean and the verdict is `Allowed::Carried` instead of `Stale`. GitGraph isolates repository and user attributes, but still reads system ones.

## Evidence

- `evidence/system-etc/gitattributes`: the one-line system attributes fixture.
- `evidence/system-attributes-regression.patch`: a ready-to-apply carry test to adapt so it points Git's system attributes at that fixture.

No product fix and no ignored test were committed. HEAD is unchanged at 793ad202.

## Next

The fix is filed as docket-p9m.18. p9m.14 is held on it. The proof work in progress is uncommitted in the worktree (`crates/docket-core/tests/carry_model.rs`, `.agents/skills/verify-carry/`), and resumes after p9m.18 lands.
