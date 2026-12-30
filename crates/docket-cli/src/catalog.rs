//! The parser and help renderer share these paths and option spellings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Job {
    Read,
    Write,
    Documents,
    Questions,
    Connect,
    Inbox,
    Window,
}

pub(crate) type Flag = (&'static str, &'static str, &'static str);
#[derive(Debug)]
pub(crate) struct Command {
    pub job: Job,
    pub path: &'static str,
    pub purpose: &'static str,
    pub syntax: &'static str,
    pub details: &'static str,
    pub flags: &'static [Flag],
    pub examples: &'static [&'static str],
    pub output: &'static str,
}

const SCOPE: Flag = (
    "--scope",
    "EPIC|repo",
    "Only this top-level epic, or repo for work without a live initiative coordinator.",
);
const STATUS: Flag = ("--status", "STATUS", "open, in_progress, backlog or closed");
const TYPE: Flag = (
    "--type",
    "TYPE",
    "epic, feature, task, bug, decision or chore",
);
pub(super) const FILTERS: &[Flag] = &[STATUS, TYPE];
macro_rules! fields {
    ($($extra:expr),*) => { &[
    (
        "--title",
        "TEXT",
        "Ticket title. Overrides a positional title.",
    ),
    (
        "--body",
        "TEXT",
        "Replace the Markdown body, including notes.",
    ),
    ("--priority", "N", "0 (highest) through 4 (lowest)."),
    STATUS,
    TYPE,
    (
        "--kind",
        "KIND",
        "break_fix, mapping, access, feature or internal",
    ),
    ("--labels", "NAMES", "Comma-separated labels."),
    ("--related", "IDS", "Related tickets, separated by commas."),
    (
        "--blocked-by",
        "IDS",
        "Blocking tickets, separated by commas.",
    ),
    (
        "--supersedes",
        "IDS",
        "Replaced tickets, separated by commas.",
    ),
    ("--parent", "ID", "Parent ticket. Use null or '' to clear."),
    (
        "--discovered-from",
        "ID",
        "Source ticket. Use null or '' to clear.",
    ),
    $($extra),*
] };
}
const FIELDS: &[Flag] = fields!();
const PICTURE: Flag = (
    "--picture",
    "REF",
    "Attach a defect PNG. Repeat in viewer order.",
);
const REPORT: &[Flag] = &[
    (
        "--note",
        "PATH",
        "Required. Repeat for each note, relative to the main checkout.",
    ),
    (
        "--title",
        "TEXT",
        "What the results are about. Default: the ticket title.",
    ),
    (
        "--ask",
        "TEXT",
        "A line for the owner. Default: Results from <id>.",
    ),
];
const ASK: &[Flag] = &[
    ("--ticket", "ID", "Required. Ticket this decision concerns."),
    (
        "--kind",
        "KIND",
        "Required. confirm, choice, design, multi or text.",
    ),
    (
        "--design-options",
        "JSON",
        "Design only. Map options to changes with an after picture. Give before once per change, before its after in evidence. Use pr-assets URLs unless the project is linked or committed docket.toml sets local_design_pictures = true; then use relative PNG paths in the ticket checkout. Turn on the setting before the first design question. Legacy picture arrays still work.",
    ),
    (
        "--supersedes",
        "ID",
        "Design only. Replace the current answered or withdrawn proposal.",
    ),
    ("--title", "TEXT", "Required. Short decision title."),
    ("--ask", "TEXT", "Required. Full question for the owner."),
    (
        "--option",
        "TEXT",
        "Repeat for distinct choices. Default: none.",
    ),
    (
        "--recommendation",
        "TEXT",
        "Suggested answer. Default: none (warns).",
    ),
    ("--recommend", "TEXT", "Alias for --recommendation."),
    (
        "--evidence",
        "ITEM",
        "Repeat for each source. Default: none (warns).",
    ),
    ("--one-ask", "", ONE_ASK),
];
const ONE_ASK: &str = "Keep one ask per ticket: refuse when a different ask is open, and stop when the ticket's pull request is the ask. Default: file alongside.";
const ANSWER: &[Flag] = &[
    ("--owner", "", "Required. Only the owner may answer."),
    (
        "--always",
        "",
        "After --owner: reuse this text or choice answer on matching questions.",
    ),
    ("--accept", "", "Accept a confirm question."),
    (
        "--pick",
        "OPTION...",
        "One exact choice or several for multi.",
    ),
    ("--text", "TEXT", "Write an answer for any kind."),
    ("--needs-evidence", "", "Ask for more evidence."),
    ("--not-now", "", "Set aside without ending the wait."),
];
const NEXT: &[Flag] = &[(
    "--next",
    "",
    "Next brief/message/report/review round (default 1).",
)];
const TICKET: &str = "Ticket details on a terminal; a JSON ticket when piped.";
const LIST: &str = "Ticket summaries on a terminal; a JSON array when piped.";
const QUESTION: &str = "Question and history on a terminal; a JSON question when piped.";
const QID: &str = "Use the question ID from docket question ls, not the ticket ID.";
const GROUP: &str = "Choose a subcommand below. See its help for arguments and output.";
const GROUP_OUT: &str = "Subcommand help is plain text on a terminal or when piped.";

macro_rules! command {
    ($job:ident, $path:literal, $purpose:expr, $syntax:literal, $details:expr, $flags:expr, [$($example:literal),+], $output:expr) => {
        Command { job: Job::$job, path: $path, purpose: $purpose, syntax: $syntax,
            details: $details, flags: $flags, examples: &[$($example),+], output: $output }
    };
}

pub(crate) static COMMANDS: &[Command] = &[
    command!(
        Read,
        "pull",
        "Check pull approvals and read requests for fixes.",
        "show <url> | record-gate | sent-back [url] | pair | unpair | verify-design | check-body",
        "Show checks the live pull for configured repositories. Sent-back reads local history.\nPair and unpair manage directed signed-approval pairings on this host.",
        &[],
        ["pull show \"$url\"", "pull show \"$url\" --json"],
        "Approval for the exact URL."
    ),
    command!(
        Read,
        "pull pair",
        "Inspect signed-approval pairings or check pairing readiness.",
        "[--list]",
        "Lists active and historical directed pairings and the host's Rule 1 isolation gate.\nStarting a new pairing fails closed until platform agent isolation and non-exportable\nhardware key providers are verified on both hosts.",
        &[(
            "--list",
            "",
            "List active and historical directed pairings on this host."
        )],
        ["pull pair --list", "pull pair --list --json"],
        "JSON object with gate_enabled, gate_reason and pairings list."
    ),
    command!(
        Write,
        "pull unpair",
        "Revoke a directed signed-approval pairing (owner only).",
        "<transcript-id> --epoch N --owner",
        "Stops new signed approvals for this pairing epoch at once while retaining\nhistorical verification keys so already-saved v2 receipts remain valid.\nAgents must never revoke pairings on real stores.",
        &[
            ("--epoch", "N", "Required. Positive pairing epoch number."),
            (
                "--owner",
                "",
                "Required. Only the owner may revoke a pairing."
            )
        ],
        [
            "pull unpair <transcript-id> --epoch 1 --owner",
            "pull unpair <transcript-id> --epoch 1 --owner --json"
        ],
        "Revoked pairing summary as text or JSON."
    ),
    command!(
        Read,
        "pull show",
        "Check whether the live pull request may merge.",
        "<url>",
        "Questions and legacy watch receipts are history only.\nReasons that allow a merge: owner_approved, approval_carried, type_personal, type_prototyping, settings_allowed, records_only. Use a reason only if the merge guards accept it.\nRefusals: blocked, review_skipped, release_branch, missing, stale, closed, unconfigured, unavailable, malformed, unsupported_version, wrong_pull, wrong_target, unrecorded, work_branch_unresolved, checks_missing, checks_pending, checks_failed, base_behind, not_owner, not_window, ambiguous.",
        &[],
        ["pull show \"$url\"", "pull show \"$url\" --json"],
        "version (1), pull, head, approved, approved_at (RFC 3339 UTC or null), and reason. approval_carried adds approved_head (the earlier approved commit); blocked adds blockers (open ticket IDs) and sets approved to false."
    ),
    command!(
        Write,
        "pull record-gate",
        "Record the result of checks run on one pull request head.",
        "<url> <head> <pass|fail> <command>...",
        "Run in the ticket repository after the checks. Supply the full live head SHA and quote each command separately. Commands are recorded, not run.\nCommit builds/<ticket>/gate-results.json with the ticket records, separately from the tested head. Pull show reads the main checkout's committed copy or the cached chore/<ticket>-records branch (latest round). Fetch the records branch on other machines. This does not approve the pull request.",
        &[],
        [
            "pull record-gate \"$url\" \"$head\" pass 'cargo test --locked'",
            "pull record-gate \"$url\" \"$head\" fail 'scripts/gate.sh'"
        ],
        "Path to the gate record relative to the checkout root."
    ),
    command!(
        Read,
        "pull verify-design",
        "Check a Design line against the current owner pick.",
        "<line>",
        "Quote the value after Design: as one argument: ticket question proposal option.\nReads main-checkout labels and local questions. Never approves a pull request.",
        &[],
        [
            "pull verify-design \"$line\"",
            "pull verify-design \"$line\" --json"
        ],
        "version, complete and gaps (subject, item, reason). Exit zero only if complete."
    ),
    command!(
        Read,
        "pull check-body",
        "Check a design pull request body against the selected changes.",
        "<file> <base> <head> <ticket>...",
        "Give full comparison SHAs and all build tickets, including unmarked ones.\nChecks local design evidence only. Does not fetch pictures or approve a merge.",
        &[],
        [
            "pull check-body pr.md \"$base\" \"$head\" app-1",
            "pull check-body pr.md \"$base\" \"$head\" app-1 app-2 --json"
        ],
        "version, complete and gaps (subject, item, reason). Exit zero only if complete."
    ),
    command!(
        Read,
        "pull sent-back",
        "List requests for fixes, optionally for one pull request.",
        "[url]",
        "Newest first, one record per pull URL and head. Never approval.",
        &[],
        ["pull sent-back", "pull sent-back \"$url\" --json"],
        "Pull URL, head, time, conflicts, failed checks and delivery."
    ),
    command!(
        Read,
        "coordinator",
        "Find the live coordinator for each configured repo.",
        "",
        "Checks role=coordinator in the checkout and role=global-coordinator for coverage. Addresses in config are deprecated fallbacks. Covered repos have global_address, not address.",
        &[],
        ["coordinator", "coordinator --json"],
        "Checkout paths mapped to source and address or failure details."
    ),
    command!(
        Read,
        "column",
        "Preview, switch or record a wait on the saved board.",
        "preview | switch | wait | clear",
        GROUP,
        &[],
        ["column preview", "column preview --json"],
        GROUP_OUT
    ),
    command!(
        Read,
        "column preview",
        "Preview the migration to saved ticket columns.",
        "",
        "Proposes one column per ticket and lists uncertain cases. Does not save moves or change legacy records.",
        &[],
        ["column preview", "column preview --json"],
        "tickets: one proposal per card, with reason and evidence; uncertain: cases to resolve before switching."
    ),
    command!(
        Write,
        "column switch",
        "Switch this project to the saved board (one-way).",
        "<preview-file> --owner --legacy-stopped [--resolve <file>]",
        "In the main checkout, save column preview --json before switching. Stop all legacy launchers for the project, including old windows, and let pending launches settle. The command rechecks the preview. Resolve every uncertain card in a JSON object mapping ticket IDs to columns. Do not run an older launcher after switching.",
        &[
            (
                "--owner",
                "",
                "Required. The owner decides whether to switch."
            ),
            (
                "--legacy-stopped",
                "",
                "Required. Confirm the old launchers are stopped."
            ),
            (
                "--resolve",
                "<file>",
                "JSON object of owner resolutions, one for each uncertain card."
            )
        ],
        [
            "column switch preview.json --owner --legacy-stopped",
            "column switch preview.json --owner --legacy-stopped --resolve answers.json"
        ],
        "The board cutover record to commit. Questions, merge receipts and build history are unchanged."
    ),
    command!(
        Write,
        "column wait",
        "Move a scheduled card to Blocked.",
        "<ticket> --reason <text> [--waits-on <id>]",
        "Record what stops the next action. Use a public reason; details committed with the card are not private.",
        &[
            ("--reason", "<text>", "Public reason for the wait."),
            (
                "--waits-on",
                "<id>",
                "Optional question, step, or dependency ID."
            )
        ],
        [
            "column wait app-1 --reason 'Waiting for test hardware'",
            "column wait app-1 --reason 'Waiting for a decision' --waits-on app-q-0123456789abcdef"
        ],
        "The updated card move."
    ),
    command!(
        Write,
        "column clear",
        "Clear a coordinator's recorded wait.",
        "<ticket>",
        "Return a Blocked card to Ready after verifying the wait has cleared. A pull approval is never cleared by this command.",
        &[],
        ["column clear app-1", "column clear app-1 --json"],
        "The updated card move."
    ),
    command!(
        Read,
        "ticket-state",
        "Read the state of every open ticket.",
        "[--all-projects]",
        "Reads this checkout's tickets, or all configured projects. Includes Backlog, where tickets have no state. Does not check pull requests, rank slots or write records.",
        &[(
            "--all-projects",
            "",
            "Read every configured project; works outside a checkout."
        )],
        ["ticket-state", "ticket-state --all-projects --json"],
        "Observation time, Herdr availability and projects with ticket state, reason, cause, start time and age. Missing facts are null."
    ),
    command!(
        Read,
        "stalled",
        "List Go tickets with no visible progress.",
        "",
        "Groups stalled work under its blocker. Missing terminal or pull request data is reported, not fatal. Stalled tickets do not change the exit code.",
        &[SCOPE],
        ["stalled", "stalled --json"],
        "tickets: open non-epic Go tickets and paused work, with id, title and accounted.kind. A pause gives its source ticket and completion condition; it never counts as stalled. skipped: unavailable reads."
    ),
    command!(
        Read,
        "branch",
        "Show the branch to target for work in this checkout.",
        "",
        "If the ticket main checkout's committed docket.toml sets code_repo, uses its required work_branch and the linked checkout's cached origin refs. Otherwise uses work_branch from the cached default branch's docket.toml or the owner's docket work-branch registration, or the default branch if neither is set. Refuses when both are set and differ, or when the work branch is missing from cached origin. Never fetches.",
        &[],
        ["branch", "branch --json"],
        "JSON includes work_branch, default_branch, warnings, and any work_branch_epic, work_branch_until and release_branches set in docket.toml. Linked projects also return code_repo, the absolute checkout path."
    ),
    command!(
        Read,
        "capacity",
        "Check build slots before dispatching go work.",
        "",
        "Counts each primary ticket once. The global limit is the machine's total builds: each unparked project has one guaranteed slot inside it. Without a total or a live Herdr count, no tickets can start. The owner sets the total in Builds or with capacity set.",
        &[],
        ["capacity", "capacity --json"],
        "Total, guaranteed and shared builds (shared = total minus unparked projects, never below zero), global and repo limits, running counts (with --self builds), IDs, remaining slots, free slots (total minus running and live grants), next go IDs, grants, waits and ungranted runs."
    ),
    command!(
        Read,
        "capacity report",
        "Report slot waits and idle time from the wait history.",
        "[--since <time>] [--until <time>] [--by-project]",
        "Read the machine's wait history without writing to it. With no time bounds, report the whole history. A wait counts at its grant and Go to start counts at its start; their durations can begin before --since. Idle is machine-wide time with a free slot and work waiting, clipped to the window between recorded observations. Time before any grant records a total is unmeasured. Median is the middle value (mean of the two middle values when even); p90 is nearest rank.",
        &[
            (
                "--since",
                "TIME",
                "Inclusive start, as an RFC 3339 timestamp."
            ),
            (
                "--until",
                "TIME",
                "Exclusive end, as an RFC 3339 timestamp."
            ),
            (
                "--by-project",
                "",
                "Also pool samples across each project's job kinds. Show the first qualifying start per ticket, with both Go and start in range."
            ),
        ],
        [
            "capacity report",
            "capacity report --since 2026-12-20T16:01:42Z --until 2026-12-27T16:01:42Z --by-project --json"
        ],
        "Wait and Go to start count, median and p90 by project and job kind; machine-wide idle and unmeasured time. With --by-project, also project totals and first-start statistics. JSON gives whole seconds and groups recorded notice results by grant, filtering them by their recording time."
    ),
    command!(
        Connect,
        "connect",
        "Connect foreman to docket.",
        "[--schema] | end <ticket> --reason <text>",
        "Exchange JSON lines over standard input and output. With --schema, print the protocol without connecting.",
        &[("--schema", "", "Print the versioned JSON Schema.")],
        ["connect", "connect --schema"],
        "One JSON message per line, or the JSON Schema."
    ),
    command!(
        Write,
        "connect end",
        "End a disconnected Foreman run for manual takeover.",
        "<ticket> --reason <text>",
        "Run from the ticket checkout in a live owner or coordinator Herdr terminal, after confirming the Foreman workers have stopped. This ends the ledger run, not its workers. It leaves the ticket and Go unchanged.",
        &[("--reason", "TEXT", "Record why the run ended.")],
        [
            "connect end app-1 --reason 'Foreman retired'",
            "connect end app-1 --reason 'Taking over by hand' --json"
        ],
        "Ended run ID."
    ),
    command!(
        Read,
        "contract",
        "Print the versioned contract for Docket's consumers.",
        "--json",
        "Works outside a checkout. Gives the consumer declaration paths, pickup values, guard settings keys and dispatch JSON fields.",
        &[],
        ["contract --json", "contract --json | jq .version"],
        "The installed Docket's contract as JSON."
    ),
    command!(
        Read,
        "ready",
        "Find unblocked work in priority order.",
        "[options]",
        "New work qualifies when it is open, not paused, and has no unfinished blockers or closed parent. Epics are containers, not builds.\nFilters match exactly and default to all eligible tickets.\nTickets labelled design need a pictured owner pick. Plain ready omits them until then. With --go, JSON reports pickup needs_design and why. It also reports paused work (even blocked or unapproved), its source ticket or epic, and its completion condition.",
        &[
            STATUS,
            TYPE,
            SCOPE,
            (
                "--unmarked",
                "",
                "Legacy work without Go or Backlog. Should be empty; see park-unmarked."
            ),
            (
                "--go",
                "",
                "Approved work, including via an epic, plus owner pauses. JSON includes pickup and any pause."
            ),
            (
                "--unclaimed",
                "",
                "With --go, omit pauses, known builds, holds, design waits, owner waits and slot waits. Check capacity and pull requests separately."
            )
        ],
        ["ready", "ready --type bug", "ready --go --json"],
        LIST
    ),
    command!(
        Read,
        "ls",
        "List tickets, including closed ones.",
        "[options]",
        "Filters match exactly. Omit both to list all tickets by ID.",
        &[
            STATUS,
            TYPE,
            (
                "--ages",
                "",
                "Include age facts in ID order. See docket help ages."
            )
        ],
        [
            "ls --status in_progress",
            "ls --type=bug --status=open",
            "ls --json --ages"
        ],
        LIST
    ),
    command!(
        Read,
        "ages",
        "List ticket age and idle days, longest idle first.",
        "[options]",
        "Includes closed tickets. Age counts days since created; idle counts days\nsince the last commit to the ticket file. Sorting and --idle-over use\nthat raw idle value. Unknown idle sorts last.\nEFFECTIVE (effective_idle_days) is the triage idle count. With one\ncommit it counts from the last note or, without a note, creation.\nBASIS (idle_basis) is commit, note or created.\nJSON also adds age_days, idle_days, last_commit, commits, last_note (last dated\nNotes bullet), status_since, ready and dirty (file differs from HEAD).\nUnavailable facts are null, including Git facts for shallow or untracked\ntickets. An imported status without a known start has no status_since.",
        &[
            STATUS,
            (
                "--idle-over",
                "N",
                "Only tickets idle more than N days (N >= 0)."
            ),
            (
                "--today",
                "YYYY-MM-DD",
                "Count days to this date (default: local today)."
            )
        ],
        [
            "ages",
            "ages --status open --idle-over 13",
            "ages --today 2026-12-13 --json"
        ],
        "Table on a terminal; a JSON array when piped. - means unknown."
    ),
    command!(
        Read,
        "show",
        "Read one ticket and its notes.",
        "<id>",
        "Use a ticket ID from docket ls. JSON includes proposal_complete, visual (no, yes or specified) and\nvisual_quote (the quoted words or null). These are not approval decisions.",
        &[],
        ["show app-1", "show app-1.2 --json"],
        TICKET
    ),
    command!(
        Read,
        "tree",
        "Show parent and child tickets.",
        "[id]",
        "Start at a ticket ID. Omit it to show all roots.",
        &[],
        ["tree", "tree app-1"],
        "Indented tickets on a terminal; a JSON tree (all roots: array) when piped."
    ),
    command!(
        Read,
        "graph",
        "Show dependencies by epic.",
        "[epic]",
        "Pass an epic ticket ID or omit it for all epics.",
        &[],
        ["graph", "graph app-1 --json"],
        "Nodes and edges on a terminal; a JSON graph when piped."
    ),
    command!(
        Read,
        "check",
        "Validate tickets and document paths.",
        "[--all] [--clean-closed ID]",
        "Checks all working-tree tickets, their links and cycles. By default checks\nstaged .md and .html additions and legacy folders. New documents in legacy\nfolders are refused even before staging.\nBuild folder IDs must have ticket syntax; the ticket need not exist.\nExample: touch builds/app-1/report-r1.md in an existing build folder,\nthen run docket check --all. Expect (exit 2):\nbuilds/app-1/report-r1.md: not a document layout path\nRename it to report.md for round one.",
        &[
            (
                "--all",
                "",
                "Check tracked and non-ignored untracked paths on disk."
            ),
            (
                "--clean-closed",
                "ID",
                "Coordinators only: once the ticket is\n                          closed in the main checkout, run there to remove\n                          only its stale Go mark."
            ),
            (
                "--clean-go",
                "",
                "Delete Go marks for closed or missing tickets in the main checkout."
            ),
            ("--owner", "", "Required for --clean-go.")
        ],
        ["check", "check --all"],
        "Terminal: confirmation or diagnostics on stderr. Pipe: JSON report."
    ),
    command!(
        Write,
        "repo",
        "Add a checkout or request a place in the window.",
        "add --owner | request | status | review-routing | rules | withdraw",
        "Run in the checkout. Only the owner can add it.",
        &[],
        ["repo add --owner", "repo request", "repo status"],
        "Setup report or request status."
    ),
    command!(
        Write,
        "repo add",
        "Add this checkout to the local config (owner only).",
        "--owner",
        "Create missing config and run docket check. Agents use docket repo request.",
        &[(
            "--owner",
            "",
            "Required. Only the owner may add a checkout."
        )],
        ["repo add --owner", "repo add --owner --json"],
        "Checkout, config path, whether added and check report."
    ),
    command!(
        Write,
        "repo request",
        "Ask the owner to add this checkout.",
        "",
        "Run docket check first. The owner reviews the path in the window.",
        &[],
        ["repo request", "repo request --json"],
        "Request status and next steps."
    ),
    command!(
        Read,
        "repo status",
        "Check this checkout's request without changing it.",
        "",
        "Added means the owner lists the repo in config.",
        &[],
        ["repo status", "repo status --json"],
        "none, Requested, Added, Declined or Withdrawn."
    ),
    command!(
        Read,
        "repo review-routing",
        "Read this project's build review route before opening a pull request.",
        "",
        "Reads owner project settings and the shared factory's cached default branch.\nDoes not fetch or look up a pull request.",
        &[],
        ["repo review-routing", "repo review-routing --json"],
        "Project type and whether review is required. JSON uses null for unknown values."
    ),
    command!(
        Read,
        "repo rules",
        "Say which stages and approvals apply to a ticket, and which rule decided each.",
        "<ticket> [--pull <url>]",
        "Reads the project's type and the shared factory's cached default branch, then the ticket. With --pull, also reads the open pull request's changes and evidence at its head; a pull request that cannot be read counts every fact as a match, so the owner's Approve is asked for. Reads no settings file. Run in the project's checkout.",
        &[("--pull", "URL", "An open pull request of this project.")],
        [
            "repo rules docket-1",
            "repo rules docket-1 --pull \"$url\" --json"
        ],
        "Project type, the ticket's facts, how it starts, each stage with whether it applies and its rule, and the approval: whether the owner's Approve is needed, every rule that asks for it, and what a merge without the owner would rest on. JSON has version 1 and a null answer when the project's rules cannot be read."
    ),
    command!(
        Write,
        "repo withdraw",
        "Withdraw this checkout's pending request.",
        "",
        "Does not remove configured repos.",
        &[],
        ["repo withdraw", "repo withdraw --json"],
        "Request status."
    ),
    command!(
        Write,
        "registry",
        "Manage the local project registry.",
        "adopt",
        GROUP,
        &[],
        ["registry adopt", "registry adopt --help"],
        GROUP_OUT
    ),
    command!(
        Write,
        "registry adopt",
        "Copy Foreman's project registry into Docket's.",
        "",
        "Copy foreman.toml to projects.toml and foreman.local.toml to projects.local.toml\nif present. Existing Docket files are skipped. Foreman's files are left alone.\nWorks outside a checkout.",
        &[],
        ["registry adopt", "registry adopt --json"],
        "Copied and skipped file names as text, or JSON when piped."
    ),
    command!(
        Write,
        "init",
        "Create tickets/ and docket.toml.",
        "[--prefix P | --adopt]",
        "For a new Git checkout, use --prefix. Start with a lowercase ASCII\nletter, then use lowercase letters, digits or underscores.\nFor existing tickets/ use --adopt. Empty or mixed sets of IDs are\nrefused. Neither mode overwrites docket.toml.",
        &[
            ("--prefix", "P", "Ticket ID prefix. Default: app."),
            (
                "--adopt",
                "",
                "Keep existing tickets/ and infer one prefix from ticket IDs. Then run docket check and docket repo request."
            )
        ],
        ["init", "init --prefix demo", "init --adopt"],
        "Created paths and prefix as text, or JSON when piped."
    ),
    command!(
        Write,
        "new",
        "Create a ticket.",
        "<title> --body TEXT [options]",
        "New Git repo? Run docket init --prefix app first.\nQuote a multiword title or supply --title instead. Defaults: task, priority 2.\nOrdinary filing inherits Go from an approved epic; otherwise starts in Backlog.\nFor one new non-epic ticket, --owner-request starts work approved from your\nmessage. Pickup waits 30 seconds. Requires HC_TERMINAL_ID. Dotfiles must allow\nonly a live role=owner-chat session in its own main checkout, never a coordinator\nor build. Docket cannot verify the quote.\nUse the headings below in order before ## Notes. Bugs and chores need only\nFor you, How to check and Visual change. Other types need all seven.\nFor visual changes (including copy), answer Yes with design in --labels.\nIf the owner specified the look, write Specified followed by their words\non one or more lines starting with '> '. This skips mockups, not approval.\nFor no visible change, write No. Only Yes takes the design label.",
        fields!(
            (
                "--owner-request",
                "TEXT",
                "Quote the owner's direct message exactly. Creation only."
            ),
            PICTURE,
            (
                "--provenance",
                "JSON",
                "Who raised it, from what, when. Creation only; omit if unknown. Keys: raised_by, source_kind (owner_chat, inbox_message, build_report, ticket), source_ref (optional: turn id, message id, repo-relative report path, ticket id), raised_at (UTC, e.g. 2026-12-16T15:20:00Z)."
            )
        ),
        [
            "new 'Fix search' --type bug --body '## For you\nSearch finds archived notes.\n## Why now\nPast decisions are hard to find.\n## Touches\nSearch index.\n## Leaves alone\nSorting.\n## How to check\nArchive a note and find it by title.\n## Risk or cost\nMore disk space.\n## Visual change\nNo'",
            "new --title 'Index notes' --parent app-1 --body \"$(cat proposal.md)\""
        ],
        TICKET
    ),
    command!(
        Write,
        "update",
        "Change ticket fields or start work.",
        "<id> [options]",
        "Give a ticket ID. Omitted fields stay unchanged. Lists replace the old\nlist; pass '' to clear one. Use close to record a reason.\nFor required headings and Visual change answers, see docket new --help.",
        FIELDS,
        [
            "update app-1 --status in_progress",
            "update app-1 --labels cli,docs"
        ],
        TICKET
    ),
    command!(
        Write,
        "attach",
        "Attach defect pictures to a ticket.",
        "<id> --picture REF [--picture REF ...]",
        "Use a same-project pr-assets PNG URL pinned to a full commit, or a relative\nPNG in git-ignored evidence for a project that keeps evidence local.",
        &[PICTURE],
        [
            "attach app-1 --picture builds/app-1/evidence/defect.png",
            "attach app-1 --picture builds/app-1/evidence/wide.png --picture builds/app-1/evidence/narrow.png"
        ],
        TICKET
    ),
    command!(
        Write,
        "note",
        "Append a dated note.",
        "<id> <text> [options]",
        "Give a ticket ID and the note as one quoted argument.",
        &[(
            "--actor",
            "NAME",
            "Author. Defaults to DOCKET_ACTOR, then user."
        )],
        [
            "note app-1 'Tests pass'",
            "note app-1 'Reviewed' --actor sam"
        ],
        TICKET
    ),
    command!(
        Read,
        "instruction",
        "Record and read build instructions.",
        "new | outcome | stop | resume | status | pending | check | abandon | list",
        "Ordinary and stop instructions are ticket notes; abandon needs the owner in Questions. Docket never retires the build.",
        &[],
        ["instruction --help", "instruction pending --json"],
        "JSON instruction records."
    ),
    command!(
        Write,
        "instruction abandon",
        "Ask the owner whether to abandon the current build.",
        "TICKET --reason TEXT [--json]",
        "Run in the main checkout. Only accepting the question authorizes abandonment.",
        &[(
            "--reason",
            "TEXT",
            "Required. Why you are asking to abandon the build."
        )],
        [
            "instruction abandon app-1 --reason 'Scope changed' --json",
            "instruction abandon app-2 --reason 'No longer needed'"
        ],
        "A JSON object with the question id."
    ),
    command!(
        Read,
        "instruction list",
        "Read typed instructions (currently abandon).",
        "[TICKET] [--json]",
        "Run in the main checkout. Omit TICKET to read all accepted and handled instructions.",
        &[],
        ["instruction list --json", "instruction list app-1 --json"],
        "A JSON array of instruction records."
    ),
    command!(
        Write,
        "instruction outcome",
        "Record that a typed instruction was handled.",
        "ID --acceptance TOKEN --detail TEXT | TICKET ID seen|acting|paused|done --evidence TEXT [--actor NAME] [--json]",
        "Run in the main checkout. With one word it records an abandon outcome once, after verifying the result. With TICKET ID STATUS it moves an ordinary instruction: seen then acting then done or paused; after paused only lookup evidence (starting 'lookup ') reconciles it. A done resume releases the stop hold. This does not run the instruction.",
        &[
            (
                "--acceptance",
                "TOKEN",
                "Abandon. Copy acceptance from instruction list."
            ),
            ("--detail", "TEXT", "Abandon. What the runner verified."),
            ("--evidence", "TEXT", "Ordinary. What was seen or done."),
            (
                "--actor",
                "NAME",
                "Ordinary. Author. Defaults to DOCKET_ACTOR, then user."
            )
        ],
        [
            "instruction outcome --help",
            "instruction outcome app-q-0123456789abcdef --acceptance '2026-12-21T12:00:00Z#1' --detail 'Retirement confirmed' --json",
            "instruction outcome app-1 0123456789ab acting --evidence 'editing now'"
        ],
        "Abandon: one JSON instruction record with state handled. Ordinary: id, ticket, status, written and released."
    ),
    command!(
        Write,
        "instruction new",
        "Record an ordinary or stop instruction as a ticket note.",
        "TICKET --text TEXT [--stop --round N --terminal tID] [--actor NAME] [--json]",
        "Run in the main checkout. The note is [instruction ID] TEXT, the form instruct.py writes. A stop adds its round and terminal.",
        &[
            ("--text", "TEXT", "Required. The instruction."),
            ("--stop", "", "Record a stop instruction."),
            ("--round", "N", "Stop. The build round."),
            ("--terminal", "tID", "Stop. The build terminal."),
            (
                "--actor",
                "NAME",
                "Author. Defaults to DOCKET_ACTOR, then user."
            )
        ],
        [
            "instruction new app-1 --text 'use the new flag' --json",
            "instruction new app-1 --stop --round 2 --terminal t12 --text 'stop now'"
        ],
        "A JSON object with the instruction id and ticket."
    ),
    command!(
        Write,
        "instruction stop",
        "Move a stop instruction through its lifecycle.",
        "TICKET ID acting|paused|done --evidence TEXT [--actor NAME] [--json]",
        "Run in the main checkout. Records the transition only; the interrupt and the hold stay with the dispatcher. After a stop, only an explicit resume completes work.",
        &[
            ("--evidence", "TEXT", "Required. What was seen or done."),
            (
                "--actor",
                "NAME",
                "Author. Defaults to DOCKET_ACTOR, then user."
            )
        ],
        [
            "instruction stop app-1 0123456789ab acting --evidence 'interrupting t12'",
            "instruction stop app-1 0123456789ab done --evidence 'interrupted t12'"
        ],
        "A JSON object with id, ticket, status, written and released."
    ),
    command!(
        Write,
        "instruction resume",
        "Record the explicit resume that ends a stop.",
        "TICKET [--actor NAME] [--json]",
        "Run in the main checkout. Records an ordinary instruction 'resume TICKET'; mark it done with instruction outcome.",
        &[(
            "--actor",
            "NAME",
            "Author. Defaults to DOCKET_ACTOR, then user."
        )],
        [
            "instruction resume app-1",
            "instruction resume app-1 --json"
        ],
        "A JSON object with the instruction id and ticket."
    ),
    command!(
        Read,
        "instruction status",
        "Read every ordinary and stop instruction on a ticket.",
        "TICKET [--json]",
        "Run in the main checkout. Rows come in note order; a stop shows whether it is still binding.",
        &[],
        [
            "instruction status app-1",
            "instruction status app-1 --json"
        ],
        "A JSON array of id, kind, status, round, terminal, order, created_order and binding."
    ),
    command!(
        Read,
        "instruction pending",
        "Read every instruction not yet done on an open ticket.",
        "[--json]",
        "Run in the main checkout. Any unreadable ticket fails the whole read.",
        &[],
        ["instruction pending", "instruction pending --json"],
        "A JSON array of id, ticket and kind."
    ),
    command!(
        Read,
        "instruction check",
        "Refuse a submission while a stop is binding.",
        "TICKET... [--json]",
        "Run in the main checkout. Exits nonzero and names the stop.",
        &[],
        [
            "instruction check app-1",
            "instruction check app-1 app-2 --json"
        ],
        "ok, or the refusal."
    ),
    command!(
        Write,
        "close",
        "Close a ticket with a reason.",
        "<id> --reason <text>",
        "Give the ticket ID you verified.",
        &[("--reason", "TEXT", "Required. Nonblank reason for closing.")],
        [
            "close app-1 --reason 'Shipped in v2'",
            "close app-2 --reason 'Duplicate of app-1'"
        ],
        TICKET
    ),
    command!(
        Write,
        "reopen",
        "Return a ticket to open.",
        "<id>",
        "Give the ticket ID to reopen.",
        &[],
        ["reopen app-1", "reopen app-1.2 --json"],
        TICKET
    ),
    command!(
        Write,
        "park",
        "Park this project (owner only).",
        "--owner",
        "Pause new work and notices. Running builds and pull requests stay.",
        &[("--owner", "", "Required. Agents must not park projects.")],
        ["park --owner", "park --owner --json"],
        "True if parked."
    ),
    command!(
        Write,
        "unpark",
        "Bring back this project (owner only).",
        "--owner",
        "Restore shortcuts, notices and new work.",
        &[(
            "--owner",
            "",
            "Required. Agents must not bring back projects."
        )],
        ["unpark --owner", "unpark --owner --json"],
        "True if parked."
    ),
    command!(
        Read,
        "model-defaults",
        "Show or set defaults for new sessions on this machine.",
        "show | set",
        "Applies across projects. Running sessions keep their current model.",
        &[],
        ["model-defaults show", "model-defaults show --json"],
        "The saved choices for builds, coordinators and chats."
    ),
    command!(
        Read,
        "model-defaults show",
        "Show the machine's saved model defaults.",
        "",
        "JSON also includes the model that would start next for each session kind.",
        &[],
        ["model-defaults show", "model-defaults show --json"],
        "Saved choices and, in JSON, availability and next models."
    ),
    command!(
        Write,
        "model-defaults set",
        "Set the machine's model defaults (owner only).",
        "<builds=MODEL|coordinators=MODEL|chats=MODEL>... --owner",
        "Uses provider/model for Pi, claude:model for Claude Code, agy:model for Antigravity, codex:model for Codex CLI, and automatic for separate owner and issue chat choices. Only models this machine can start for that kind may be selected. All changes are saved together.",
        &[(
            "--owner",
            "",
            "Required. Agents must not change model defaults."
        )],
        [
            "model-defaults set chats=automatic --owner",
            "model-defaults set builds=openai-codex/gpt-6.2-sol --owner --json"
        ],
        "The saved choices."
    ),
    command!(
        Read,
        "settings",
        "Show, change, preview, save and restore this project's settings (owner only to change).",
        "show | history | change | preview | save | discard | restore | resolve | template-update | rule-copy | connect | sync | sync-status | local",
        "Settings start from a template and record only what differs. A change is staged, previewed and saved. Shared projects can sync through the owner's private Git repository. Settings for projects registered only on this machine, and machine exceptions, stay local. Saving does not change how a project behaves on a machine until it follows settings there.",
        &[],
        ["settings show", "settings history --json"],
        "The project's settings, or the state of its edits."
    ),
    command!(
        Read,
        "settings show",
        "Show this project's saved settings beside its template's values.",
        "",
        "Shows the template and its version, each setting with the template's value where it differs, custom steps and any unsaved changes. When the stored settings can't be read it shows the last good copy and its age; with no copy, everything needs Approve. Reads only.",
        &[],
        ["settings show", "settings show --json"],
        "Phase (viewing, unsaved, preview, cant_read), saved version, template, settings, last good copy, and which settings are in force."
    ),
    command!(
        Read,
        "settings history",
        "List every saved version with who, when and why.",
        "",
        "Oldest first. A version that went back to an earlier one says which.",
        &[],
        ["settings history", "settings history --json"],
        "Version, time, who, why and the version it restored."
    ),
    command!(
        Write,
        "settings change",
        "Stage changes to this project's settings (owner only).",
        "<setting=value>... --owner",
        "Settings: go (every_ticket|epics|bugs_and_chores), design_pick (owner|agent), design, review, try_it, approve (always|risky|never), install (always|risky|never), visual_skips_review (true|false), checklist (visual,hard_to_undo,named_folders,new_dependency,size or none), size_over (lines or none), template (production|personal|prototyping). A value of template puts the template's own value back. Changes stay unsaved until previewed and saved; discard drops them.",
        &[("--owner", "", "Required. Agents must not change settings.")],
        [
            "settings change approve=risky --owner",
            "settings change review=never try_it=risky --owner"
        ],
        "The phase after the change."
    ),
    command!(
        Write,
        "settings preview",
        "Preview the staged changes against the saved settings (owner only).",
        "--owner",
        "Splits the changes into stricter (starts now) and looser (only for builds that start later). A change whose direction is not obvious counts as looser. Names builds that hold a rule copy. A save writes exactly this preview.",
        &[("--owner", "", "Required. Agents must not change settings.")],
        [
            "settings preview --owner",
            "settings preview --owner --json"
        ],
        "Stricter and looser lines, and the effect on builds and pull requests."
    ),
    command!(
        Write,
        "settings save",
        "Save the previewed settings as a new version (owner only).",
        "[--why <text>] --owner",
        "Writes exactly what the last preview showed. Refused without a preview, with changes made since, and while the settings can't be read. If the saved settings changed since the preview, nothing is written, a new preview is shown and the exit code is 1.",
        &[
            ("--why", "TEXT", "Why, kept in the history."),
            ("--owner", "", "Required. Agents must not change settings.")
        ],
        [
            "settings save --owner",
            "settings save --why 'trial' --owner"
        ],
        "The new version number."
    ),
    command!(
        Write,
        "settings discard",
        "Drop the staged changes (owner only).",
        "--owner",
        "The only way to lose staged changes besides saving them.",
        &[("--owner", "", "Required. Agents must not change settings.")],
        [
            "settings discard --owner",
            "settings discard --owner --json"
        ],
        "The phase after the discard."
    ),
    command!(
        Write,
        "settings restore",
        "Go back to an earlier version, as a new change (owner only).",
        "<version> --owner",
        "Stages that version's settings and previews them. Saving writes a new version that says which one it restored; no version is rewritten. Refused with unsaved changes.",
        &[("--owner", "", "Required. Agents must not change settings.")],
        [
            "settings restore 1 --owner",
            "settings restore 2 --owner --json"
        ],
        "The preview of going back."
    ),
    command!(
        Write,
        "settings resolve",
        "Choose which value to keep after settings changed elsewhere (owner only).",
        "(<setting> <mine|elsewhere> | <version> <setting> <first|second>) --owner",
        "Use mine or elsewhere to update a local preview without saving. For a two-machine disagreement, use the version, setting key and side from settings sync-status. A stale question is refused. Until a choice is saved, the stricter rules apply to the overlap.",
        &[("--owner", "", "Required. Agents must not change settings.")],
        [
            "settings resolve approve mine --owner",
            "settings resolve 3 approve second --owner --json"
        ],
        "A new local preview or the updated sync status."
    ),
    command!(
        Write,
        "settings template-update",
        "Preview moving to a newer version of this project's template (owner only).",
        "--owner",
        "Keeps settings you set yourself. Nothing changes until settings save. Refused with unsaved edits or when no newer version is shipped.",
        &[("--owner", "", "Required. Agents must not change settings.")],
        [
            "settings template-update --owner",
            "settings template-update --owner --json"
        ],
        "The affected project, settings that stay, and a preview of the update."
    ),
    command!(
        Write,
        "settings rule-copy",
        "Save a build's copy of the rules, once.",
        "<ticket>",
        "Run at build start. Copies the saved settings (or the last good copy when they can't be read) to a place agents cannot edit. An existing copy is never replaced. With no readable settings and no last good copy there is no copy, and every merge for the build needs the owner's Approve.",
        &[],
        [
            "settings rule-copy docket-1",
            "settings rule-copy docket-1 --json"
        ],
        "Whether a copy was written or existed, its source and settings version."
    ),
    command!(
        Read,
        "ticket-rules",
        "Read or change the rules for one ticket.",
        "show | set | clear",
        "Only projects that follow project settings use ticket exceptions.",
        &[],
        [
            "ticket-rules show docket-1",
            "ticket-rules set docket-1 review=always"
        ],
        "The ticket and its saved exceptions."
    ),
    command!(
        Read,
        "ticket-rules show",
        "Show this ticket's exceptions.",
        "<ticket>",
        "Shows each saved rule, its direction and who set it.",
        &[],
        [
            "ticket-rules show docket-1",
            "ticket-rules show docket-1 --json"
        ],
        "The ticket and its saved exceptions."
    ),
    command!(
        Write,
        "ticket-rules set",
        "Save an exception for this ticket.",
        "<ticket> <setting=value> [--owner]",
        "Settings: go (every_ticket|epics|bugs_and_chores), design, review, try_it, approve (always|risky|never). Only the owner can make a rule looser. An exception takes effect immediately, including for a running build.",
        &[("--owner", "", "Required to make a rule looser.")],
        [
            "ticket-rules set docket-1 review=always",
            "ticket-rules set docket-1 approve=never --owner"
        ],
        "The ticket and its saved exceptions."
    ),
    command!(
        Write,
        "ticket-rules clear",
        "Put back this ticket's project rule (owner only).",
        "<ticket> <setting> --owner",
        "Removes the ticket exception. Other rules are unchanged.",
        &[(
            "--owner",
            "",
            "Required. Agents must not clear ticket rules."
        )],
        [
            "ticket-rules clear docket-1 approve --owner",
            "ticket-rules clear docket-1 review --owner --json"
        ],
        "The ticket and its remaining exceptions."
    ),
    command!(
        Write,
        "settings connect",
        "Connect this machine to the owner's private settings repository.",
        "<private-git-url> <machine-label> --owner",
        "Create an empty private Git repository first. Give each machine a different display label, and use the same repository on each. This command saves the connection only; use settings sync from a shared project to try it.",
        &[("--owner", "", "Required. Agents must not change settings.")],
        [
            "settings connect ssh://git@example.test/private-settings studio --owner",
            "settings connect ssh://git@example.test/private-settings laptop --owner --json"
        ],
        "Whether the connection was saved. Does not print the private URL."
    ),
    command!(
        Write,
        "settings sync",
        "Receive and publish this project's saved settings (owner only).",
        "--owner",
        "Retries sync without answering disagreements. A local-only project never publishes anything.",
        &[("--owner", "", "Required. Agents must not publish settings.")],
        ["settings sync --owner", "settings sync --owner --json"],
        "Sync status and any settings to decide."
    ),
    command!(
        Read,
        "settings sync-status",
        "Show whether settings reached your other machines.",
        "",
        "Reads only. Shows the saved status, each unanswered disagreement, and any last-good fallback after a failed fetch.",
        &[],
        ["settings sync-status", "settings sync-status --json"],
        "Version 1 status, with machine labels, both values, and the value in force for a disagreement."
    ),
    command!(
        Write,
        "settings local",
        "List, preview or save exceptions for this machine only (owner only).",
        "[<setting=value>...] [--save] --owner",
        "No arguments lists the current exceptions. Give setting=value to preview an exception, or setting=shared to remove one. Use --save separately to install the preview. Exceptions are never sent to other machines.",
        &[
            (
                "--owner",
                "",
                "Required. Agents must not change exceptions."
            ),
            ("--save", "", "Apply the last preview.")
        ],
        [
            "settings local --owner",
            "settings local approve=always --owner",
            "settings local --save --owner"
        ],
        "Local values or a preview of the changes."
    ),
    command!(
        Write,
        "project-type",
        "Set this project's merge type (owner only).",
        "<type> --owner",
        "Writes the type to this machine's project settings (projects.local.toml), which wins over projects.toml. Types are the ones the shared factory defines, plus production. A project with no type counts as production. Moving away from production lets agents merge its pull requests without Approve. Protected paths and one-way changes still need Approve. Agents must never change a type.",
        &[(
            "--owner",
            "",
            "Required. Agents must not change a project's type."
        )],
        [
            "project-type personal --owner",
            "project-type production --owner --json"
        ],
        "The type now in force and whether anything changed."
    ),
    command!(
        Write,
        "capacity set",
        "Set or clear the machine's total builds (owner only).",
        "<number> | --clear [--repo] --owner",
        "Same as build-limit: the global value is the total, and each unparked project's guaranteed slot is counted inside it. Agents must never change limits.",
        &[
            (
                "--repo",
                "",
                "Apply to the current repo instead of the total."
            ),
            ("--clear", "", "Remove this limit."),
            ("--owner", "", "Required. Only the owner may change limits.")
        ],
        ["capacity set 8 --owner", "capacity set --clear --owner"],
        "The updated total, or the repo limit with its prefix."
    ),
    command!(
        Write,
        "capacity order",
        "Set the project order that ranks waiting work (owner only).",
        "<project-root>... | --clear --owner",
        "Lists projects from the owner's docket config, top first. Projects not listed rank last in config order. Repeating a project or naming one that is not configured is refused. Agents must never change the order.",
        &[
            (
                "--clear",
                "",
                "Remove the order; every project ranks in config order."
            ),
            (
                "--owner",
                "",
                "Required. Only the owner may change the order."
            )
        ],
        [
            "capacity order ~/dev/utils/docket ~/dev/utils/skills --owner",
            "capacity order --clear --owner"
        ],
        "The saved order, top first."
    ),
    command!(
        Write,
        "slot",
        "Ask for, take or give back a build slot.",
        "<command>",
        GROUP,
        &[],
        ["slot ask app-1 fix_round", "slot self app-1"],
        GROUP_OUT
    ),
    command!(
        Write,
        "slot ask",
        "Queue a finishing job on a ticket whose build exists.",
        "<id> fix_round|resume|step_up|after_pick",
        "A fix round, resume, model step-up or the build after a design pick waits in the finishing tier, ahead of new starts. Refused unless a build exists: a logged start, an open build terminal or a build report. New starts and design rounds join by themselves. Start the job only when docket capacity lists its grant.",
        &[],
        ["slot ask app-1 fix_round", "slot ask app-1 resume --json"],
        "The job, with its grant and expiry or its place in line."
    ),
    command!(
        Write,
        "slot withdraw",
        "Take back a finishing slot ask before it starts.",
        "<id> fix_round|resume|step_up|after_pick",
        "Withdraw a matching finishing job from the queue or return its unused grant. After redeeming, use slot launch-failed for a launch that cannot start or slot release for a self build.",
        &[],
        [
            "slot withdraw app-1 fix_round",
            "slot withdraw app-1 resume --json"
        ],
        "The withdrawn job."
    ),
    command!(
        Write,
        "slot self",
        "Start a --self build on its ticket's live grant.",
        "<id>",
        "The coordinator's own build holds the slot as running until slot release, review or close. Refused without a live grant for the ticket.",
        &[],
        ["slot self app-1", "slot self app-1 --json"],
        "The running job."
    ),
    command!(
        Write,
        "slot redeem",
        "Consume one slot grant before launching.",
        "<id> <job> <grant-id> [--self]",
        "Use job and id from the grant in capacity --json. Start only after success. Carry launch.id as the Herdr docket.launch label. If launch.admission is present, start on its target tip. With --self the slot becomes running immediately.",
        &[("--self", "", "Take the grant as a self build.")],
        [
            "slot redeem app-1 new 42 --json",
            "slot redeem app-1 fix_round 42 --self --json"
        ],
        "The launch identity and, with collision enforcement, the checked target tip; or the running self build."
    ),
    command!(
        Write,
        "slot launch-failed",
        "Return a redeemed slot when no start can still occur.",
        "<id> <launch-id> [--reason <text>]",
        "Use only with positive proof that the launch did not start and cannot still start. A timeout, missing terminal or interrupted launcher is not proof. Never retry an uncertain launch as a new one.",
        &[(
            "--reason",
            "text",
            "Record why the launcher refused to start. On a scheduled card this is a public reason."
        )],
        [
            "slot launch-failed app-1 42",
            "slot launch-failed app-1 42 --json"
        ],
        "The job returned to waiting."
    ),
    command!(
        Write,
        "slot notice",
        "Record what happened to a grant notice or before launch.",
        "<grant-id> --result <result>",
        "Appends an observation for a grant in this machine's history, even after expiry or redemption. Delivered means the notice route accepted it; read means a coordinator's capacity read returned the grant. Recording does not take or give back a slot.",
        &[(
            "--result",
            "result",
            "One of delivered, refused, failed, not-routed, uncertain, read, launch-attempted, launch-refused."
        )],
        [
            "slot notice 42 --result delivered",
            "slot notice 42 --result read --json"
        ],
        "The grant ID, result and recording time."
    ),
    command!(
        Write,
        "slot release",
        "Give back a --self build's slot.",
        "<id>",
        "Frees the slot for the next waiting job. A later round on the ticket is a finishing job: ask for it.",
        &[],
        ["slot release app-1", "slot release app-1 --json"],
        "The freed job."
    ),
    command!(
        Write,
        "build-limit",
        "Set or clear a build limit (owner only).",
        "<number> | --clear [--repo] --owner",
        "Zero pauses dispatch. The global limit counts all builds. A repo limit also caps builds with this repo's ticket prefix. Agents must never change limits.",
        &[
            (
                "--repo",
                "",
                "Apply to the current repo instead of globally."
            ),
            ("--clear", "", "Remove this limit."),
            ("--owner", "", "Required. Only the owner may change limits.")
        ],
        [
            "build-limit 3 --owner",
            "build-limit --repo --clear --owner"
        ],
        "The updated limit and prefix (null for global)."
    ),
    command!(
        Write,
        "work-branch",
        "Register this project's work branch locally (owner only).",
        "<branch> | --clear --owner",
        "For a project whose default branch has no docket.toml naming its work branch yet. Shared by every checkout of this repo, never committed. The branch must be cached from origin. Linked projects keep work_branch in docket.toml. Agents must never change it.",
        &[
            ("--clear", "", "Remove the registration."),
            (
                "--owner",
                "",
                "Required. Only the owner may name the work branch."
            )
        ],
        ["work-branch staging --owner", "work-branch --clear --owner"],
        "The registered work_branch, or null when cleared."
    ),
    command!(
        Write,
        "park-unmarked",
        "Move all open tickets without Go to Backlog.",
        "",
        "Repair legacy tickets in the main checkout, including epics. Adds dated notes and never changes Go marks.",
        &[],
        ["park-unmarked", "park-unmarked --json"],
        "JSON array of parked ticket IDs."
    ),
    command!(
        Write,
        "triage",
        "List idle tickets or record an owner decision.",
        "--list | --backlog | <id> (still-wanted|park|bring-back|bring-back-epic|close-stale) --owner",
        "Run edits in the main checkout. Still wanted adds a note. Park adds a dated Backlog note. Bring-back requires an approved epic. Bring-back-epic restores a recorded epic park and names changed members it skipped.\nClose as stale refuses open children and active builds. Agents: scratch repos only.",
        &[
            ("--list", "", "Longest idle first, Backlog last."),
            ("--backlog", "", "List parked tickets, oldest first."),
            ("--reason", "TEXT", "Optional one-line reason for park."),
            ("--owner", "", "Required for edits.")
        ],
        [
            "triage --list",
            "triage app-1 park --owner",
            "triage app-1 bring-back-epic --owner"
        ],
        "JSON array of age facts or Backlog entries, the edited ticket, or restored IDs and skipped titles for bring-back-epic."
    ),
    command!(
        Write,
        "first",
        "Change the machine-wide First order without changing approval.",
        "<id> (add|earlier|later|remove) --owner",
        "Add puts a ticket or epic at the end of First and clears its own pause. Earlier and later move one place at a time. Run in the ticket's main checkout.",
        &[("--owner", "", "Required.")],
        ["first app-1 add --owner", "first app-1 earlier --owner"],
        "Ticket ID, First place and total (null if removed), and whether it resumed."
    ),
    command!(
        Write,
        "pause",
        "Pause new builds for a ticket or epic without changing approval.",
        "<id> [--until <ticket-id>] --owner",
        "A build that has begun carries on. Without --until, the pause lasts until you resume it.",
        &[
            ("--until", "ID", "Resume when this ticket or epic closes."),
            ("--owner", "", "Required.")
        ],
        ["pause app-1 --owner", "pause app-1 --until other-2 --owner"],
        "The saved pause record."
    ),
    command!(
        Write,
        "resume",
        "End the owner's pause on a ticket or epic.",
        "<id> --owner",
        "Use the ID where the pause was set. Approval and coordinator holds stay unchanged.",
        &[("--owner", "", "Required.")],
        ["resume app-1 --owner", "resume app-1 --owner --json"],
        "The resumed ticket or epic ID."
    ),
    command!(
        Write,
        "hold",
        "Record why approved work is waiting.",
        "<id> --reason <text> [--waits-on owner|instruction:<id>|condition:<auth|quota|harness>|until:<timestamp>|machine:<name>|parked-repo:<absolute-main-checkout>|<ticket-id>|<question-id>|<step-id>|<pull-request-url>] [--recheck <command>] [--reset-at <timestamp>] | --list",
        "Run in a Herdr session. Omit --waits-on for re-scope. A hold never changes approval.\nAn open question or step already accounts for the ticket. Use its ID to record why you wait without adding a step.\nFor approval, wait on the open pull request URL, not owner. After merge or close, run docket pull show <url> to clear the hold.\nFor an owner stop, use instruction:<id> (12 lowercase hex digits). This creates no step and has no time limit. Run docket release <ticket-id> on resume.\nFor a machine condition the coordinator clears itself, use condition:auth, condition:quota or condition:harness with --recheck and/or --reset-at (UTC RFC 3339 ending in Z). Docket records the recheck and reports clearable once --reset-at passes.\nTo wait for a date, use until:<timestamp> with a future UTC RFC 3339 timestamp, such as until:2099-01-01T00:00:00Z. At that time the hold reports as clearable; run docket release <ticket-id> to lift it.\nTo wait for a named machine, use machine:<name> with the exact name from hc machine ls. It does not expire; run docket release <ticket-id> to lift it.\nFor a parked project, use parked-repo:<absolute-main-checkout> with the exact path from docket coordinator --json. This creates no owner step and does not expire. When a coordinator read confirms the project is back, JSON reports ready_to_resume. Run docket release <ticket-id> to lift the hold.\nWith owner, --reason is shown to the owner as an instruction: what to do and what to expect.\nFor a command to copy, use docket step create --copy instead, with no hold.",
        &[
            ("--reason", "TEXT", "What needs to happen."),
            (
                "--waits-on",
                "TARGET",
                "owner, instruction:<id>, condition:<auth|quota|harness>, until:<UTC RFC 3339 timestamp>, machine:<name>, parked-repo:<absolute-main-checkout>, a ticket, question or step ID, or a GitHub pull request URL."
            ),
            (
                "--recheck",
                "COMMAND",
                "Command a coordinator or skill runs to recheck a condition hold."
            ),
            (
                "--reset-at",
                "TIMESTAMP",
                "UTC RFC 3339 timestamp ending in Z after which a condition hold reports as clearable."
            ),
            ("--list", "", "Show active holds.")
        ],
        ["hold app-1 --reason 'Split the task'", "hold --list --json"],
        "Hold or active holds keyed by ticket ID."
    ),
    command!(
        Write,
        "release",
        "Release a hold without clearing Go.",
        "<id>",
        "The window can announce the ticket again when it is ready.",
        &[],
        ["release app-1", "release app-1 --json"],
        "Released ticket ID."
    ),
    command!(
        Write,
        "copy-records",
        "Copy legacy questions and steps to the shared store.",
        "",
        "Reads the main checkout. Keeps existing local records and checkout files\nunchanged. See docket help migration for Go marks.",
        &[],
        ["copy-records", "copy-records --json"],
        "Copied paths, as a JSON array when piped."
    ),
    command!(
        Write,
        "go",
        "Give or remove approval (owner only).",
        "<id> [--clear] --owner",
        "Run in the main checkout. Agents must never set or clear Go marks.\nGo brings a ticket out of Backlog. An approved epic also approves its\ndescendants unless parked. Removing the last approval parks the ticket.\nClosing in the main checkout removes the direct mark.",
        &[
            (
                "--migrate",
                "",
                "Copy legacy marks to Git's common directory and list ticket files to clean."
            ),
            ("--clear", "", "Remove direct approval from this ticket."),
            (
                "--owner",
                "",
                "Required. Only the owner may change go marks."
            )
        ],
        ["go app-1 --owner", "go app-1 --clear --owner"],
        TICKET
    ),
    command!(
        Write,
        "stage",
        "Set or clear a ticket's stage.",
        "<id> (<name> | --clear)",
        "Give a ticket ID and a free-text stage. Use only after switching the repo\nto docket check.",
        &[("--clear", "", "Remove the stage instead of setting a name.")],
        ["stage app-1 'In review'", "stage app-1 --clear"],
        TICKET
    ),
    command!(
        Write,
        "score",
        "Show or override a ticket's Jev score.",
        "<id> [--size small|medium|large] [--model haiku|sonnet|opus] --reason <text> | --clear",
        "Without options, shows the stored score, any override, and the size and model ranking uses.\nJev scores an opted-in project's approved ticket at Go and after a text edit before it starts. A score below 0.55, or none, ranks as medium on the default builder.\nAn override needs a reason and a size or model, wins over the score and survives rescoring. Run it in a Herdr session.",
        &[
            ("--size", "SIZE", "small, medium or large."),
            ("--model", "MODEL", "haiku, sonnet or opus."),
            ("--reason", "TEXT", "Why the override is right."),
            ("--clear", "", "Remove the override and keep the score.")
        ],
        [
            "score app-1",
            "score app-1 --size large --reason 'Touches every crate'",
            "score app-1 --clear"
        ],
        "The ticket's size, model, score and override."
    ),
    command!(
        Write,
        "dep",
        "Manage blockers.",
        "<command>",
        GROUP,
        &[],
        ["dep add app-2 app-1", "dep rm app-2 app-1"],
        GROUP_OUT
    ),
    command!(
        Write,
        "dep add",
        "Block one ticket on another.",
        "<id> <blocker>",
        "First the waiting ticket ID, then the ticket that must close first.",
        &[],
        ["dep add app-2 app-1", "dep add app-3 app-2"],
        TICKET
    ),
    command!(
        Write,
        "dep rm",
        "Remove a blocker.",
        "<id> <blocker>",
        "First the waiting ticket ID, then the blocker ID to remove.",
        &[],
        ["dep rm app-2 app-1", "dep rm app-3 app-2"],
        TICKET
    ),
    command!(
        Documents,
        "doc",
        "Find document paths or read a build loop.",
        "<command>",
        GROUP,
        NEXT,
        ["doc path brief app-1", "doc path note audit cli"],
        GROUP_OUT
    ),
    command!(
        Documents,
        "doc path",
        "Print a build or note path.",
        "<kind> <id> [--next]\n       docket doc path note <kind> <slug>",
        "Build: brief, message, report, review, loop, pr, plan or evidence and a\nticket ID. Note: research, diagnostic, audit, update, message, check,\ndecision or retro and a lowercase kebab-case slug (up to 40 characters).\nUses the main checkout and today's local date for notes.\nYou create the folder and file. Run --next again after writing the first\nreport, not just the brief. Successive paths end in:\nbuilds/app-1/report.md  then  builds/app-1/report-r2.md",
        NEXT,
        [
            "doc path report app-1 --next",
            "doc path note research search-index"
        ],
        "Bare path on a terminal or when piped. --json gives an object with path."
    ),
    command!(
        Documents,
        "doc show",
        "Read a build loop as JSON.",
        "loop <ticket-id>",
        "Reads builds/<ticket-id>/loop.md in the main checkout. State describes\nthe recorded launch phase, not whether a terminal is still running.",
        &[],
        ["doc show loop app-1 --json", "doc show loop app-2"],
        "JSON object with build fields, dated entries and unknown lines."
    ),
    command!(
        Write,
        "doc takeover",
        "Record that this coordinator took over a ticket's build loop.",
        "<ticket-id>",
        "Run in the live coordinator terminal (HC_TERMINAL_ID) for an in_progress ticket whose build has gone. Appends\n'- Taken over: <time> by coordinator <terminal>' to builds/<ticket-id>/loop.md in the main checkout.\nWhile this terminal is live, the ticket reads as the coordinator's own build, not a stale claim.\nRefuses a missing loop or one already taken over.",
        &[],
        ["doc takeover app-1", "doc takeover app-2"],
        "Confirmation line."
    ),
    command!(
        Write,
        "message",
        "Send an answer or finding to the owner's Inbox.",
        "<command>",
        GROUP,
        &[],
        ["message ls", "message ls --json"],
        GROUP_OUT
    ),
    command!(
        Write,
        "message new",
        "File an unread message.",
        "--from NAME [--ticket ID] [--asked TEXT] --title TEXT (--body TEXT | --body-file PATH|-) [--evidence REF]...",
        "Supply a ticket or the owner's question, or both. For decisions use question new; for required actions use step create.",
        &[
            ("--from", "NAME", "Agent name."),
            ("--ticket", "ID", "Related ticket."),
            ("--asked", "TEXT", "The owner's exact question."),
            ("--title", "TEXT", "One-line subject."),
            ("--body", "TEXT", "Markdown answer."),
            (
                "--body-file",
                "PATH|-",
                "Read Markdown from a file or stdin."
            ),
            (
                "--evidence",
                "REF",
                "Path, ticket or URL. Repeat as needed."
            )
        ],
        [
            "message new --from Atlas --ticket app-1 --title 'Search is ready' --body 'Try the Search tab.'",
            "message new --from Mira --asked 'Why?' --title 'Reason' --body-file -"
        ],
        "Filed message."
    ),
    command!(
        Write,
        "message ls",
        "List messages without marking them read.",
        "",
        "Includes saved and dismissed messages.",
        &[],
        ["message ls", "message ls --json"],
        "Messages newest first."
    ),
    command!(
        Write,
        "message show",
        "Show a message without marking it read.",
        "ID",
        "Use the ID from message ls.",
        &[],
        [
            "message show m-0123456789abcdef0123456789abcdef",
            "message show m-0123456789abcdef0123456789abcdef --json"
        ],
        "One message."
    ),
    command!(
        Write,
        "step",
        "Track work only the owner can do.",
        "<command>",
        GROUP,
        &[],
        ["step list", "step list --all"],
        GROUP_OUT
    ),
    command!(
        Write,
        "step create",
        "Request an owner action.",
        "INSTRUCTION --then TEXT [--ticket ID [--one-ask]] [--copy TEXT] [--evidence PATH_OR_ID]... [--machine NAME] [--report TEXT] [--note TEXT]... [--warning TEXT]... [--image URL]... [--action TEXT [--run COMMAND] --expect RESULT]...",
        "Run from the asking Herdr terminal. Use one line per field. Limit INSTRUCTION and each --action to 120 characters. Notes, warnings and images before the first action apply to the whole step; later ones apply to the preceding action.\nFor pull approval, use docket hold <id> --reason <text> --waits-on <pull-request-url> instead.",
        &[
            ("--then", "TEXT", "What you will do next."),
            ("--ticket", "ID", "Any non-closed ticket."),
            ("--one-ask", "", ONE_ASK),
            (
                "--copy",
                "TEXT",
                "Legacy single copy value. Do not mix with actions."
            ),
            (
                "--action",
                "TEXT",
                "Start an ordered action. Repeat for each action."
            ),
            (
                "--run",
                "COMMAND",
                "One command to copy for the preceding action."
            ),
            (
                "--expect",
                "RESULT",
                "Required once per action. Describe what to look for."
            ),
            ("--note", "TEXT", "Add context. Repeatable."),
            (
                "--warning",
                "TEXT",
                "Caution before running the command. Repeatable."
            ),
            (
                "--image",
                "URL",
                "Same-repo pr-assets PNG at a full commit URL. Repeat up to 16 times."
            ),
            ("--machine", "NAME", "Where the owner acts. Label only."),
            ("--report", "TEXT", "What to include in Add result."),
            (
                "--evidence",
                "PATH_OR_ID",
                "Repo-relative path or ticket ID. Repeatable."
            )
        ],
        [
            "step create 'Attach drive' --then 'Run backup'",
            "step create 'Check export' --ticket app-1 --action 'List files' --run 'ls' --expect '12 files' --then 'Publish'"
        ],
        "Saved step."
    ),
    command!(
        Write,
        "step list",
        "List open owner steps.",
        "[--all]",
        "Includes active owner holds. Unreadable files are reported on stderr and omitted from the list.",
        &[("--all", "", "Include history.")],
        ["step list --json", "step list --all"],
        "Steps oldest first."
    ),
    command!(
        Write,
        "step show",
        "Read an owner step.",
        "ID",
        "Includes the outcome if closed.",
        &[],
        [
            "step show app-s-0123456789abcdef",
            "step show app-s-0123456789abcdef --json"
        ],
        "Saved step."
    ),
    command!(
        Write,
        "step withdraw",
        "Withdraw your request.",
        "ID",
        "Only the asking terminal can withdraw.",
        &[],
        [
            "step withdraw app-s-0123456789abcdef",
            "step withdraw app-s-0123456789abcdef --json"
        ],
        "Withdrawn step."
    ),
    command!(
        Write,
        "step done",
        "Mark a step done.",
        "ID --owner [--result TEXT]",
        "Owner only. Notifies the coordinator.",
        &[
            ("--owner", "", "Required. Owner only."),
            (
                "--result",
                "TEXT",
                "Save and send a result to the coordinator."
            )
        ],
        [
            "step done app-s-0123456789abcdef --owner",
            "step done app-s-0123456789abcdef --owner --json"
        ],
        "Step and delivery receipt."
    ),
    command!(
        Write,
        "step cannot-do",
        "Explain why a step cannot be done.",
        "ID --reason TEXT --owner",
        "Owner only. Notifies the coordinator.",
        &[
            ("--owner", "", "Required. Owner only."),
            ("--reason", "TEXT", "Required. One line explaining why.")
        ],
        [
            "step cannot-do app-s-0123456789abcdef --reason 'Drive missing' --owner",
            "step cannot-do app-s-0123456789abcdef --reason 'Busy' --owner --json"
        ],
        "Step and delivery receipt."
    ),
    command!(
        Questions,
        "question",
        "Ask the owner for a decision.",
        "<command>",
        GROUP,
        &[],
        ["question ls", "question wait app-q-0123456789abcdef"],
        GROUP_OUT
    ),
    command!(
        Questions,
        "question new",
        "Record a question for the owner.",
        "[options]",
        "For merges, open the pull request with try-it steps in the body, then stop.\nThe owner clicks Approve on the Pull requests tab. If the repo isn't listed,\nname the pull request in chat or ask for the repo to be added.\nDo not file a question. --pull is refused, as is a GitHub pull request URL\nin the title, ask or evidence with merge, approve, land or ship in the title\nor ask.\nSee docket --skill for verification.\n\nUse confirm for approval, choice for one option, multi for several or\ntext for a written reply. Evidence: repo path, ticket ID or HTTP(S) URL.\nFor design, name each change in the ask and list each pinned GitHub PNG\nas --evidence in option and change order. See docket --skill.",
        ASK,
        [
            "question new --ticket app-1 --kind choice --title 'Format' \\\n    --ask 'Which format?' --option CSV --option JSON --recommend CSV --evidence app-1",
            "question new --ticket app-1 --kind confirm --title 'Ship?' \\\n    --ask 'Release v2?' --recommend yes --evidence app-1"
        ],
        QUESTION
    ),
    command!(
        Questions,
        "review",
        "Send research results to the owner for review.",
        "<command>",
        GROUP,
        &[],
        [
            "review report app-7 --note notes/research/live-delays.md",
            "review report app-7 --note notes/research/live-delays.md --json"
        ],
        GROUP_OUT
    ),
    command!(
        Questions,
        "review report",
        "Send a research ticket's notes to the owner for review.",
        "<id> --note PATH [--note PATH ...] [--title TEXT] [--ask TEXT]",
        "For tickets labelled wayfinder:research. Run it when the research build reports,\ninstead of closing the ticket. The owner reads the notes in the window's Results tab\nand accepts or sends them back with comments. Until the owner accepts, docket refuses\nfollow-up work drawn from the ticket: tickets with --discovered-from, questions about\nit, and briefs or builds for its children. Accept closes the ticket.",
        REPORT,
        [
            "review report app-7 --note notes/research/live-delays.md",
            "review report app-7 --note notes/research/a.md --note notes/research/b.md \\\n    --title 'How other apps show live delays'"
        ],
        QUESTION
    ),
    command!(
        Questions,
        "question ls",
        "List questions and their status.",
        "",
        "Includes answered and withdrawn questions.",
        &[],
        ["question ls", "question ls --json"],
        "Summaries on a terminal; a JSON array when piped."
    ),
    command!(
        Questions,
        "question show",
        "Read a question and its history.",
        "<id>",
        QID,
        &[],
        [
            "question show app-q-0123456789abcdef",
            "question show app-q-0123456789abcdef --json"
        ],
        QUESTION
    ),
    command!(
        Questions,
        "question answer",
        "Respond to a question (owner only).",
        "<id> --owner [--always] <response>",
        "Give the question ID, then --owner, optionally --always, then one response:\nquoted text or one of the response options below. There is no default response.",
        ANSWER,
        [
            "question answer app-q-0123456789abcdef --owner --accept",
            "question answer app-q-0123456789abcdef --owner --pick CSV"
        ],
        QUESTION
    ),
    command!(
        Questions,
        "question evidence",
        "Add requested evidence and reopen.",
        "<id> <item>...",
        "Give a question ID in needs evidence and one or more repo paths, ticket\nIDs or HTTP(S) URLs.",
        &[],
        [
            "question evidence app-q-0123456789abcdef app-1",
            "question evidence app-q-0123456789abcdef builds/app-1/report.md"
        ],
        QUESTION
    ),
    command!(
        Questions,
        "question withdraw",
        "Withdraw an unresolved question.",
        "<id>",
        QID,
        &[],
        [
            "question withdraw app-q-0123456789abcdef",
            "question withdraw app-q-0123456789abcdef --json"
        ],
        QUESTION
    ),
    command!(
        Questions,
        "question reopen",
        "Reconsider an answer (owner only).",
        "<id> --owner",
        QID,
        &[(
            "--owner",
            "",
            "Required. Only the owner can reopen an answer."
        )],
        [
            "question reopen app-q-0123456789abcdef --owner",
            "question reopen app-q-0123456789abcdef --owner --json"
        ],
        QUESTION
    ),
    command!(
        Questions,
        "question wait",
        "Wait for a response or withdrawal.",
        "<id> [options]",
        "Give a question ID. Keeps waiting through open and set aside. Returns on\nanswered, needs evidence or withdrawn.",
        &[(
            "--timeout",
            "SECONDS",
            "Whole seconds, 0 to check once. Default: no limit."
        )],
        [
            "question wait app-q-0123456789abcdef",
            "question wait app-q-0123456789abcdef --timeout 60"
        ],
        "Status and any answer on a terminal; a JSON question when piped."
    ),
    command!(
        Inbox,
        "inbox",
        "Open the Needs you terminal inbox.",
        "",
        "Reads locally tracked projects. Run only in a terminal whose viewers are\nalready allowed to read those records. Only the verified owner terminal can\nApprove a pull request, after a separate confirmation. Use Ctrl+C to quit.",
        &[],
        ["inbox", "inbox --help"],
        "Interactive terminal only. No --json support."
    ),
    command!(
        Window,
        "ui",
        if cfg!(feature = "window") {
            "Open the ticket dashboard."
        } else {
            "Unavailable. Rebuild with default features."
        },
        "[--swipe-log]",
        "Reads the repos list from $XDG_CONFIG_HOME/docket/config.toml.\nIf XDG_CONFIG_HOME is unset, it uses ~/.config/docket/config.toml.",
        &[(
            "--swipe-log",
            "",
            "Print up to 32 recent Mac swipe records without opening a window."
        )],
        ["ui", "ui --help"],
        "No ticket output on a terminal or when piped. No --json support."
    ),
    command!(
        Window,
        "ui install-launcher",
        "Add Docket to the Linux app menu.",
        "",
        "Install a per-user desktop entry pointing to this binary. Run again if you move it.",
        &[],
        ["ui install-launcher", "ui install-launcher --help"],
        "Prints the desktop entry path on Linux. No --json support."
    ),
    command!(
        Window,
        "ui state",
        "Read the running window.",
        "",
        "With multiple windows, set DOCKET_WINDOW_PID to one of the listed PIDs.\nScroll is the signed content offset in logical pixels. Zoom is a percent.",
        &[],
        ["ui state", "ui state | jq .screen"],
        "JSON: pid, screen, repo, selection, epic, scroll, zoom and size."
    ),
    command!(
        Window,
        "ui shot",
        "Save a PNG of the running window.",
        "<path>",
        "Render the view even if covered. Use a new file, relative to this shell\nor absolute. Set DOCKET_WINDOW_PID to choose among running windows.",
        &[],
        ["ui shot board.png", "ui shot /tmp/graph.png"],
        "PNG at the given path. No stdout."
    ),
    command!(
        Window,
        "ui events",
        "Read the local window log.",
        "[--since <time>] [--follow] [--summary]",
        "Requires a running window. All windows share two 4 MiB log files in\n$XDG_STATE_HOME/docket (default ~/.local/state/docket). Select a server\nwith DOCKET_WINDOW_PID; filter by pid to isolate one window.",
        &[
            ("--since", "TIME", "Unix milliseconds, inclusive."),
            (
                "--summary",
                "",
                "Plain actions with time, PID, repo and source."
            ),
            (
                "--follow",
                "",
                "Keep printing new records until interrupted."
            )
        ],
        [
            "ui events --since $(( $(date +%s) * 1000 - 60000 ))",
            "ui events --since $(date +%s)000 --summary --follow"
        ],
        "JSON lines, oldest first. --summary prints one line per action,\nwithout resize noise, duplicate clicks or intermediate gesture steps."
    ),
    command!(
        Window,
        "ui send",
        "Navigate the running window.",
        "<event> [args...]",
        "home (alias: board) | list | graph [epic ID] | questions | triage | backlog | pulls | repo NAME | all-projects | select ID | close\nPanes: tickets | decisions | focus (toggle full-width tickets in wide windows).\nSplit: split PERCENT (1-99 for tickets, subject to pane minimums) | split reset.\nOpen ticket: go ID | ungo ID act as the owner. Agents: scratch repos only.\nDrawer: document NAME (e.g. brief.md) | back (return to the ticket).\nQuestions: question ID | evidence ID NUMBER (from 1; back to return).\nImages: viewer next | viewer previous | viewer close.\nOn Questions, owner only: answer ID followed by accept | pick OPTION... |\ntext 'REPLY' | needs-evidence | not-now | reopen | resend | mark NUMBER.\nMark toggles a multi option (from 1); pick submits the named options.\nThe open window may be the user's. ui send answer records a real answer.\nAgents must not answer, reopen or resend on the user's behalf.\nGraph: graph map [all|active|cross-blocked|idle|finished] | graph focus ID.\nGraph only: graph follow EPIC BLOCKER | graph back | next | previous | zoom in | zoom out | reset. Select opens a\nticket; selecting the same graph card closes it. Only clickable targets are accepted.\nSet DOCKET_WINDOW_PID to choose among running windows.",
        &[],
        [
            "ui send select app-1.2",
            "ui send document brief.md",
            "ui send back"
        ],
        "Window state as JSON. Refused actions exit non-zero."
    ),
];
