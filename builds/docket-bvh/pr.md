## Summary

Tickets: docket-bvh

Fixes the "dead button" you reported in the picture viewer on a design question. No click was being lost: switching option always jumped to that option's first picture, its Before, and on your cards each option's Before was an identical copy, so nothing appeared to change.

```diff
 viewer on a design question: click another option's button
-  shows that option's first picture (its Before)
+  keeps your place: the same change and the same side (Before or After)
+  falls back to the option's first picture only when it has no matching one
```

From Peaks After, Bars now shows Bars After, and Peaks takes you back to Peaks After. Works the same in Single, in Paired and from "View N images". No layout change.

## Try it

After this is installed: open any design question with two options, click an After picture, then switch options back and forth. The picture changes on every click and you stay on After.

## Evidence

- **Before:** two new rendered tests fail on the integration branch: after Peaks After → Bars, the Bars After picture is not on screen; and switching option from one change's Before jumps to a different change.
  **After:** both pass, with real button clicks at 658 and 1198 wide; the first uses two different addresses serving byte-identical Before files, which is your case.
- 160 further rendered clicks (both widths, Single and Paired, from a picture and from View N images, with and without the question being re-read) all registered, which is how a lost click was ruled out.
- `scripts/gate.sh` exits 0 at this head.

**Not verified / limits:**
- Checked on the current code, not on the exact build you were running when you saw it.
- If you start on a Before picture you stay on Before, so options that share a copied Before still look alike there. Showing a shared Before once is docket-u7y.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Which picture an option switch selects in the design viewer. Approval, storage and the card are untouched.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
