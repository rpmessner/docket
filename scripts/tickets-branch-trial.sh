#!/usr/bin/env bash
# Trial for docket-5qz: tickets on their own branch, synced without a pull request.
# Everything happens in a throwaway directory. No real repository is touched.
#   usage: scripts/tickets-branch-trial.sh [scratch-dir]
set -euo pipefail

root=${1:-$(mktemp -d "${TMPDIR:-/var/tmp}/tickets-branch-trial.XXXXXX")}
mkdir -p "$root"
export GIT_AUTHOR_NAME=trial GIT_AUTHOR_EMAIL=t@example.invalid
export GIT_COMMITTER_NAME=trial GIT_COMMITTER_EMAIL=t@example.invalid
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
step() { printf '\n== %s\n' "$*"; }
q() { git "$@" >/dev/null 2>&1; }

# The whole of what docket would do on a ticket write: stage records, commit, fetch, rebase, push.
# Rebase (not merge) keeps the records branch linear. A real conflict stops and says so.
sync() { # sync <records-worktree> <message>
  local t=$1
  git -C "$t" add -A
  if ! git -C "$t" diff --cached --quiet; then git -C "$t" commit -q -m "$2"; fi
  git -C "$t" fetch -q origin records
  if ! git -C "$t" rebase -q origin/records >/dev/null 2>&1; then
    echo "SYNC CONFLICT in: $(git -C "$t" diff --name-only --diff-filter=U | tr '\n' ' ')"
    git -C "$t" rebase --abort
    return 1
  fi
  git -C "$t" push -q origin HEAD:records
  echo "synced $(git -C "$t" rev-parse --short HEAD)"
}

step "1. Set up: origin with code on main, tickets on an orphan branch 'records' (its root is the tickets folder)"
git init -q --bare -b main "$root/origin.git"
git clone -q "$root/origin.git" "$root/seed" 2>/dev/null
( cd "$root/seed"
  echo 'fn main() {}' > code.rs; git add code.rs; git commit -q -m code; git push -q origin main
  git checkout -q --orphan records; git rm -rfq . >/dev/null
  printf -- '---\nid: t-1\nstatus: open\n---\n## For you\nShip it.\n\n## Notes\n' > t-1.md
  printf -- '---\nid: t-2\nstatus: open\n---\n## For you\nOther.\n\n## Notes\n' > t-2.md
  git add .; git commit -q -m 'records: seed'; git push -q origin records )

step "2. Two machines. Each has the code checkout on main and tickets/ as a worktree of 'records'"
for m in A B; do
  git clone -q "$root/origin.git" "$root/$m" 2>/dev/null
  git -C "$root/$m" fetch -q origin records
  # Plain files at <checkout>/tickets/, outside the code branch (ignored there).
  git -C "$root/$m" worktree add -q --detach "$root/$m/tickets" origin/records
  git -C "$root/$m/tickets" checkout -q -B records origin/records
  echo '/tickets/' >> "$root/$m/.git/info/exclude"
done
echo "A code branch: $(git -C "$root/A" branch --show-current)   A tickets branch: $(git -C "$root/A/tickets" branch --show-current)"
echo "rg default (respects the exclude that hides tickets/ from git status): $(cd "$root/A" && rg -c 'status:' tickets | wc -l | tr -d ' ') files found"
echo "rg --no-ignore: $(cd "$root/A" && rg --no-ignore -c 'status:' tickets | wc -l | tr -d ' ') files found"

step "3. Edit a ticket on A; it reaches B with no pull request"
sed -i 's/^status: open/status: in_progress/' "$root/A/tickets/t-1.md"
echo "code tree dirty on A? $(git -C "$root/A" status --short | wc -l | tr -d ' ') files (tickets are not in the code branch)"
sync "$root/A/tickets" 'tickets: t-1 in progress'
git -C "$root/B/tickets" pull -q --rebase origin records
echo "B sees: $(grep '^status:' "$root/B/tickets/t-1.md")"

step "4. Two machines edit DIFFERENT sections of the SAME ticket: merges"
printf -- '- A note from A\n' >> "$root/A/tickets/t-1.md"
sed -i 's/^Ship it\./Ship it today./' "$root/B/tickets/t-1.md"
sync "$root/A/tickets" 'tickets: t-1 note (A)'
sync "$root/B/tickets" 'tickets: t-1 wording (B)'
git -C "$root/A/tickets" pull -q --rebase origin records
echo "A final t-1:"; sed 's/^/  /' "$root/A/tickets/t-1.md"
echo "linear history: $(git -C "$root/A/tickets" log --oneline | wc -l) commits, merges: $(git -C "$root/A/tickets" log --merges --oneline | wc -l)"

step "5. Two machines edit the SAME line of the SAME ticket: sync refuses, nothing is lost"
sed -i 's/^status: in_progress/status: closed/' "$root/A/tickets/t-1.md"
sed -i 's/^status: in_progress/status: open/' "$root/B/tickets/t-1.md"
sync "$root/A/tickets" 'tickets: t-1 closed (A)'
sync "$root/B/tickets" 'tickets: t-1 reopened (B)' || echo "B keeps its commit locally: $(git -C "$root/B/tickets" log -1 --format=%s)"
echo "a question for the owner would be raised here; B is ahead by $(git -C "$root/B/tickets" rev-list --count origin/records..HEAD) commit(s)"

step "6. Different tickets edited at once never conflict"
git -C "$root/B/tickets" reset -q --hard origin/records
sed -i 's/^status: open/status: closed/' "$root/A/tickets/t-2.md"
sed -i 's/^Ship it today\./Ship it today (B)./' "$root/B/tickets/t-1.md"
sync "$root/A/tickets" 'tickets: t-2 closed'
sync "$root/B/tickets" 'tickets: t-1 reworded'

step "7. A build worktree for code sees tickets by one symlink to the main checkout's tickets/"
git -C "$root/A" worktree add -q -b feat "$root/A-build"
ln -s "$root/A/tickets" "$root/A-build/tickets"
echo '/tickets' >> "$root/A/.git/info/exclude"
echo "build tree reads: $(grep -c . "$root/A-build/tickets/t-2.md") lines from tickets/t-2.md; code status clean: $(git -C "$root/A-build" status --short | wc -l | tr -d ' ') changes"

step "8. A code pull request carries no ticket changes"
( cd "$root/A-build" && echo '// x' >> code.rs && git commit -qam 'code change' \
  && echo "files in the PR: $(git diff --name-only main..HEAD | tr '\n' ' ')" )

step "9. Going back: put tickets/ into main again with history kept"
git -C "$root/A" checkout -q main
git -C "$root/A" worktree remove --force "$root/A/tickets" 2>/dev/null || true
git -C "$root/A" fetch -q origin records
git -C "$root/A" merge -q -s ours --no-commit --allow-unrelated-histories origin/records >/dev/null
git -C "$root/A" read-tree --prefix=tickets/ -u origin/records
git -C "$root/A" commit -q -m 'tickets: fold records branch into main under tickets/'
echo "main now has: $(git -C "$root/A" ls-files tickets | tr '\n' ' ')"
echo "history reachable: $(git -C "$root/A" log --oneline origin/records | wc -l) records commits are ancestors of main: $(git -C "$root/A" merge-base --is-ancestor origin/records main && echo yes)"

echo; echo "trial directory: $root"
