# docket-dnc.30.8 — Pull request card

`3e0d1229cc78c409b1fdee68ea67aba07785a0bf` on `feat/docket-dnc.30.8-pull-request-card`, clean. Base `2c39fa6434e0b2ba221190ac45c6fc5ade474cd4`. Commit hook passed. No push, PR, merge or install.

Open Pull requests and click a title or row outside its controls. The drawer shows the branch, age, status, destination, Approve and GitHub link above the description. Click a screenshot to zoom or step through loaded images. Close returns to the list. Approve uses the row’s existing ticket selection, confirmation and receipt, not a GitHub review or merge. Ryan’s real approval remains outstanding.

## Evidence

Workspace 15, silent, isolated config, state and runtime `/tmp/card.adNuDz`, stub alpha #52 using the public PR’s actual `body`. The stub delegated image requests to real `gh api`. All ten images loaded, with ten 0600 cache files. `application/vnd.github.raw` returned PNG for the contents endpoint; `raw+json` failed. The first render reserved too much space around short screenshots. Fixed sizing and checked the second window. PIDs 3085792 and 3102622 closed and absent from `/proc`; final Hyprland check showed only 3076063 with `/run/user/1000`. No real approvals or questions.

- [Before opening](evidence/list.png) → [card](evidence/card.png): list row to description and paired captures. [Full window](evidence/full.png): list and drawer together.
- [Loading](evidence/loading.png) → [loaded](evidence/loaded.png): #52’s before/after screenshots replace the alt-text placeholders.
- GPUI scratch dispatch and shot renderer: [wide](evidence/wide.png) → [narrow](evidence/narrow.png): two #52 row images in a short synthetic body, then stacked under repeated headers at 490 px. Diff additions and removals are colored.
- [Viewer](evidence/viewer.png): first of two loaded screenshots after a click. [Failure](evidence/failed.png): malformed response, alt text and clickable URL.
- [Empty description](evidence/empty.png) → [after Approve](evidence/approved.png): receipt on the same card in a temporary repo. Temporary capture calls removed.

## Verification

The original click test stayed on Pulls, the Markdown test lost the image node and the endpoint test rejected the valid blob URL before implementation. The suite now exercises these, the viewer and Next, failed-image link, direct and prompted approval, Close, Mermaid as code, URL rejection, and cache hit/miss. `scripts/gate.sh` exited 0 (`/tmp/cardgate4`), including 76 window tests. `docket check` valid, `git diff 2c39fa6...HEAD --check` clean.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (184 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.226s

OK
```

## Review against base

**Standards — Ready.** Navigation adds PullReading to the existing exhaustive table and TABLE assertions. The drawer, Markdown renderer, viewer, approval machine, bounded gh subprocess and platform state paths are shared. Promoted existing image and tempfile dev dependencies; no new package or lockfile change. No protected edits or lint exceptions.

**Spec — Ready for Ryan’s check.** GitHub remains authoritative per 22c. Remote HTML stays text, local evidence paths are not followed from PR Markdown, and only supported GitHub HTTPS image URLs start automatic reads. No blocking findings. Real private-repo credentials and user-attachment downloads were not independently verified: the former use gh authentication and the latter were exercised with a stub. No live approval attempted.

**Limits.** Up to 16 distinct screenshots per description, under 8 MiB each, 9 megapixels and 8192 px per dimension. PNG/JPEG/WebP/GIF, first frame only. Unsupported URLs, formats and failures fall back to alt text and a link (only HTTPS clickable). Simple blob refs use GitHub’s contents API; slash-containing refs are ambiguous. Cache entries are reused for one hour, not proactively pruned. The viewer uses the loaded set at click time.
