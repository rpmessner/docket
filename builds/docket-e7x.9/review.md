# Review

## Round 1 (2026-12-23, coordinator t5cg)
Accepted. running_sha is null before the first activation; desktop reads null or absent; known-revision text unchanged. Wire risk acceptable: a follower installs only revisions its pinned desktop already runs, so the desktop reads the new field first. The window text change (Running unknown) is named in the PR title and Summary for the owner.
