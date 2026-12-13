# docket-dnc.36 — Host link and forge reads

Ready for coordinator integration on `feat/docket-dnc.36-forge-link`. Clean checkout, no push. Owner check outstanding: open Pull requests, click `owner/name on GitHub ↗` and confirm the browser lands on the selected repo’s pull requests page. The automated click records the URL without launching a browser.

## Interface

- `docket_core::forge` owns `Remote` (Missing, Unsupported, Hosted), validated `Repo` links (home, pulls, pull), canonical `pull_identity` and the legacy evidence guard. The CLI uses the same validation as question files. No network or UI dependency. The old question export still works. No storage or hook change.
- `docket-window/src/pulls/forge.rs` and its `row` and `image` modules own checkout discovery, heading, listing, outcome, status decoding and image requests. GitHub is the only implementation. Boundary discipline kept URL checks in pure core; the laziness protocol favored a closed enum and module functions over a trait registry with one implementation. No host configuration.
- Background model load/reload resolves the current branch’s remote or origin with local git. The same repo drives the web link and explicit `gh pr list --repo` target. Missing and unsupported remotes skip host reads. The heading is independent of list success and opens through the existing evidence → platform path.

## Review against 12f0b783b264945ba72d52eb9b340b2743e3eb92

**Standards:** Review found replacing the cache during a remote change could start a second reader. Fixed in da8b184: keep the single-flight guard, discard superseded results through the refresh FSM and only restart for a supported destination. Regression and TABLE tests pass. No remaining findings.

**Spec:** Heading persists across busy, empty, populated, initial failure and stale reads. Headless clicks recorded the expected URLs including switching repos. Real scratch git tests cover tracked remote, origin, missing, unsupported; parser tests cover SCP-style SSH, ssh:// and HTTPS. The new workspace boundary test failed on both planted lines (`Command::new("gh")` and a host URL), plus a pre-existing legacy `/pull/` check. Removed the probe and moved that guard without changing its conservative semantics. Owner browser click and live host access not exercised. Coordinate the heading and read-error hunks with dnc.34.

## Verification

`scripts/gate.sh` exit 0, including 101 window tests. `docket check` valid; `git diff --check` clean. Gate tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (218 tests, 0 expectations)
Ran 10 tests in 0.263s
OK
```

Workspace 15 silent, isolated runtime, stub data only. Both scratch windows closed; verified no matching docket runtime remains. Captures: [before](evidence/heading-before.png), [after](evidence/heading-after.png), [empty](evidence/empty.png), [unsupported](evidence/unsupported.png), [full window](evidence/full-window.png).

## Commits

- `dbbcde79de207e145e4a5e7f01903e9e06fdb1e9` shared identity and links
- `bb1419a3e03536c7af477b3e680b851c438b6d2e` remote resolution, window forge and heading
- `7584da0d79f6c1fe331133c3c27552f6ad76414c` workspace boundary test
- `da8b18494aa82ed5748390cc7f482648426cfc81` single-flight on remote changes
