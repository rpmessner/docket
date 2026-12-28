//! "What will happen": three made-up tickets run through the same `rules::answer` the merge uses,
//! once with the saved settings and once with the edited ones, put in words.
use docket_core::{
    rules::{Answer, Fact, Kind, Pull, Risk, Settings, Stage, Ticket, answer},
    settings::Values,
};

/// One made-up ticket and what the settings do with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Example {
    pub(super) title: &'static str,
    pub(super) after: String,
    /// The saved settings' wording, when the edits changed it.
    pub(super) was: Option<String>,
}

struct Sample {
    title: &'static str,
    ticket: Ticket,
    lines: u64,
    adds_dependency: bool,
}

fn samples() -> [Sample; 3] {
    [
        Sample {
            title: "A small bug fix: 1 file, 12 lines",
            ticket: Ticket {
                kind: Kind::Bug,
                ..Ticket::default()
            },
            lines: 12,
            adds_dependency: false,
        },
        Sample {
            title: "A visual change: 3 files, 140 lines",
            ticket: Ticket {
                visual: true,
                ..Ticket::default()
            },
            lines: 140,
            adds_dependency: false,
        },
        Sample {
            title: "A new outside dependency: 2 files, 30 lines",
            ticket: Ticket::default(),
            lines: 30,
            adds_dependency: true,
        },
    ]
}

fn reason(risk: Risk) -> &'static str {
    match risk {
        Risk::Visual => "it is a visual change",
        Risk::HardToUndo => "it is hard to undo",
        Risk::NamedFolders => "it touches protected folders",
        Risk::NewDependency => "it adds a dependency",
        Risk::Size => "it is large",
    }
}

/// "Design, review and try it run." for the stages that apply.
fn stages(answer: &Answer) -> String {
    let names: Vec<&str> = [
        (Stage::Design, "design"),
        (Stage::Review, "review"),
        (Stage::TryIt, "try it"),
    ]
    .into_iter()
    .filter(|(stage, _)| answer.applies(*stage))
    .map(|(_, name)| name)
    .collect();
    let mut text = match names.as_slice() {
        [] => return "No extra steps run.".to_owned(),
        [one] => (*one).to_owned(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    };
    text.push_str(if names.len() == 1 { " runs." } else { " run." });
    capitalize(&text)
}

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

fn approval(answer: &Answer) -> String {
    if !answer.approval.owner_needed {
        return "Merges once its checks pass.".to_owned();
    }
    let because = answer
        .approval
        .because
        .iter()
        .flat_map(|why| why.risks.iter())
        .map(|counted| reason(counted.risk))
        .next();
    match because {
        Some(why) => format!("Waits for your Approve: {why}."),
        None => "Waits for your Approve.".to_owned(),
    }
}

impl Sample {
    fn pull(&self) -> Pull {
        Pull {
            size: Fact::Known(self.lines),
            new_dependency: Fact::Known(self.adds_dependency),
            ..Pull::default()
        }
    }
}

fn words(settings: &Settings, sample: &Sample) -> String {
    let answer = answer(settings, sample.ticket, Some(&sample.pull()));
    format!("{} {}", stages(&answer), approval(&answer))
}

/// The examples for the saved settings and the edited ones.
pub(super) fn examples(saved: &Values, draft: &Values) -> Vec<Example> {
    let (before, after) = (saved.settings(), draft.settings());
    samples()
        .iter()
        .map(|sample| {
            let was = words(&before, sample);
            let now = words(&after, sample);
            Example {
                title: sample.title,
                was: (was != now).then_some(was),
                after: now,
            }
        })
        .collect()
}

pub(super) fn install_examples(saved: &Values, draft: &Values) -> Vec<Example> {
    let (before, after) = (saved.settings(), draft.settings());
    samples()
        .iter()
        .map(|sample| {
            let pull = Pull {
                one_way: Fact::Known(false),
                named_folders: Fact::Known(false),
                ..sample.pull()
            };
            let outcome = |settings| {
                if answer(settings, sample.ticket, Some(&pull)).applies(Stage::Install) {
                    "Installs after the merge."
                } else {
                    "Does not install after the merge."
                }
            };
            let was = outcome(&before);
            let now = outcome(&after);
            Example {
                title: sample.title,
                was: (was != now).then(|| was.to_owned()),
                after: now.to_owned(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::examples;
    use docket_core::{
        rules::{Template, When},
        settings::{Document, Values},
    };

    fn production() -> Values {
        Document::starting("p", Template::Production)
            .values()
            .unwrap()
    }

    #[test]
    fn unchanged_settings_show_no_before_text() {
        let v = production();
        assert!(examples(&v, &v).iter().all(|e| e.was.is_none()));
    }

    #[test]
    fn a_looser_approve_changes_the_wording_and_keeps_the_old_one() {
        let saved = production();
        let mut draft = saved.clone();
        draft.approve = When::Never;
        let all = examples(&saved, &draft);
        let first = &all[0];
        assert!(
            first.after.contains("Merges once its checks pass."),
            "{first:?}"
        );
        assert!(
            first
                .was
                .as_deref()
                .is_some_and(|w| w.contains("Waits for your Approve")),
            "{first:?}"
        );
    }
}
