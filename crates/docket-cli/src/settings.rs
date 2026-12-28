//! `docket settings`: show, change, preview, save and restore a project's settings on this machine.
//! Every command that changes anything is owner-only, except `rule-copy`, which docket's build
//! start uses (spec decision 38).
use crate::{CliError, args::Args, output, usage};
use docket_core::{
    Repository,
    settings::{
        Choice, Copied, Edit, Effective, Error, Keep, Phase, Reading, Saved, Shown, Store,
        SyncStatus, Values,
        format::{Document, KEYS, words as w},
    },
};
use jiff::Timestamp;
use serde::Serialize;
use std::{
    io::{self, Write},
    path::Path,
    process::ExitCode,
};

fn store(root: &Path) -> Result<Store, CliError> {
    let main = Repository::main_checkout(root)?.canonicalize()?;
    let dir = docket_platform::registry_dir()
        .ok_or_else(|| usage("Cannot find Docket's settings folder. Set DOCKET_CONFIG_DIR."))?;
    let project = docket_core::project_type::key(&main, &dir)?;
    Ok(Store::open(&project)
        .map_err(refusal)?
        .for_checkout(&main, &dir))
}

fn refusal(error: Error) -> CliError {
    match error {
        Error::Io(error) => error.into(),
        Error::Refused(_) | Error::Unreadable(_) | Error::Invalid(_) => {
            usage(&error.to_string()).into()
        }
    }
}

fn owner(args: &Args<'_>) -> Result<(), CliError> {
    if args.options.contains_key("--owner") {
        Ok(())
    } else {
        Err(usage(&format!(
            "Only the owner may change a project's settings. Use --owner: docket {} --owner",
            args.cmd.path
        ))
        .into())
    }
}

fn span(seconds: i64) -> String {
    let (hours, minutes) = (seconds / 3600, seconds % 3600 / 60);
    match (hours, minutes) {
        (0, 0) => format!("{seconds}s"),
        (0, m) => format!("{m}m"),
        (h, 0) => format!("{h}h"),
        (h, m) => format!("{h}h {m}m"),
    }
}

#[derive(Serialize)]
struct Row {
    setting: &'static str,
    value: String,
    template_value: String,
    changed: bool,
}

fn words(values: &Values) -> [(&'static str, String); 10] {
    let text = |word: &str| word.to_owned();
    [
        ("go", text(w::go(values.go))),
        ("design_pick", text(w::pick(values.design_pick))),
        ("design", text(w::when(values.design))),
        ("review", text(w::when(values.review))),
        (
            "visual_skips_review",
            values.visual_skips_review.to_string(),
        ),
        ("try_it", text(w::when(values.try_it))),
        ("approve", text(w::when(values.approve))),
        ("install", text(w::when(values.install))),
        (
            "checklist",
            values
                .checklist
                .ticked
                .iter()
                .map(|risk| w::risk(*risk))
                .collect::<Vec<_>>()
                .join(","),
        ),
        (
            "size_over",
            values
                .checklist
                .size_over
                .map_or_else(|| "none".to_owned(), |lines| lines.to_string()),
        ),
    ]
}

fn rows(document: &Document) -> Option<Vec<Row>> {
    let (Ok(values), Ok(base)) = (document.values(), document.base()) else {
        return None;
    };
    let base = Values::of(&base);
    Some(
        words(&values)
            .into_iter()
            .zip(words(&base))
            .map(|((setting, value), (_, template_value))| Row {
                setting,
                changed: value != template_value,
                value,
                template_value,
            })
            .collect(),
    )
}

#[derive(Serialize)]
struct Shown1<'a> {
    version: u8,
    project: &'a str,
    phase: Phase,
    /// `0` while nothing has been saved.
    saved_version: Option<u32>,
    template: Option<TemplateRef>,
    /// Why the stored settings can't be read.
    unreadable: Option<&'a str>,
    last_good: Option<LastGoodView>,
    /// What a reader of the rules uses: stored settings, the last good copy, or nothing (then
    /// everything needs Approve).
    in_force: &'static str,
    settings: Vec<Row>,
    custom_steps: &'a [docket_core::settings::format::CustomStep],
    unsaved: Option<Unsaved>,
    follows_settings: bool,
}

#[derive(Serialize)]
struct TemplateRef {
    name: &'static str,
    version: u32,
}

#[derive(Serialize)]
struct LastGoodView {
    version: u32,
    made_at: String,
    age_seconds: i64,
}

#[derive(Serialize)]
struct Unsaved {
    changed: usize,
    settings: Vec<Row>,
}

fn show(store: &Store, project: &str, json: bool, now: Timestamp) -> Result<(), CliError> {
    let reading = store.read(now);
    let phase = store.phase(now);
    let unsaved = store.unsaved();
    let (saved_version, document, unreadable, last_good) = match &reading {
        Reading::Readable { version, document } => (Some(*version), Some(document), None, &None),
        Reading::Unreadable { reason, last_good } => (
            None,
            last_good.as_ref().map(|good| &good.document),
            Some(reason.as_str()),
            last_good,
        ),
    };
    let in_force = match reading.effective() {
        Some(Effective::Current(_)) => "stored",
        Some(Effective::LastGood { .. }) => "last_good",
        None => "everything_needs_approve",
    };
    let view = Shown1 {
        version: 1,
        project,
        phase,
        saved_version,
        template: document.map(|d| TemplateRef {
            name: w::template(d.template),
            version: d.template_version,
        }),
        unreadable,
        last_good: last_good.as_ref().map(|good| LastGoodView {
            version: good.version,
            made_at: good.made_at.clone(),
            age_seconds: good.age_seconds,
        }),
        in_force,
        settings: document.and_then(rows).unwrap_or_default(),
        custom_steps: document.map_or(&[], |d| &d.custom_steps),
        unsaved: unsaved.as_ref().and_then(|d| {
            Some(Unsaved {
                changed: d.changed_count(),
                settings: rows(d)?,
            })
        }),
        follows_settings: store.follows(),
    };
    if json {
        return output::json(&view).map_err(CliError::Stdout);
    }
    print_show(&view, project).map_err(CliError::Stdout)
}

fn print_show(view: &Shown1<'_>, project: &str) -> io::Result<()> {
    let mut out = io::stdout().lock();
    let saved_version = view.saved_version;
    if let Some(reason) = view.unreadable {
        writeln!(out, "These settings can't be read: {reason}")?;
        match &view.last_good {
            Some(good) => writeln!(
                out,
                "Last good copy: version {}, {} old. Merges follow that copy.",
                good.version,
                span(good.age_seconds)
            )?,
            None => writeln!(
                out,
                "There is no last good copy, so everything needs your Approve."
            )?,
        }
        if view.settings.is_empty() {
            return Ok(());
        }
    }
    let template = view.template.as_ref().map_or(String::new(), |t| {
        format!("{} (template version {})", t.name, t.version)
    });
    let saved = match saved_version {
        Some(0) => "nothing saved yet".to_owned(),
        Some(n) => format!("saved version {n}"),
        None => "last good copy".to_owned(),
    };
    let changed = view.settings.iter().filter(|r| r.changed).count();
    writeln!(out, "{project}: {template}, {saved}")?;
    writeln!(
        out,
        "{}",
        if changed == 0 {
            "Nothing changed from the template".to_owned()
        } else {
            format!("{changed} changed from the template")
        }
    )?;
    for row in &view.settings {
        let was = if row.changed {
            format!("  (template: {})", row.template_value)
        } else {
            String::new()
        };
        writeln!(out, "  {:<20} {}{was}", row.setting, row.value)?;
    }
    for step in view.custom_steps {
        writeln!(
            out,
            "  step {:<15} {:?} within {}s",
            step.name, step.command, step.limit_seconds
        )?;
    }
    if let Some(unsaved) = &view.unsaved {
        writeln!(
            out,
            "{} unsaved changes (docket settings preview --owner)",
            unsaved.changed
        )?;
    }
    if view.follows_settings {
        writeln!(out, "This project uses settings.")
    } else {
        writeln!(out, "This project still uses its type.")
    }
}

#[derive(Serialize)]
struct Previewed<'a> {
    version: u8,
    saved: bool,
    /// Set when a save found newer stored settings and wrote nothing.
    changed_elsewhere: bool,
    #[serde(flatten)]
    shown: &'a Shown,
}

fn line_text(line: &docket_core::settings::Line) -> String {
    format!("  {}: {} -> {}", line.setting, line.before, line.after)
}

fn print_preview(shown: &Shown, saved: bool, elsewhere: bool, json: bool) -> Result<(), CliError> {
    if json {
        return output::json(&Previewed {
            version: 1,
            saved,
            changed_elsewhere: elsewhere,
            shown,
        })
        .map_err(CliError::Stdout);
    }
    let mut out = io::stdout().lock();
    (|| -> io::Result<()> {
        if elsewhere || shown.stale {
            writeln!(
                out,
                "These settings changed on another machine. Here is the new preview. Nothing was saved."
            )?;
        }
        if let Some(from) = shown.restores {
            writeln!(out, "Going back to version {from}")?;
        }
        if let Some(update) = &shown.template_update {
            writeln!(out, "{}: {} template {} -> {}", shown.project, w::template(update.template), update.from, update.to)?;
            for (setting, value) in &update.kept {
                writeln!(out, "  Kept as you set it: {setting} = {value}")?;
            }
        }
        for conflict in &shown.conflicts {
            writeln!(out, "{}: yours = {}, elsewhere = {}; meanwhile: {}", conflict.setting, conflict.mine, conflict.elsewhere, conflict.meanwhile)?;
            writeln!(out, "  docket settings resolve {} <mine|elsewhere> --owner", conflict.setting)?;
        }
        if shown.preview.is_empty() {
            writeln!(out, "No setting would change.")?;
        }
        if !shown.preview.stricter.is_empty() {
            writeln!(out, "Stricter: starts now")?;
            for line in &shown.preview.stricter {
                writeln!(out, "{}", line_text(line))?;
            }
        }
        if !shown.preview.looser.is_empty() {
            writeln!(out, "Looser: only for builds that start later")?;
            for line in &shown.preview.looser {
                writeln!(out, "{}", line_text(line))?;
            }
        }
        writeln!(out, "{}", shown.effects.note)?;
        if !shown.effects.running_builds.is_empty() {
            writeln!(
                out,
                "Builds holding a rule copy: {}",
                shown.effects.running_builds.join(", ")
            )?;
        }
        if shown.conflicts.is_empty() {
            writeln!(out, "Next: docket settings save --owner [--why TEXT], or docket settings discard --owner")
        } else {
            writeln!(out, "Choose which values to keep before saving.")
        }
    })()
    .map_err(CliError::Stdout)
}

fn said(text: &str, json_value: &impl Serialize, json: bool) -> Result<(), CliError> {
    if json {
        output::json(json_value)
    } else {
        writeln!(io::stdout().lock(), "{text}")
    }
    .map_err(CliError::Stdout)
}

#[derive(Serialize)]
struct SavedView {
    version: u8,
    saved: bool,
    saved_version: u32,
    sync: SyncStatus,
}

#[derive(Serialize)]
struct Phased {
    phase: Phase,
}

#[derive(Serialize)]
struct CopyView<'a> {
    ticket: &'a str,
    /// Whether this call wrote the copy.
    saved: bool,
    /// The build had a copy already, which is never replaced.
    existing: bool,
    source: Option<&'a str>,
    settings_version: Option<u32>,
    path: Option<String>,
    /// Set when there is no copy: every merge for this build needs the owner's Approve.
    needs: Option<&'static str>,
    reason: Option<&'a str>,
}

fn rule_copy(store: &Store, ticket: &str, json: bool, now: Timestamp) -> Result<(), CliError> {
    let (saved, existing, copy, reason) = match store.rule_copy(ticket, now).map_err(refusal)? {
        Copied::Saved(copy) => (true, false, Some(copy), None),
        Copied::Existing(copy) => (false, true, Some(copy), None),
        Copied::None(reason) => (false, false, None, Some(reason)),
    };
    let view = CopyView {
        ticket,
        saved,
        existing,
        source: copy.as_ref().map(|c| c.source.as_str()),
        settings_version: copy.as_ref().map(|c| c.settings_version),
        path: copy
            .as_ref()
            .map(|_| store.copy_path(ticket).display().to_string()),
        needs: copy.is_none().then_some("approve"),
        reason: reason.as_deref(),
    };
    let text = match (&copy, &reason) {
        (Some(c), _) if saved => format!(
            "Saved the rule copy for {ticket} from {} (settings version {})",
            c.source, c.settings_version
        ),
        (Some(c), _) => format!(
            "{ticket} already has its rule copy (settings version {}); it is never replaced",
            c.settings_version
        ),
        (None, why) => format!(
            "No rule copy for {ticket}: settings can't be read and there is no last good copy ({}). Every merge for it needs your Approve.",
            why.as_deref().unwrap_or("unreadable")
        ),
    };
    said(&text, &view, json)
}

fn history(store: &Store, json: bool) -> Result<(), CliError> {
    let entries = store.history().map_err(refusal)?;
    if json {
        return output::json(&entries).map_err(CliError::Stdout);
    }
    let mut out = io::stdout().lock();
    if entries.is_empty() {
        writeln!(out, "Nothing saved yet.").map_err(CliError::Stdout)?;
    }
    for e in entries {
        let restores = e
            .restores
            .map_or_else(String::new, |n| format!(" (went back to version {n})"));
        writeln!(
            out,
            "version {}  {}  {}{restores}  {}",
            e.version,
            e.at,
            e.by,
            e.why.as_deref().unwrap_or("-")
        )
        .map_err(CliError::Stdout)?;
    }
    Ok(())
}

fn change(store: &Store, edits: &[&str], json: bool, now: Timestamp) -> Result<(), CliError> {
    if edits.is_empty() {
        return Err(usage(&format!(
            "give at least one setting=value; settings are {}",
            KEYS.join(", ")
        ))
        .into());
    }
    let edits = edits
        .iter()
        .map(|text| Edit::parse(text).map_err(|why| usage(&why)))
        .collect::<Result<Vec<_>, _>>()?;
    let phase = store.change(&edits, now).map_err(refusal)?;
    let text = match phase {
        Phase::Unsaved | Phase::Preview => {
            "Unsaved changes kept. Run docket settings preview --owner."
        }
        Phase::Viewing | Phase::CantRead => "Nothing changed from what is saved.",
    };
    said(text, &Phased { phase }, json)
}

/// Exit 1 when the saved settings changed since the preview: nothing was written.
fn save(store: &Store, args: &Args<'_>, now: Timestamp) -> Result<ExitCode, CliError> {
    match store
        .save(args.options.get("--why").copied(), now)
        .map_err(refusal)?
    {
        Saved::Written { version } => {
            let view = SavedView {
                version: 1,
                saved: true,
                saved_version: version,
                sync: store.sync_status(),
            };
            said(
                &format!("Saved version {version}\n{}", status_text(&view.sync)),
                &view,
                args.json,
            )?;
            Ok(ExitCode::SUCCESS)
        }
        Saved::Changed(shown) => {
            print_preview(&shown, false, true, args.json)?;
            Ok(ExitCode::from(1))
        }
    }
}

fn status_text(status: &SyncStatus) -> String {
    match status {
        SyncStatus::LocalOnly => "Saved here only. This project is registered on this machine only.".into(),
        SyncStatus::NoRepository => "Saved here only. Create the private settings repository and run docket settings connect.".into(),
        SyncStatus::Pending => "Saved here. Not on your other machines yet. Run docket settings sync --owner.".into(),
        SyncStatus::Offline => "Saved here only. Try sync again when this machine is back online.".into(),
        SyncStatus::SyncFailed => "Couldn't reach your other machines. Saved here; try sync again.".into(),
        SyncStatus::Synced => "Synced".into(),
        SyncStatus::Disagree { version, settings } => {
            let count = settings.len();
            let name = if count == 1 { "setting" } else { "settings" };
            let mut lines = vec![format!("{count} {name} to decide (version {version})")];
            lines.extend(settings.iter().map(|d| format!("  {} ({}): first, {} = {}; second, {} = {}; applies now: {}", d.setting, d.key, d.first_machine, d.first_value, d.second_machine, d.second_value, d.applies)));
            lines.push("Run docket settings resolve VERSION SETTING first|second --owner.".into());
            lines.join("\n")
        }
    }
}

fn sync_status(store: &Store, json: bool, now: Timestamp) -> Result<(), CliError> {
    #[derive(Serialize)]
    struct StatusView {
        version: u8,
        sync: SyncStatus,
        last_good: Option<LastGoodView>,
    }
    let status = store.sync_status();
    let last_good = match store.cached_merge_reading(now) {
        Reading::Unreadable {
            last_good: Some(good),
            ..
        } => Some(LastGoodView {
            version: good.version,
            made_at: good.made_at,
            age_seconds: good.age_seconds,
        }),
        Reading::Readable { .. }
        | Reading::Unreadable {
            last_good: None, ..
        } => None,
    };
    let text = status_text(&status);
    let text = if let Some(good) = &last_good {
        format!(
            "{text}\nLast good copy: version {}, {} old.",
            good.version,
            span(good.age_seconds)
        )
    } else {
        text
    };
    said(
        &text,
        &StatusView {
            version: 1,
            sync: status,
            last_good,
        },
        json,
    )
}

fn local(store: &Store, args: &Args<'_>, now: Timestamp) -> Result<(), CliError> {
    if args.options.contains_key("--save") {
        store.save_machine_exceptions(now).map_err(refusal)?;
    } else if !args.words.is_empty() {
        let preview = store
            .preview_machine_exceptions(&args.words, now)
            .map_err(refusal)?;
        let lines = |lines: &[docket_core::settings::Line]| {
            lines.iter().map(line_text).collect::<Vec<_>>().join("\n")
        };
        return said(
            &format!(
                "Machine only\nStricter: starts now\n{}\nLooser: later builds\n{}\nSave with docket settings local --save --owner.",
                lines(&preview.stricter),
                lines(&preview.looser)
            ),
            &preview,
            args.json,
        );
    }
    let values = store.machine_exceptions().map_err(refusal)?;
    let text = if values.is_empty() {
        "No machine exceptions.".into()
    } else {
        values
            .iter()
            .map(|(key, value)| format!("{key}={value}"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    said(&text, &values, args.json)
}

pub(super) fn run(root: &Path, args: &Args<'_>) -> Result<ExitCode, CliError> {
    let now = Timestamp::now();
    let json = args.json;
    let path = args.cmd.path;
    if path == "settings" {
        return Err(usage(
            "choose one of: show, history, change, preview, save, discard, restore, resolve, template-update, rule-copy, connect, sync, sync-status, local",
        )
        .into());
    }
    let mutating = !matches!(
        path,
        "settings show" | "settings history" | "settings rule-copy" | "settings sync-status"
    );
    if mutating {
        owner(args)?;
    }
    let store = store(root)?;
    let project = store.project().to_owned();
    match (path, args.words.as_slice()) {
        ("settings show", []) => show(&store, &project, json, now)?,
        ("settings history", []) => history(&store, json)?,
        ("settings change", edits) => change(&store, edits, json, now)?,
        ("settings preview", []) => {
            let shown = store.preview(now).map_err(refusal)?;
            print_preview(&shown, false, false, json)?;
        }
        ("settings save", []) => return save(&store, args, now),
        ("settings discard", []) => {
            let phase = store.discard(now).map_err(refusal)?;
            said("Unsaved changes dropped", &Phased { phase }, json)?;
        }
        ("settings restore", [version]) => {
            let number = version
                .parse::<u32>()
                .map_err(|error| usage(&format!("{version:?} is not a version number ({error}); docket settings history lists them")))?;
            let shown = store.restore(number, now).map_err(refusal)?;
            print_preview(&shown, false, false, json)?;
        }
        ("settings template-update", []) => {
            let shown = store.preview_template_update(now).map_err(refusal)?;
            print_preview(&shown, false, false, json)?;
        }
        ("settings resolve", [setting, keep]) => {
            let keep = match *keep {
                "mine" => Keep::Mine,
                "elsewhere" => Keep::Elsewhere,
                _ => return Err(usage("choose mine or elsewhere").into()),
            };
            let shown = store.resolve(setting, keep, now).map_err(refusal)?;
            print_preview(&shown, false, false, json)?;
        }
        ("settings rule-copy", [ticket]) => rule_copy(&store, ticket, json, now)?,
        ("settings connect", [url, machine]) => {
            store.configure_sync(url, machine).map_err(refusal)?;
            said(
                "Connection saved. Run docket settings sync --owner from a shared project.",
                &true,
                json,
            )?;
        }
        ("settings sync", []) => {
            let status = store.sync(now);
            sync_status(&store, json, now)?;
            if matches!(
                status,
                SyncStatus::Offline | SyncStatus::SyncFailed | SyncStatus::NoRepository
            ) {
                return Ok(ExitCode::from(1));
            }
        }
        ("settings sync-status", []) => sync_status(&store, json, now)?,
        ("settings resolve", [version, key, choice]) => {
            let version = version
                .parse()
                .map_err(|_error| usage("Use the version from settings sync-status."))?;
            let choice = match *choice {
                "first" => Choice::First,
                "second" => Choice::Second,
                _ => {
                    return Err(
                        usage("Choose first or second as shown by settings sync-status.").into(),
                    );
                }
            };
            let _status = store
                .resolve_sync(version, key, choice, now)
                .map_err(refusal)?;
            sync_status(&store, json, now)?;
        }
        ("settings local", _) => local(&store, args, now)?,
        _ => return Err(usage("wrong number of arguments").into()),
    }
    Ok(ExitCode::SUCCESS)
}
