# docket-n0r.16 — Install design round

**Option A: Install uses the existing settings controls.** One option: the layout already works for Try it and Approve. Under **After the merge**, choose **Always**, **Only for risky changes**, or **Never**. The Install row reflects the choice and shows **changed** when it differs from the template. **Use this** returns the draft to Always. The existing preview and Save finish the edit. Without an install command, the pane explains why nothing installs after a merge and shows no controls.

Design pack: `~/dev/utils/docket/builds/docket-n0r.16/evidence/design-pack.md`.

## Pictures in evidence order

Folder: `~/dev/utils/docket-worktrees/docket-n0r.16-install-design/.pi/design/docket-n0r.16/`.

| Change | Before | Option A |
| --- | --- | --- |
| `install-1600` · Choose Install | `install-1600/before-install-1600.png` | `install-1600/a-install-1600.png` |
| `preview-1600` · Preview and save | `preview-1600/before-preview-1600.png` | `preview-1600/a-preview-1600.png` |
| `no-command-1600` · No install command | `no-command-1600/before-no-command-1600.png` | `no-command-1600/a-no-command-1600.png` |
| `install-800` · Narrow Install pane | `install-800/before-install-800.png` | `install-800/a-install-800.png` |

Before pictures use the exact base (`7c219d3f`) and the same scratch project, theme, viewport, and draft state as their after picture. The base cannot edit Install in the window, so its risky draft was staged with the existing CLI; the text in its preview is already present on base. All light pictures are cropped to 1600×795; both dark pictures are cropped to 800×745. The crops remove unrelated window chrome and keep the full settings header, including History.

Image: https://github.com/rpmessner/docket/blob/1874f8f1bb596ebe1a262db4e9fba68fed51d7c0/docket-n0r.16/install-1600/before-install-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1874f8f1bb596ebe1a262db4e9fba68fed51d7c0/docket-n0r.16/install-1600/a-install-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1874f8f1bb596ebe1a262db4e9fba68fed51d7c0/docket-n0r.16/preview-1600/before-preview-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1874f8f1bb596ebe1a262db4e9fba68fed51d7c0/docket-n0r.16/preview-1600/a-preview-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1874f8f1bb596ebe1a262db4e9fba68fed51d7c0/docket-n0r.16/no-command-1600/before-no-command-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1874f8f1bb596ebe1a262db4e9fba68fed51d7c0/docket-n0r.16/no-command-1600/a-no-command-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1874f8f1bb596ebe1a262db4e9fba68fed51d7c0/docket-n0r.16/install-800/before-install-800.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1874f8f1bb596ebe1a262db4e9fba68fed51d7c0/docket-n0r.16/install-800/a-install-800.png?raw=true

## Evidence and review

- Built base and prototype with `nice -n 19 env CARGO_BUILD_JOBS=3 CARGO_TARGET_DIR=/var/tmp/docket-n0r.16-install-design/target RUSTC_WRAPPER=sccache /usr/sbin/mise exec -- cargo build -p docket-cli --locked`; both exited 0.
- Captured eight PNGs in private headless Sway. In a scratch project, chose risky, entered the preview and saved; `docket settings show --json` returned `risky`. Clicked **Use this**, previewed, saved, and checked `always`. Also selected Never and checked that the no-command fixture stayed unedited on a choice key. No project was installed or moved to saved rules.
- **Standards:** No open findings. The prototype stays in three settings-view files and uses the existing editor state machine. No new lint suppressions.
- **Spec:** No open findings for the design round. The 800px pane uses **All steps**, not a new tab. The mockup's file-presence check stands in for a known install command; real command discovery is not verified or proposed here.
- **Risk:** Only scratch settings were saved. No schema, rules, or installer changed. The native save/reset check exercised the existing store with the `install` field; live close-out and activation were not tested.
- **UX:** The radio, template reset, and footer action remain distinct. The support text under Never and the shared checklist reference fit at both widths. Two inherited details remain. The header counts saved overrides against the template, so it says “Nothing changed” with only a draft; the footer counts draft edits against saved settings and the row's “changed” pill compares the draft to the template. The shipped Approve picture likewise has 1 changed and 3 unsaved changes. The dark theme also colors changed examples amber even when they are not warnings. These shared conventions were left alone.
- **Crop correction:** The first no-command crop removed History. Recropped both sides to the same full-width frame as the other light pictures. Suggested pre-publish check: open the cropped PNGs and confirm the whole settings header is present in every pair shown at the same viewport. No lesson ticket filed from the build.

## Branch and checks

Throwaway commit `e60fb11f3f1c9dca4c95d1e390514fa2a148c038` on `design/docket-n0r.16-install`. Clean tracked worktree. No product gate or test suite per the mockups-only brief. `mise exec -- cargo fmt --all --check`, `git diff --check` against the base, and `docket check` in the main checkout passed; the tracker reported existing claim warnings only.

Scratch terminals `t96n`, `t96v`, `t96w`, `t96x`, `t96z`, `t971`, `t973`, `t975`, `t977`, and `t978` all exited. No scratch compositor or window remains. The product build waits for the owner's design pick.
