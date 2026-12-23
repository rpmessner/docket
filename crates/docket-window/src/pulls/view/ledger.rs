use super::{Div, Icon, Shell, State, Theme, pull_metadata, pull_section, pull_title_line};
use crate::pulls::{Cache, Feed, Pull};
use gpui::{div, prelude::*, px, rgb};
use std::path::Path;

#[derive(Default)]
pub(crate) struct GithubPulls<'a> {
    other_target: Vec<Row<'a>>,
    managed: Vec<Row<'a>>,
}

struct Row<'a> {
    root: &'a Path,
    pull: &'a Pull,
    reason: String,
}

impl Feed {
    pub(crate) fn ledger_github_pulls<'a>(
        &'a self,
        roots: impl Iterator<Item = &'a Path>,
    ) -> GithubPulls<'a> {
        let mut listing = GithubPulls::default();
        for (root, cache) in roots.filter_map(|root| Some((root, self.listings.get(root)?))) {
            for pull in cache.rows.iter().flatten() {
                if !cache.waiting(pull) {
                    listing.push(root, cache, pull);
                }
            }
        }
        for group in [&mut listing.other_target, &mut listing.managed] {
            group.sort_by_key(|row| (row.pull.created_at.as_str(), row.root, row.pull.number));
        }
        listing
    }
}

impl<'a> GithubPulls<'a> {
    fn push(&mut self, root: &'a Path, cache: &Cache, pull: &'a Pull) {
        let (group, reason) = match cache.decision(pull) {
            State::OtherTarget => (
                &mut self.other_target,
                cache.rules.work_branch().map_or_else(
                    || format!("Targets {}.", pull.base_ref_name),
                    |branch| {
                        format!(
                            "Targets {}, not the work branch ({branch}).",
                            pull.base_ref_name
                        )
                    },
                ),
            ),
            State::Release => (&mut self.other_target, "Release branch.".into()),
            State::Stacked => (
                &mut self.other_target,
                cache.stacked_parent(pull).map_or_else(
                    || format!("Stacked on {}.", pull.base_ref_name),
                    |parent| format!("Stacked on #{}.", parent.number),
                ),
            ),
            State::Unrecorded => (&mut self.managed, "Not opened by docket.".into()),
            State::Approved => (&mut self.managed, "Approved, waiting for merge.".into()),
            State::SentBack => (&mut self.managed, "Sent back.".into()),
            State::Mergeable
            | State::Pending
            | State::Draft
            | State::Failing
            | State::Conflicts
            | State::MissingEvidence
            | State::Checking => return,
        };
        group.push(Row { root, pull, reason });
    }

    pub(crate) fn len(&self) -> usize {
        self.other_target.len().saturating_add(self.managed.len())
    }

    pub(crate) fn sections(
        &self,
        show_project: bool,
        t: Theme,
        cx: &Context<Shell>,
    ) -> Option<Div> {
        (self.len() != 0).then(|| {
            div().flex().flex_col().gap_3().mt_2().children(
                [
                    ("Other target branches", &self.other_target),
                    ("Managed on GitHub", &self.managed),
                ]
                .into_iter()
                .filter(|(_, rows)| !rows.is_empty())
                .map(|(name, rows)| {
                    pull_section(
                        t,
                        format!("{name} {}", Theme::count_bracket(rows.len())),
                        true,
                    )
                    .children(rows.iter().map(|row| row.card(show_project, t, cx)))
                }),
            )
        })
    }
}

impl Row<'_> {
    fn card(&self, show_project: bool, t: Theme, cx: &Context<Shell>) -> Div {
        let p = self.pull;
        let branch = format!("{} → {}", p.head_ref_name, p.base_ref_name);
        let title = div()
            .map(crate::hit!(p.title.clone()))
            .child(format!("#{}   {}", p.number, p.title));
        let project = show_project.then(|| crate::model::name(self.root));
        let metadata = pull_metadata(t)
            .gap_1()
            .when_some(project, |line, project| {
                line.child(t.mark(&project)).child(project).child("·")
            })
            .child(Icon::Branch.draw(13., t.muted))
            .child(
                div()
                    .min_w_0()
                    .map(crate::hit!(branch.clone()))
                    .child(branch),
            );
        let link = Shell::github_link(
            t,
            gpui::ElementId::from((
                gpui::ElementId::Path(self.root.into()),
                format!("ledger-github-{}", p.number),
            )),
            p.url.clone(),
            cx,
        );
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .px_3()
            .py_2()
            .rounded_md()
            .bg(rgb(t.surface))
            .child(
                div()
                    .flex_1()
                    .min_w(px(210.))
                    .max_w_full()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(pull_title_line(t, true, title))
                    .child(metadata)
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(t.muted))
                            .map(crate::hit!(self.reason.clone()))
                            .child(self.reason.clone()),
                    ),
            )
            .child(link.map(crate::hit!(format!("Open on GitHub {}", p.url))))
    }
}
