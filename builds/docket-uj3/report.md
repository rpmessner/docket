# docket-uj3 — read-only approval record

Branch `feat/docket-uj3-approval-record`, head `d010666`. Slice 1 verified, not published. No switch to the writer or guards. No real approval writes, merge commands against GitHub, terminals or windows. The existing untracked `tickets/docket-uj3.md` in the worktree is untouched. Main checkout ticket in progress; `docket check` valid, no errors, 27 warnings about other work.

## What changed

`pull::receipt::validate` returns a named verdict from a strict v1 JSON object, canonical URL and live head. `Store` resolves a single configured checkout and checks the whole per-pull directory without writing it. `pull show URL --json` retains top-level watch history (`approval_store: "watch"`, `approved`, etc.) and adds `verdict: {version,pull,head,approved,reason}`. The two approved values can disagree in either direction. The preview does not authorize merging. Updated command help and specs; no syntax or root help change. Added Rust receipt cases to verify-merge without changing its existing comparisons.

Commits: `38f5205` core, `511b828` CLI/docs, `a0cdbfd` coordinator-authorized exact cherry-pick of `e7bdee1` to restore standalone core tests, `c8093c4` origin ambiguity/help/verifier, `d010666` merge of integration `747a923` retaining its watch marker and using forge's host identity. No Cargo, lint, workflow or ticket delta against integration. The merge commit was initially blocked by inherited lint config; retried the same command after owner acceptance docket-q-b5e500fb679597eb.

## Assumptions and refusal behavior

- Trusted local Git, gh, environment/config, checkout metadata, clock, installation and protected files. `by: owner` and `source: window` are assertions, not signatures. No defense against a privileged racing filesystem writer. No state cache, agent writer or question fallback.
- Absolute or home-expanded config roots with `.git`; canonical path deduplicates aliases. On same path, repos wins. Distinct matching checkouts, even linked paths, or a matching origin with multiple fetch URLs are ambiguous. Git origin, not upstream; HTTPS, git SCP or ssh://git@ syntax, optional .git and trailing slash, case-insensitive slug. No configured match: unconfigured without a network call. Tracked uses Git common dir; watch uses platform data dir, falling back to ~/.local/share. No fallback between stores.
- Exact canonical pull URL from `pull_identity`, exact matching live gh URL, OPEN, 40 lowercase hex digits. Git command timeout 3s per origin, gh 10s, each output below 65536 bytes. GitHub read is a snapshot; the eventual guard must pin server-side. Invalid or unavailable data never grants. No inference about checks, draft status or mergeability.
- Only `<base>/docket/approvals/OWNER/REPO/N/HEAD.json` is eligible. Inspect all siblings; nonregular entries, redirected directories beneath the trusted base, malformed filenames or data, unsupported versions and conflicting keys refuse. Correctly keyed other heads are history. Same SHA means same key; no intervening push history is available. One object, exactly six fields, version integer 1, timestamp parsable by jiff, no recency policy. Question-only or legacy-only means missing v1. Existing invalid watch history still errors before JSON as before.
- Missing, stale, closed/merged, unconfigured are known negatives with success exit; ambiguous, invalid and unavailable are nonzero. Never authorize from exit status. No open head check by the legacy field.

## Review and evidence

Reviewed own diff from `36f690204183ed3f848a322ee000d966e83870cd` and final delta against `747a923`. No open Critical or Important findings for slice 1.

- Standards: stateless refusal table, no new lifecycle. Fixed first gate's forge boundary failure (`receipt/store.rs` host literals) using Remote/Repo identity. No lint exceptions. Full rerun green.
- Spec: retained integration's approval_store on missing and found legacy history and verified merged question-only case. Updated stale CLI help. Byte-for-byte approval question replay with and without head passed. Old Approve and question authorization unchanged.
- Risk: reproduced a false positive when one origin had two fetch URLs. `git remote get-url --all` now rejects it; `origin_with_two_fetch_urls_is_ambiguous ... ok`. Production binary with fake gh and scratch repos tested both stores, linked common dir, symlink, overlap, question-only, conflicting claims, merged, stale, wrong URL, invalid head and failed lookup. `legacy_watched_approval_is_preserved_but_never_passes ... ok`. No live GitHub request tested. Strict external consumers of the old JSON must account for the additional key and potential lookup failures.
- `python3 -B -m unittest discover -s .agents/skills/verify-merge`: 2 passed. verify-merge against the requested live hook and Pi paths on merged content: 12 question tests, 10 CLI and 6 core receipt tests passed; `441 file sets (3 approve, 202 invalid), 136 command checks (55 conservative denials); 0 discrepancies`. The external comparison covers the current question guards only.

Final `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh`: exit 0. Full output `target/uj3-gate.log` in worktree. 578 Rust passes including repeated platform guard, 0 failed/ignored. Final lines:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (582 tests, 0 expectations)
Ran 10 tests in 0.445s
OK
```

## Try it

From the worktree, `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p docket-cli --no-default-features --locked --test receipt` runs the real binary with temporary HOME, scratch Git repos and fake gh. Expect 10 passes. `target/debug/docket pull show <configured-open-pull-url> --json` reads live GitHub; expect `verdict.reason: missing` absent v1, even with an accepted question. CLI only: no preview unit, URL, DB, browser, walkthrough or video.

## Slice 2

Owner accepted recursive protection for both roots (docket-q-eb159f21be0f3571); coordinator routes dotfiles and skills. Wait for both protections and pause guarded merges. Install strict readers before switching to one window-only atomic publish-once writer for the displayed key and URL notices. Preserve history, no dual writes/conversion, require fresh clicks. Coordinate final output contract, docs/instructions, both guards and installation. Verify exact live URL/head and one server-enforced pin, no deferred merges, fallback or watch-only authorization until full cross-path comparisons pass. Keep far actions disabled until R11. On rollback stop merges.
