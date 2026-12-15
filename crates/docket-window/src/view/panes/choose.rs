use super::{Event, Shell, State, Theme, row, stack};
use gpui::{Div, SharedString, div, prelude::*, px, rgb};
use std::path::Path;

#[derive(Clone, Copy)]
pub(in crate::view) enum Tab {
    Steps,
    Approvals,
    Answers,
}

impl Tab {
    fn prompt(self, empty: bool) -> &'static str {
        match (self, empty) {
            (Self::Steps, false) => "Choose a project to see your steps.",
            (Self::Steps, true) => "No open steps in any project.",
            (Self::Approvals, false) => "Choose a project to review work approvals.",
            (Self::Approvals, true) => "No work awaiting approval or approved in any project.",
            (Self::Answers, false) => "Choose a project to see answered questions.",
            (Self::Answers, true) => "No answered questions in any project.",
        }
    }
}

impl Shell {
    pub(in crate::view) fn chooser_tab(&self) -> Option<Tab> {
        if !self.all_projects() {
            return None;
        }
        if self.desk.decision == State::Steps {
            Some(Tab::Steps)
        } else if self.desk.decision == State::Go {
            Some(Tab::Approvals)
        } else if self.desk.decision == State::Questions
            && self.desk.answers == crate::answered::State::List
        {
            Some(Tab::Answers)
        } else {
            None
        }
    }

    pub(super) fn answers_at(&self, index: usize) -> usize {
        self.repo_questions(index)
            .iter()
            .filter(|q| q.header.status == docket_core::question::State::Answered)
            .count()
    }

    fn choice_numbers(&self, tab: Tab, repo: &docket_core::Repository) -> Option<String> {
        let index = self
            .model
            .as_ref()?
            .repos
            .iter()
            .position(|r| r.root == repo.root)?;
        match tab {
            Tab::Steps => match self.step_badge(index) {
                0 => None,
                1 => Some("1 step".into()),
                n => Some(format!("{n} steps")),
            },
            Tab::Answers => match self.answers_at(index) {
                0 => None,
                1 => Some("1 answer".into()),
                n => Some(format!("{n} answers")),
            },
            Tab::Approvals => {
                let ready = self.go_count(index);
                // Count the same set as Work approvals after include_blocked,
                // without computing pickup and slot details for every checkout.
                let n = repo
                    .list(None, None)
                    .into_iter()
                    .filter(|ticket| {
                        repo.go_source(&ticket.id).is_some()
                            && repo.finished_epic(&ticket.id).is_none()
                    })
                    .count();
                (ready > 0 || n > 0).then(|| format!("{ready} ready · {n} approved"))
            }
        }
    }

    fn open_choice(&mut self, root: &Path, tab: Tab, cx: &mut Context<Self>) {
        self.choose_project(root.to_owned(), cx);
        if self.all_projects() {
            return;
        }
        match tab {
            Tab::Steps => self.navigate(Event::ShowSteps, cx),
            Tab::Approvals => self.navigate(Event::ShowGo, cx),
            Tab::Answers => self.show_answers(cx),
        }
    }

    pub(super) fn choose_pane(&self, tab: Tab, t: Theme, cx: &Context<Self>) -> Div {
        let mut rows = Vec::new();
        for repo in self.ticket_repos() {
            let Some(numbers) = self.choice_numbers(tab, repo) else {
                continue;
            };
            let name = crate::model::name(&repo.root);
            let root = repo.root.clone();
            let key_root = root.clone();
            rows.push(
                row()
                    .id(SharedString::from(format!("choose-{}", root.display())))
                    .map(crate::hit!(format!("choose {name}")))
                    .map(crate::hit!(format!("choose {name} {numbers}")))
                    .focusable()
                    .tab_stop(true)
                    .cursor_pointer()
                    .flex_none()
                    .h(px(46.))
                    .px(px(14.))
                    .rounded(px(8.))
                    .bg(rgb(t.wash(t.foreground, 6)))
                    .border_1()
                    .border_color(rgb(t.muted))
                    .hover(|s| s.border_color(rgb(t.accent)))
                    .focus_visible(|s| s.border_color(rgb(t.accent)))
                    .child(
                        t.mark(&name)
                            .map(crate::hit!(format!("choice mark {name}"))),
                    )
                    .child(div().min_w_0().truncate().child(name))
                    .child(
                        div()
                            .flex_none()
                            .text_color(rgb(t.muted))
                            .child(format!("· {numbers}")),
                    )
                    .child(div().flex_1())
                    .child(div().text_color(rgb(t.accent)).text_xl().child("›"))
                    .on_click(cx.listener(move |s, _, _, cx| s.open_choice(&root, tab, cx)))
                    .on_key_down(cx.listener(move |s, e: &gpui::KeyDownEvent, _, cx| {
                        if !e.is_held && matches!(e.keystroke.key.as_str(), "enter" | "space") {
                            s.open_choice(&key_root, tab, cx);
                            cx.stop_propagation();
                        }
                    })),
            );
        }
        let prompt = tab.prompt(rows.is_empty());
        stack().flex_1().min_h_0().child(
            stack()
                .id("choose-project")
                .overflow_y_scroll()
                .min_h_0()
                .p_4()
                .gap(px(12.))
                .text_sm()
                .on_key_down(cx.listener(Self::approval_tab))
                .child(div().map(crate::hit!(prompt)).child(prompt))
                .children(rows),
        )
    }
}
