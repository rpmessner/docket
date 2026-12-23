use super::{Repository, RepositoryError, invalid, line};
use crate::forge::{IMAGE_FORMAT, Remote, image_repo};
use serde::{Deserialize, Serialize};
use std::{path::Path, time::Duration};

#[derive(Clone, Debug, Default, Serialize, Deserialize, Eq, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Context {
    pub notes: Vec<String>,
    pub warnings: Vec<String>,
    pub images: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Instruction {
    pub action: String,
    pub run: Option<String>,
    pub expect: String,
    #[serde(default)]
    pub context: Context,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, Eq, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Details {
    pub machine: Option<String>,
    pub report: Option<String>,
    pub context: Context,
    pub actions: Vec<Instruction>,
}

pub(super) fn label(value: &str, name: &str) -> Result<(), String> {
    let numbered = value
        .split_whitespace()
        .filter(|word| {
            word.strip_suffix(['.', ')'])
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        })
        .take(2)
        .count();
    if !line(value) || value.chars().count() > 120 || numbered > 1 {
        return Err(format!(
            "{name} needs one nonempty line up to 120 characters. Split instructions into separate --action TEXT --expect RESULT groups."
        ));
    }
    Ok(())
}

pub(super) fn opens_with_update_precondition(instruction: &str) -> bool {
    let opening = instruction
        .split([',', '.', ':', ';', '!', '?'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let mut words = opening.split_whitespace();
    let mut lead = words.next();
    if lead == Some("on") {
        lead = words.nth(1).filter(|word| *word == "with");
    }
    let ends_in_update = matches!(
        words.clone().next_back(),
        Some("updated" | "installed" | "upgraded")
    );
    match lead {
        Some("with") => ends_in_update,
        Some("after" | "once") => {
            let verb = match words.next() {
                Some("you") => words.next(),
                first => first,
            };
            ends_in_update
                || matches!(
                    verb,
                    Some(
                        "update" | "install" | "upgrade" | "updating" | "installing" | "upgrading"
                    )
                )
        }
        _ => false,
    }
}

impl Details {
    pub fn images(&self) -> impl Iterator<Item = &String> {
        self.context
            .images
            .iter()
            .chain(self.actions.iter().flat_map(|a| &a.context.images))
    }

    pub(super) fn validate(&self, copy: Option<&str>) -> Result<(), String> {
        if copy.is_some() && !self.actions.is_empty() {
            return Err(
                "Remove --copy. Use --run COMMAND --expect RESULT after each --action instead."
                    .into(),
            );
        }
        if let Some(machine) = &self.machine
            && (!line(machine) || machine.contains(char::is_whitespace))
        {
            return Err("--machine needs one machine name, for example work_mac".into());
        }
        if self.report.as_deref().is_some_and(|s| !line(s)) {
            return Err("--report needs one nonempty line describing what to send back".into());
        }
        for (n, a) in (1..).zip(&self.actions) {
            label(&a.action, &format!("Action {n} (--action)"))?;
            if a.run.as_deref().is_some_and(|s| !line(s)) {
                return Err(format!(
                    "Action {n}: use one nonempty command line per --run. Split commands into separate --action groups."
                ));
            }
            if !line(&a.expect) {
                return Err(format!(
                    "Action {n} needs --expect RESULT on one nonempty line. What should the owner see?"
                ));
            }
        }
        for context in std::iter::once(&self.context).chain(self.actions.iter().map(|a| &a.context))
        {
            for (flag, items) in [("--warning", &context.warnings), ("--note", &context.notes)] {
                if !items.iter().all(|s| line(s)) {
                    return Err(format!(
                        "{flag} needs one nonempty line. Repeat {flag} for more lines."
                    ));
                }
            }
        }
        if self.images().count() > 16 {
            return Err("Use at most 16 --image URLs per step, including all actions".into());
        }
        for url in self.images() {
            if image_repo(url).is_none() {
                return Err(format!(
                    "--image needs {IMAGE_FORMAT} from this repo's pr-assets branch. Use 40 lowercase hex digits and a safe relative path."
                ));
            }
        }
        Ok(())
    }

    pub(super) fn check_origin(&self, root: &Path) -> Result<(), RepositoryError> {
        if self.images().next().is_none() {
            return Ok(());
        }
        let error = || {
            invalid(
                root,
                "--image must match this checkout's single GitHub origin. Publish on its pr-assets branch and use the full commit URL.",
            )
        };
        let mut git = Repository::checkout_git(root);
        git.args(["remote", "get-url", "--all", "origin"]);
        let output = docket_platform::checkout::run(root, None, Duration::from_secs(3), 65536, git)
            .map_err(|_io| error())?;
        let urls = std::str::from_utf8(&output.stdout).map_err(|_utf8| error())?;
        let Remote::Hosted(repo) = Remote::parse(urls.trim()) else {
            return Err(error());
        };
        if !output.status.success()
            || urls.lines().count() != 1
            || !self.images().all(|url| {
                image_repo(url).is_some_and(|slug| repo.slug().eq_ignore_ascii_case(slug))
            })
        {
            return Err(error());
        }
        Ok(())
    }
}
