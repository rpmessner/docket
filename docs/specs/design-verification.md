# Check design evidence before publishing

Run from the ticket checkout or a linked worktree. Both commands read main-checkout labels and replay local questions. Neither contacts GitHub, downloads images, records a decision or verifies merge approval.

```sh
docket pull verify-design "$line" --json
docket pull check-body pr.md "$base" "$head" app-1 app-2 --json
```

`line` is the text **after** `Design: `, quoted as one argument: `ticket question proposal option`. The option can contain spaces. The ticket must carry the design label. The question ID, full proposal hash and option must match its current, pictured owner pick. Check each brief line, including again before publication. The caller still owns brief membership, duplicate lines and mockup-only rounds.

`check-body` takes a UTF-8 Markdown file, full base and head commit IDs and the entire build ticket list. Include unmarked tickets. At least one ticket must be marked. The window infers tickets from the branch and Summary; here the supplied list is authoritative. The command checks the same rendered Summary and Evidence against current picks, not a cached result of `verify-design`. Publication also rejects unexpected tickets, Design lines for unmarked tickets and Evidence rows outside the picks. The surrounding PR template, footer, live Git comparison and delivery remain the caller's responsibility.

## Result

For a completed check, exit 0 means complete; 1 means gaps. `--json` (also the default when piped) emits one object:

```json
{"version":1,"complete":false,"gaps":[{"subject":"app-1/badge","item":"After","reason":"missing"}]}
```

On success `complete` is true and `gaps` is empty. A blank subject means the gap concerns the whole body. Terminal output uses the checklist wording: `app-1/badge: missing After`. Require exit 0, version 1, `complete: true` and no gaps. Usage, file and repository errors can exit nonzero without a JSON result. Do not infer approval from either command; only `pull show` checks a live pull receipt.
