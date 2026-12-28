use super::{SettingsAllowed, answer, touches_dependencies};
use crate::pull::records::{ChangedFile, FileList};
use crate::rules::{
    Allowance, Evidence, Fact, Kind, Pull, Setting, Settings, Template, Ticket, When,
};

/// Production's settings with the Approve setting changed.
fn approving(approve: When) -> Settings {
    Settings {
        approve,
        ..Settings::template(Template::Production)
    }
}

/// A finished, clean pull request: gate and review met, nothing risky read.
fn clean() -> Pull {
    Pull {
        one_way: Fact::Known(false),
        named_folders: Fact::Known(false),
        new_dependency: Fact::Known(false),
        size: Fact::Unreadable,
        gate: Evidence::Met,
        review: Evidence::Met,
    }
}

fn bug() -> Ticket {
    Ticket {
        kind: Kind::Bug,
        ..Ticket::default()
    }
}

/// `Some` only when the combined settings allow the merge.
fn decide(
    copy: Option<Settings>,
    current: Option<Settings>,
    ticket: Ticket,
    pull: &Pull,
) -> Option<SettingsAllowed> {
    let answer = answer(copy, current, ticket, pull, &[])?;
    Some(SettingsAllowed {
        allowance: answer.allowance?,
        why: answer.why,
        ticket_rules: answer.ticket_rules,
    })
}

fn allowed(copy: Settings, current: Settings, ticket: Ticket, pull: Pull) -> bool {
    decide(Some(copy), Some(current), ticket, &pull).is_some()
}

#[test]
fn merge_names_the_ticket_exception_and_keeps_protected_changes_waiting() {
    use crate::{
        rules::{
            Ticks,
            exception::{Actor, Choice, Exception},
        },
        settings::Direction,
    };
    let mut project = approving(When::Always);
    project.checklist.ticked = Ticks::NONE;
    let exception = Exception {
        choice: Choice::Approve(When::Risky),
        by: Actor::Owner,
        direction: Direction::Looser,
    };
    let verdict = |pull: &Pull| {
        answer(Some(project), Some(project), bug(), pull, &[exception]).expect("settings answer")
    };
    let allowed = verdict(&clean());
    assert_eq!(allowed.allowance, Some(Allowance::GateAndReview));
    assert_eq!(allowed.why.ticket_exception, Some(exception));
    for pull in [
        with(|p| p.one_way = Fact::Known(true)),
        with(|p| p.named_folders = Fact::Known(true)),
        with(|p| p.gate = Evidence::Unmet),
    ] {
        assert_eq!(verdict(&pull).allowance, None);
    }
}

// Two tables of cases, one per half of the settings.
struct Case {
    name: &'static str,
    approve: When,
    ticket: Ticket,
    pull: Pull,
    allowed: bool,
}

fn case(name: &'static str, approve: When, ticket: Ticket, pull: Pull, allowed: bool) -> Case {
    Case {
        name,
        approve,
        ticket,
        pull,
        allowed,
    }
}

fn with(edit: fn(&mut Pull)) -> Pull {
    let mut pull = clean();
    edit(&mut pull);
    pull
}

fn check(table: impl IntoIterator<Item = Case>) {
    for case in table {
        let settings = approving(case.approve);
        assert_eq!(
            allowed(settings, settings, case.ticket, case.pull),
            case.allowed,
            "{}",
            case.name
        );
    }
}

#[test]
fn the_verdict_table_for_always_and_risky() {
    check([
        // Always waits for the owner whatever the change is.
        case("always, clean", When::Always, bug(), clean(), false),
        // Risky waits only for a risk on the list; a plain fix merges.
        case("risky, plain fix", When::Risky, bug(), clean(), true),
        case(
            "risky, new dependency",
            When::Risky,
            bug(),
            with(|p| p.new_dependency = Fact::Known(true)),
            false,
        ),
        case(
            "risky, named folder",
            When::Risky,
            bug(),
            with(|p| p.named_folders = Fact::Known(true)),
            false,
        ),
        case(
            "risky, one-way",
            When::Risky,
            bug(),
            with(|p| p.one_way = Fact::Known(true)),
            false,
        ),
        case(
            "risky, visual ticket",
            When::Risky,
            Ticket {
                visual: true,
                ..bug()
            },
            clean(),
            false,
        ),
        // Unreadable facts match; never "allowed".
        case(
            "risky, dependencies unreadable",
            When::Risky,
            bug(),
            with(|p| p.new_dependency = Fact::Unreadable),
            false,
        ),
        case(
            "risky, folders unreadable",
            When::Risky,
            bug(),
            with(|p| p.named_folders = Fact::Unreadable),
            false,
        ),
    ]);
}

#[test]
fn the_verdict_table_for_never_and_evidence() {
    check([
        // Never merges anything but one-way changes and protected folders.
        case("never, plain fix", When::Never, bug(), clean(), true),
        case(
            "never, new dependency",
            When::Never,
            bug(),
            with(|p| p.new_dependency = Fact::Known(true)),
            true,
        ),
        case(
            "never, one-way",
            When::Never,
            bug(),
            with(|p| p.one_way = Fact::Known(true)),
            false,
        ),
        case(
            "never, named folder",
            When::Never,
            bug(),
            with(|p| p.named_folders = Fact::Known(true)),
            false,
        ),
        case(
            "never, one-way unreadable",
            When::Never,
            bug(),
            with(|p| p.one_way = Fact::Unreadable),
            false,
        ),
        // Evidence is part of the answer.
        case(
            "never, gate missing",
            When::Never,
            bug(),
            with(|p| p.gate = Evidence::Unmet),
            false,
        ),
        case(
            "never, gate unreadable",
            When::Never,
            bug(),
            with(|p| p.gate = Evidence::Unreadable),
            false,
        ),
        case(
            "never, review missing",
            When::Never,
            bug(),
            with(|p| p.review = Evidence::Unmet),
            false,
        ),
    ]);
}

#[test]
fn a_merge_that_settings_allow_says_which_rule_decided() {
    let settings = approving(When::Risky);
    let result = decide(Some(settings), Some(settings), bug(), &clean()).unwrap();
    assert_eq!(result.allowance, Allowance::GateAndReview);
    assert_eq!(result.why.setting, Setting::Approve);
    assert_eq!(result.why.value, "risky");
    assert_eq!(result.why.risks.len(), 0);

    let never = approving(When::Never);
    let result = decide(Some(never), Some(never), bug(), &clean()).unwrap();
    assert_eq!(result.why.value, "never");
}

#[test]
fn a_gate_only_project_rests_on_the_gate() {
    let settings = Settings {
        review: When::Never,
        ..approving(When::Never)
    };
    let pull = Pull {
        review: Evidence::NotYet,
        ..clean()
    };
    let result = decide(Some(settings), Some(settings), bug(), &pull).unwrap();
    assert_eq!(result.allowance, Allowance::GateOnly);
}

#[test]
fn the_rules_a_build_started_under_and_the_current_ones_combine_to_the_stricter() {
    let (always, risky, never) = (
        approving(When::Always),
        approving(When::Risky),
        approving(When::Never),
    );
    // Acceptance 3: whichever of the two moves, the stricter one holds.
    assert!(!allowed(always, never, bug(), clean()), "copy always");
    assert!(!allowed(never, always, bug(), clean()), "current always");
    assert!(allowed(never, never, bug(), clean()));
    // Risky against never: the risky ticks apply.
    let dependency = Pull {
        new_dependency: Fact::Known(true),
        ..clean()
    };
    assert!(!allowed(never, risky, bug(), dependency), "risky current");
    assert!(!allowed(risky, never, bug(), dependency), "risky copy");
    assert!(allowed(never, risky, bug(), clean()));
    // One-way still waits when "never" meets "risky".
    let one_way = Pull {
        one_way: Fact::Known(true),
        ..clean()
    };
    assert!(!allowed(never, risky, bug(), one_way));
}

#[test]
fn without_a_rule_copy_or_readable_settings_the_owner_is_asked() {
    let settings = approving(When::Never);
    assert!(decide(None, Some(settings), bug(), &clean()).is_none());
    assert!(decide(Some(settings), None, bug(), &clean()).is_none());
    assert!(decide(None, None, bug(), &clean()).is_none());
}

#[test]
fn a_ticket_that_becomes_riskier_makes_the_merge_wait() {
    let settings = approving(When::Risky);
    assert!(allowed(settings, settings, bug(), clean()));
    // The owner marks it visual (or its facts read worse): it waits.
    let visual = Ticket {
        visual: true,
        ..bug()
    };
    assert!(!allowed(settings, settings, visual, clean()));
}

#[test]
fn only_a_dependency_manifest_or_lockfile_counts_as_a_new_dependency() {
    let files = |names: &[(&str, Option<&str>)]| {
        FileList::Complete(
            names
                .iter()
                .map(|(name, before)| ChangedFile {
                    filename: (*name).to_owned(),
                    previous_filename: before.map(str::to_owned),
                    ..Default::default()
                })
                .collect(),
        )
    };
    let touches = |list| touches_dependencies(&list);
    assert_eq!(
        touches(files(&[("src/lib.rs", None), ("README.md", None)])),
        Fact::Known(false)
    );
    for name in [
        "Cargo.toml",
        "crates/core/Cargo.toml",
        "Cargo.lock",
        "package.json",
        "web/pnpm-lock.yaml",
        "mix.lock",
        "go.mod",
        "requirements.txt",
        "requirements-dev.txt",
        "Gemfile.lock",
        "pkg/foo-1.0-1.rockspec",
    ] {
        assert_eq!(touches(files(&[(name, None)])), Fact::Known(true), "{name}");
    }
    // Moving a manifest away counts too.
    assert_eq!(
        touches(files(&[("vendor/old.txt", Some("Cargo.toml"))])),
        Fact::Known(true)
    );
    assert_eq!(touches(FileList::Unreadable), Fact::Unreadable);
}
