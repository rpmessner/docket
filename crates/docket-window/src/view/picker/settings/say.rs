//! The preview's lines in the screen's own words. Core prints each change as the setting's stored
//! spelling (`go: every_ticket → epics`); the owner reads the step name and the option labels the
//! step panes use ("Starting work (Go): Every ticket → Epics cover their tickets").
use super::{Step, chosen, draw::step_label, options};
use docket_core::{
    rules::{DesignPick, GoScope, Risk, When},
    settings::{Line, Values, format::words},
};

/// The step a setting lives in and how the screen names it, for the settings whose choices are
/// the step's options.
fn step_of(setting: &str) -> Option<Step> {
    match setting {
        "go" => Some(Step::Go),
        "design" => Some(Step::Design),
        "review" => Some(Step::Review),
        "try_it" => Some(Step::TryIt),
        "approve" => Some(Step::Approve),
        _ => None,
    }
}

/// A ticket exception uses the same step and choice wording as the settings pane.
pub(crate) fn ticket_rule_words(
    choice: docket_core::rules::exception::Choice,
) -> (&'static str, &'static str) {
    use docket_core::rules::exception::Field;
    let step = match choice.field() {
        Field::Go => Step::Go,
        Field::Design => Step::Design,
        Field::Review => Step::Review,
        Field::TryIt => Step::TryIt,
        Field::Approve => Step::Approve,
    };
    (
        step_label(step),
        option_label(step, choice.word()).unwrap_or("Unavailable"),
    )
}

/// The label of the option of `step` whose stored spelling is `raw`.
fn option_label(step: Step, raw: &str) -> Option<&'static str> {
    // Build values holding each spelling in turn, so the labels come from `options` and
    // `chosen` and cannot drift from the panes.
    let mut probe = super::blank();
    let n = match step {
        Step::Go => [GoScope::EveryTicket, GoScope::Epics, GoScope::BugsAndChores]
            .into_iter()
            .find(|go| words::go(*go) == raw)
            .map(|go| {
                probe.go = go;
                chosen(step, &probe)
            }),
        Step::Design | Step::Review | Step::TryIt | Step::Approve => {
            [When::Always, When::Risky, When::Never]
                .into_iter()
                .find(|when| words::when(*when) == raw)
                .map(|when| {
                    set_when(step, &mut probe, when);
                    chosen(step, &probe)
                })
        }
        Step::Install | Step::Checks | Step::Releases => None,
    }?;
    options(step).get(n).map(|(label, _)| *label)
}

fn set_when(step: Step, values: &mut Values, when: When) {
    match step {
        Step::Design => values.design = when,
        Step::Review => values.review = when,
        Step::TryIt => values.try_it = when,
        Step::Approve => values.approve = when,
        Step::Go | Step::Install | Step::Checks | Step::Releases => {}
    }
}

fn risk_label(raw: &str) -> String {
    super::RISKS
        .into_iter()
        .find(|(risk, _)| words::risk(*risk) == raw)
        .map_or_else(
            || {
                (if raw == words::risk(Risk::Size) {
                    "A pull request over a size"
                } else {
                    raw
                })
                .to_owned()
            },
            |(_, label)| label.to_owned(),
        )
}

fn pick_label(raw: &str) -> String {
    if raw == words::pick(DesignPick::Owner) {
        "You pick".to_owned()
    } else if raw == words::pick(DesignPick::Agent) {
        "The agent picks".to_owned()
    } else {
        raw.to_owned()
    }
}

fn yes_no(raw: &str) -> String {
    match raw {
        "true" => "Yes".to_owned(),
        "false" => "No".to_owned(),
        other => other.to_owned(),
    }
}

pub(super) fn setting_label(setting: &str) -> &str {
    if let Some(step) = step_of(setting) {
        return step_label(step);
    }
    match setting {
        "design_pick" => "Design pick",
        "visual_skips_review" => "Review for visual changes",
        "checklist" => "Risk checklist",
        "template" => "Template",
        "custom_steps" => "Custom steps",
        other => other,
    }
}

pub(super) fn value_label(setting: &str, value: &str) -> String {
    match setting {
        "design_pick" => pick_label(value),
        "visual_skips_review" => yes_no(value),
        _ => step_of(setting)
            .and_then(|step| option_label(step, value))
            .map_or_else(|| value.to_owned(), str::to_owned),
    }
}

/// "Step name: before → after", in the words of the screen.
pub(super) fn line_words(line: &Line) -> String {
    let (before, after) = (line.before.as_str(), line.after.as_str());
    if let Some(step) = step_of(&line.setting) {
        let label =
            |raw: &str| option_label(step, raw).map_or_else(|| raw.to_owned(), str::to_owned);
        return format!(
            "{}: {} \u{2192} {}",
            step_label(step),
            label(before),
            label(after)
        );
    }
    match line.setting.as_str() {
        "design_pick" => format!(
            "{}: {} \u{2192} {}",
            step_label(Step::Design),
            pick_label(before),
            pick_label(after)
        ),
        "visual_skips_review" => format!(
            "{}: visual changes skip it: {} \u{2192} {}",
            step_label(Step::Review),
            yes_no(before),
            yes_no(after)
        ),
        "checklist" => {
            let (item, now) = if before == "unticked" {
                (risk_label(after), "counts as risky")
            } else {
                (risk_label(before), "no longer counts as risky")
            };
            format!("{}: {item} {now}", step_label(Step::Approve))
        }
        "install" => {
            fn label(raw: &str) -> &str {
                match raw {
                    "always" => "Always",
                    "risky" => "Only for risky changes",
                    "never" => "Never",
                    other => other,
                }
            }
            format!(
                "{}: {} \u{2192} {}",
                step_label(Step::Install),
                label(before),
                label(after)
            )
        }
        "size_over" => {
            let lines = |raw: &str| {
                if raw == "none" {
                    "no limit".to_owned()
                } else {
                    format!("{raw} lines")
                }
            };
            format!(
                "{}: a pull request over \u{2192} {} \u{2192} {}",
                step_label(Step::Approve),
                lines(before),
                lines(after)
            )
        }
        other => format!(
            "{}: {before} \u{2192} {after}",
            other
                .strip_prefix("step ")
                .map_or_else(|| other.to_owned(), |name| format!("Custom step {name}"))
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::line_words;
    use docket_core::settings::{Direction, Line};

    fn line(setting: &str, before: &str, after: &str) -> Line {
        Line {
            setting: setting.to_owned(),
            before: before.to_owned(),
            after: after.to_owned(),
            direction: Direction::Looser,
        }
    }

    #[test]
    fn go_reads_in_the_step_panes_words() {
        assert_eq!(
            line_words(&line("go", "every_ticket", "epics")),
            "Starting work (Go): Every ticket \u{2192} Epics cover their tickets"
        );
    }

    #[test]
    fn install_preview_uses_plain_words_without_an_install_control() {
        assert_eq!(
            line_words(&line("install", "always", "risky")),
            "Install: Always \u{2192} Only for risky changes"
        );
        assert_eq!(
            line_words(&line("install", "risky", "never")),
            "Install: Only for risky changes \u{2192} Never"
        );
    }

    #[test]
    fn no_setting_shows_a_stored_spelling() {
        let lines = [
            line("go", "epics", "bugs_and_chores"),
            line("design", "always", "never"),
            line("design_pick", "owner", "agent"),
            line("review", "risky", "always"),
            line("visual_skips_review", "false", "true"),
            line("try_it", "always", "risky"),
            line("approve", "risky", "never"),
            line("checklist", "unticked", "hard_to_undo"),
            line("checklist", "named_folders", "unticked"),
            line("checklist", "unticked", "new_dependency"),
            line("checklist", "visual", "unticked"),
            line("size_over", "none", "400"),
            line("size_over", "400", "none"),
        ];
        for l in &lines {
            let text = line_words(l);
            for raw in [
                "every_ticket",
                "bugs_and_chores",
                "hard_to_undo",
                "named_folders",
                "new_dependency",
                "design_pick",
                "visual_skips_review",
                "try_it",
                "size_over",
                "unticked",
            ] {
                assert!(!text.contains(raw), "{text:?} shows {raw:?}");
            }
            assert!(!text.contains('_'), "{text:?}");
        }
        assert_eq!(
            line_words(&line("size_over", "none", "400")),
            "Approve: a pull request over \u{2192} no limit \u{2192} 400 lines"
        );
        assert_eq!(
            line_words(&line("approve", "risky", "never")),
            "Approve: Only for risky changes \u{2192} Never, except one-way changes and protected folders"
        );
    }
}
