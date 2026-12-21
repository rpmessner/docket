# docket-1ph.1: Ticket mark

## Summary

Tickets: docket-1ph.1
Design: docket-1ph.1 docket-q-7ca9373679d25b8e a0420221f4c6b618816a5d390592fff8ac7e5565ea98f9b9938217ab7a938db3 Ticket mark

- Your steps shows **Step unreadable**, the step ID, and **Update docket to read it.** The warning has no checkbox, Done, Add result, or Cannot do. Readable steps keep their controls and order.
- `docket step list` lists the readable steps and warns on stderr for each unreadable file, including with `--json`. The JSON array shape is unchanged. `step show`, Done, and Cannot do read the requested record strictly. A bad file does not block a different, readable step.
- The Needs you overview keeps its existing incomplete-count notice. If the warning moves into that overview, it should read **Step unreadable · Update docket to read it.**, with the step ID beneath it, under **Your steps**. It should be a static row, not another action or a row that opens a reader. This build adds the warning to the step list only.

## Evidence

Captured: 40833877aa09603d4933ec455ff2bb578aa23583 4d24a023cb2712888efc41884a1cffbaef3dae33

- [Manifest](evidence/manifest.json): `docket-1ph.1/your-steps-wide-dark` (1198×800) and `docket-1ph.1/your-steps-narrow-light` (658×800), each with `before.png` and `after.png`. Both pairs use the same fictional Museum Tours fixture and native window in private headless Sway. The step list is under the integration tip’s **Needs you** chrome; the picked pictures used the older **Your steps** tab.
- Red: the integration-tip binary exited 2 from `step list --json` on `future_field`. The window showed a repository-wide error and hid both readable steps. The CLI regression failed on the list command, and the rendered regression failed on the missing per-step warning.
- Green: `cargo test -p docket-cli --locked --test steps --test help` passed 24 tests. `cargo test -p docket-window --locked --lib input_tests::unreadable_records` passed 3, including the step check at both widths. The final workspace gate reran both. `docket check --json` in the main checkout returned `valid: true`, no errors, and 13 existing warnings.

## Review notes

- **Standards:** No open findings. The warning reuses the hold/question warning style. Step transitions still use the existing machine. The first gate caught the list renderer’s length; the second caught `fs::write` in the fixture. Both were fixed without lint exceptions.
- **Spec:** No open findings. Both widths show one warning for the bad file with normal rows below it. The unreadable record is not counted as a known open step. No new Needs you overview layout, Go mark, approval, or merge-receipt behavior was added.
- **Risk:** No open findings. The authoritative record must still decode and validate before any action; a bad local file cannot fall back to a readable legacy copy. The CLI regression exercises both refused outcomes and checks both files byte-for-byte. It also completes a readable neighbor while the unreadable file is still present. Reads that require a complete set remain strict, and a partial snapshot still defers coordinator Ready wakes.
- **Rendered review:** The tinted warning draws attention without resembling a button. The label and update hint stay together; the muted ID is secondary. The gap before the first step separates it from that step’s controls (law of proximity). Neither width clips the copy or controls. Native macOS and live paired-machine rendering were not checked.

## Final gate

From the ticket checkout:

```sh
cd ~/dev/utils/docket && timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.1 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

This was the only listed gate command. Terminal `t4pq` exited 0 with `check_gate docket-1ph.1: ok` and `gates feat/docket-1ph.1-step-mark: ok`. `gates.json` pins the base and passing HEAD above.

Commits: `b4b4601c` (implementation and tests), `9b729108` (warning renderer extraction), `c0ef564e` (test fixture writer), `4d24a023` (merge cached integration tip). Worktree clean. No remaining build work. No push, PR, or merge into integration.

## Try it

From `~/dev/utils/docket-1ph.1`, run:

```sh
python3 .pi/stepmark/capture.py after .pi/stepmark/docket-after-4d24a023 .pi/stepmark/try-it
```

The script seeds a disposable Git checkout and takes two native screenshots. Open each `after.png`: look for the warning above **Proofread the east gallery captions** and **Listen to the new audio guide**, with Done and Cannot do only on the readable rows. The command also prints the CLI warning and the two JSON rows. The before binary is `.pi/stepmark/docket-before-40833877`; run the same command with `before` and that binary to compare. Keep separate Cargo target directories if rebuilding archived sources: a shared target can link the wrong checkout’s binary.

Native-only: no devserve unit, owner, URL, database, browser walkthrough, or video. No scratch window or process remains. Scratch command terminals (all exited): `t4mk`, `t4mp`, `t4mr`, `t4ms`, `t4mv`, `t4mx`, `t4my`, `t4n1`, `t4n3`, `t4n5`, `t4n6`, `t4n8`, `t4n9`, `t4nc`, `t4nj`, `t4nk`, `t4nn`, `t4nt`, `t4nw`, `t4nx`, `t4pm`, `t4pn`, `t4pp`, `t4pq`. No child agents were started.
