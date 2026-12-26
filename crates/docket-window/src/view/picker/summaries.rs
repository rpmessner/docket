//! The line under each project's name in the Projects menu: which template its settings start
//! from and how many of them the owner changed. Read once when the menu opens, so drawing never
//! touches the disk.
use super::{model, project_type::Types};
use docket_core::{
    rules::Template,
    settings::{Reading, Store},
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

/// One project's settings in a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Summary {
    /// The template's name as the owner reads it; `None` when the project has no settings.
    pub(super) starts_from: Option<String>,
    pub(super) changed: usize,
}

pub(super) fn template_name(template: Template) -> &'static str {
    match template {
        Template::Production => "Production",
        Template::Personal => "Personal",
        Template::Prototyping => "Prototype",
    }
}

impl Summary {
    /// A project with no settings.
    pub(super) fn none() -> Self {
        Self {
            starts_from: None,
            changed: 0,
        }
    }

    /// "Starts from Production · 2 changed"; nothing after the template when nothing changed.
    pub(super) fn line(&self, parked: bool) -> String {
        let Some(name) = &self.starts_from else {
            return if parked {
                "Parked".to_owned()
            } else {
                "Not in your project settings".to_owned()
            };
        };
        match (parked, self.changed) {
            (true, _) => format!("Parked · starts from {name}"),
            (false, 0) => format!("Starts from {name}"),
            (false, n) => format!("Starts from {name} · {n} changed"),
        }
    }
}

/// What a project's settings store holds, if it has one on this machine.
fn saved(model: &model::Model, root: &Path, now: jiff::Timestamp) -> Option<Reading> {
    let key = super::project_type::settings_key(model, root)?;
    let data = model.data_dir.as_deref()?;
    let Ok(store) = Store::at(data, &key) else {
        return None;
    };
    Some(store.read(now))
}

/// Every project's summary. A project with saved settings reports its template and changes;
/// one without falls back to its project type, which is what its pull requests follow today.
pub(super) fn read(model: &model::Model, types: &Types) -> BTreeMap<PathBuf, Summary> {
    let now = jiff::Timestamp::now();
    model
        .repos
        .iter()
        .map(|repo| {
            let summary = match saved(model, &repo.root, now) {
                Some(Reading::Readable { document, .. }) => Summary {
                    starts_from: Some(template_name(document.template).to_owned()),
                    changed: document.changed_count(),
                },
                _ => Summary {
                    starts_from: types.type_name(&repo.root),
                    changed: 0,
                },
            };
            (repo.root.clone(), summary)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::Summary;

    fn summary(name: &str, changed: usize) -> Summary {
        Summary {
            starts_from: Some(name.to_owned()),
            changed,
        }
    }

    #[test]
    fn the_second_line_names_the_template_and_counts_changes() {
        assert_eq!(
            summary("Production", 2).line(false),
            "Starts from Production · 2 changed"
        );
        assert_eq!(
            summary("Prototype", 1).line(false),
            "Starts from Prototype · 1 changed"
        );
    }

    #[test]
    fn nothing_changed_says_nothing_after_the_template() {
        assert_eq!(
            summary("Production", 0).line(false),
            "Starts from Production"
        );
    }

    #[test]
    fn a_parked_project_says_parked_first() {
        assert_eq!(
            summary("Production", 3).line(true),
            "Parked · starts from Production"
        );
    }

    #[test]
    fn a_project_without_settings_says_so() {
        let none = Summary {
            starts_from: None,
            changed: 0,
        };
        assert_eq!(none.line(false), "Not in your project settings");
        assert_eq!(none.line(true), "Parked");
    }
}
