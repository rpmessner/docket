# docket-m5x build report

## What changed

- Docket reads only its `projects.toml` and `projects.local.toml`. A document lookup that needs a missing registry names the expected `projects.toml` path and tells you what to put in it. The Foreman registry notice is gone. Repo-local `docket.toml`, ticket-prefix inference, and the adoption hint for unadopted ticket checkouts still work.
- Writers take only `.docket-write-lock` as the per-checkout lock. An existing `.foreman-write-lock` neither blocks nor gets removed by a Docket write. The Git common-store lock is unchanged.
- Note authors come from `--actor`, then `DOCKET_ACTOR`, then `user`. `FOREMAN_ACTOR` is ignored. `docket note --help` reflects that.

## Evidence

The three regression tests failed for the expected reasons with the old behavior: the real CLI exited 0 and printed the Foreman copy notice; the repository write callback saw the retired lock; and the note was attributed to `old` rather than `user`. The registry fixture was then narrowed to a checkout without `tickets/` so it tests registry routing rather than the existing `docket init --adopt` hint.

Focused check: `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features --locked --test documents --test write --test foreign` passed 49 tests. Those include shared/local registry merging, prefix inference, Docket lock contention and release, and `DOCKET_ACTOR` precedence. `docket check` in the main checkout returned `valid: true`, no errors, and unrelated ticket and work-branch warnings.

## Review

- **Standards:** No open findings. The first gate caught a disallowed fixture writer; changed it to `File::create_new` and `write_all`. The next gate caught an unnecessary edit to the checksum-pinned platform boundary test; restored that file byte-for-byte without changing the pin. The final branch diff matches the reviewed ticket patch across both integration merges.
- **Spec:** No open findings. The registry, per-checkout lock and actor checks match the ticket. Hook migration, historical records and the Foreman comparison tools are outside this change. No visual change or preview was required.
- **Risk:** Production-path tests show native Docket config still routes documents and native lock contention still prevents competing checkout writes. A Foreman-only machine loses registry routing, and an old Foreman writer no longer coordinates through its old lock. The local `~/.config/docket/projects.toml` is readable and nonempty. The coordinator confirmed `work_mac` has no Docket registry yet; do not merge until `docket-f2t` lands, the owner runs adoption on `work_mac`, and the registry is confirmed there. No adoption code is in this branch.

### Foreman references left on purpose

- `crates/docket-core/src/check.rs`, its CLI tests, and `.foreman/hooks/pre-commit` with the README setup line: existing Git hook path and migration warning, not registry discovery, author lookup or locking.
- `crates/docket-core/src/doc/loop_record.rs` and fixtures: existing `foreman` field in historical stage records. `status.rs` and a few CLI tests describe historical behavior differences.
- Opt-in comparison/oracle tools in `crates/docket-cli/tests/{check_parity.rs,differential.py,write.rs}` and `crates/docket-core/tests/corpus.py`: these exercise Foreman as a reference, not as a production dependency. The pinned platform boundary test still bars `FOREMAN_CONFIG_DIR` outside the platform crate. The new regressions name the retired inputs to test that they are ignored. Tickets and docs history were left alone.

## Final gate and commits

Integration base: `7eb28887a86cc6be8c6372b81724dcc1fb1d6542`. Passing HEAD: `fb4e077d86216e1fb537123ffb4f51c6d8d9e8db`. Implementation and corrections: `75d85ecf`, `7f215839`, `f161cb9c`. Integration merges: `0015bc03`, `fb4e077d`. Worktree clean; nothing pushed.

Exact recorded command list (one command):

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-m5x --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-m5x: ok
gates feat/docket-m5x-drop-foreman: ok
```

Exit 0 recorded at `builds/docket-m5x/gates.json` for that HEAD. Earlier failures are in `gate-fail-1.log` (fixture writer) and `gate-fail-2.log` (pinned boundary file). One retry was refused because the main-checkout lock was busy; the same command succeeded on retry.

No agent test sessions or scratch windows were started. Command terminals for cleanup, all exited: `t3bv`, `t3bx`, `t3c4`, `t3c8`, `t3cx`, `t3cy`, `t3dm`, `t3f7`.
