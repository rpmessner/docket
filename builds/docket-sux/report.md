# docket-sux: Project type on Pull requests

**Recommend Needs line.** Show the plain project type beside the project name. Put a separate “Without Approve:” line beneath the PR summary when evidence is missing. A known protected-path refusal instead reads “Needs Approve: changes protected paths.” Remove each requirement as it lands and collapse the line when none remain. Production gets only its type label. No change to **Approve**, **Send back**, existing status pills, or approval notices.

| Option | Picture file | Trade-off |
| --- | --- | --- |
| Inline requirements | `inline.png` | Can save a row, but wraps among branch metadata and looks more like GitHub status. |
| Needs line (recommended) | `needs-line.png` | Costs a row only when needed and stays in one place across cards. |

Change keys in evidence order: `mixed-1198-dark`, `mixed-658-light`, `personal-1198-dark`, `personal-658-light`. Each has a shared `before.png`. The personal pictures show two, one, and zero missing items. The mixed pictures compare a production card to two prototyping cards (build/tests outstanding, protected paths). The [design pack](evidence/design-pack.md) includes the pictures and critiques.

## Dependency: verdict diagnostics for the window

The window needs a read-only explanation for the **same pull URL and exact head SHA**, produced by the existing verdict evaluator rather than a second policy evaluator. Keep merge policy and `docket pull show --json` v1 unchanged. The explanation must expose:

- The configured project type independently of the verdict, with unknown/unreadable distinct from Production.
- Which typed-route requirements are actually outstanding: gate evidence for this head, and eligible clean review for Personal only (including review that the verdict carries to this head). The explanation must distinguish unmet evidence from an unreadable check; never guess why a `missing` or `stale` receipt refused.
- A positively identified protected-path or one-way change refusal, distinct from unavailable policy, body, or file metadata. Terminal refusals take precedence over waiting copy. Approve does not clear separate checks, an ineligible target, or open ticket blockers.
- Whether the current head is already authorized through the typed route or another accepted route, and whether typed policy is not applicable or was not evaluated. Only a verified result can remove or suppress the checklist; never reuse older-head diagnostics. No new approval receipt or success badge.

At this base, `receipt/store.rs::typed_approval` and `merge_types.rs::verdict` collapse missing gate, missing review and change ineligibility back into `Missing`/`Stale`. `Policy::allows_changes` also collapses confirmed protection and unreadable input into one boolean. `TypePersonal` and `TypePrototyping` identify successful typed evaluations only. Implement the explanation before wiring the selected layout; it is not part of this mockup.

## Evidence and review

- Rendered 12 native GPUI mockups using synthetic fixtures, then inspected all four updated Needs line PNGs. The two multi-item pictures now use one text run with one space on each side of `·`; single-item pictures have no separator. `magick identify` verified the published-folder dimensions: 1198×1000 and 658×1000 for Personal, 1198×720 and 658×720 for All projects.
- **Standards:** The initial prototype combined a layout gap with punctuation spacing. Fixed by joining the reasons into one text run. No open Critical or Important findings. Scope is test-only; no product window, new action, or runtime dependency.
- **Spec:** Both pictured options preserve existing approval controls; Personal shows two, one and zero requirements, Prototyping shows no review item, and Production adds only its plain label. No open Critical or Important findings. Live diagnostics and merge behavior were not exercised; the source dependency above is required before implementation.
- **Risk:** Not triggered: no persistence, wire-format, public API, shared configuration, or concurrency change. Existing **Ready**/**Mergeable** still describe the current decision/GitHub status, not permission to merge without Approve.
- **Follow-up check for the spacing correction:** In the product build’s PR-card render fixture, require the two-item reason to be a single text run with `head · waiting` at both widths. This rejects the original flex gap before `·` and accepts normal punctuation spacing. Not ticketed by this build.

## Final checks

Throwaway commits: `196edef129a968413826fde1e0b35b3da11ba938`, `de4e7977d70de37150898aee02332eb9f9525208` (final). Design-only brief lists no gates; no `closeout.py gate` receipt.

```sh
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 DOCKET_SUX_SHOTS=~/dev/utils/docket-sux/.pi/sux-spacing /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib input_tests::pull_buttons
command /usr/sbin/mise exec -- cargo fmt --all -- --check
git diff d5c0f73e0f7fc0bd56032102ffec4cec8bbb87b0...HEAD --check
```

27 passed, 0 failed; format and diff checks exited 0. `docket check` in `~/dev/utils/docket` returned valid with zero errors and unrelated warnings. No browser preview, child agents, or scratch windows. Finished command terminals for retirement: `t47c`, `t47j`, `t47n`, `t47y`.

## Pinned images

Publication folder: `~/dev/utils/docket-sux/.pi/design/docket-sux`. All 12 blobs at `838528994e1461dd11d174263ab13c7a97c48cfa` match the reviewed PNGs byte for byte. Design question: `docket-q-6b5085900809418f`.

**Shared before, followed by Inline requirements for each change:**

Image: https://github.com/rpmessner/docket/blob/838528994e1461dd11d174263ab13c7a97c48cfa/docket-sux/mixed-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/838528994e1461dd11d174263ab13c7a97c48cfa/docket-sux/mixed-1198-dark/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/838528994e1461dd11d174263ab13c7a97c48cfa/docket-sux/mixed-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/838528994e1461dd11d174263ab13c7a97c48cfa/docket-sux/mixed-658-light/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/838528994e1461dd11d174263ab13c7a97c48cfa/docket-sux/personal-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/838528994e1461dd11d174263ab13c7a97c48cfa/docket-sux/personal-1198-dark/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/838528994e1461dd11d174263ab13c7a97c48cfa/docket-sux/personal-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/838528994e1461dd11d174263ab13c7a97c48cfa/docket-sux/personal-658-light/inline.png?raw=true

**Needs line:**

Image: https://github.com/rpmessner/docket/blob/838528994e1461dd11d174263ab13c7a97c48cfa/docket-sux/mixed-1198-dark/needs-line.png?raw=true
Image: https://github.com/rpmessner/docket/blob/838528994e1461dd11d174263ab13c7a97c48cfa/docket-sux/mixed-658-light/needs-line.png?raw=true
Image: https://github.com/rpmessner/docket/blob/838528994e1461dd11d174263ab13c7a97c48cfa/docket-sux/personal-1198-dark/needs-line.png?raw=true
Image: https://github.com/rpmessner/docket/blob/838528994e1461dd11d174263ab13c7a97c48cfa/docket-sux/personal-658-light/needs-line.png?raw=true
