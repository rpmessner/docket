# docket-el0 round 3: private capture runtime directories

`work_mac` built both revisions at `f3500b7b` but Docket refused to start because the scratch runtime directory had mode `0755`. No pictures were made.

At `c07195a5100026be255516e68270317d06e01309`, `scripts/mac/capture-dock-badge.py` creates the directory with `mkdir(mode=0o700)` and then applies `chmod(0o700)` before returning the environment. Both revisions use this one setup path. No other directory in the script is assigned to `XDG_RUNTIME_DIR`. The badge code is unchanged. I did not merge `ee9052dd`.

- RED: `python3 -B -m unittest discover -s scripts/mac -p test_capture_dock_badge.py` reproduced `0755` under umask `022`. Under umask `777`, the second case returned `000`. Both expected `0700`.
- GREEN: `python3 -B -m unittest discover -s scripts/mac` passed all 34 tests. `git diff --check` passed.
- Review: The fix sets the mode on newly created scratch directories only, before launching any child. It does not change the process umask, real runtime directory, or capture behavior. Native startup and the crops still need the Mac rerun.

The previous full gate at `f5f4bec7` reached the workspace tests but timed out after slot wait (`t566`, `gate-fail-6.log`). I stopped its retry `t56w` while it was waiting for a slot, before editing this fix. The requested round 3 check was the Mac script unit suite, not a fresh full gate.

## Try it

On `work_mac`, rerun `python3 scripts/mac/capture-dock-badge.py` from a clean checkout at the new head. The script should get past the runtime-directory check. Whether it can capture the Dock and optional attended Command-Tab crops remains unverified. No browser preview or recording applies.
