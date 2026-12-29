use super::{
    Card, Fold, Lanes, Page, Shell, Theme, Ticket, View, control, deck_rank, fact, key, muted, row,
    stack, tone,
};
use crate::{backlog::Place, menu::row as menu, model, theme::Icon};
use docket_core::{Repository, TicketType, graph::State};
use gpui::{Div, FontWeight, Stateful, div, prelude::*, px, relative, rgb};

use super::super::{
    Day,
    work::{Activity, Epic, Project, parents},
};

const ALIGNED: u32 = 870;
const TWO_PANELS: u32 = 1100;
const LATEST: usize = 5;

fn heading(label: &str, size: f32) -> Div {
    div()
        .text_size(px(size))
        .font_weight(FontWeight::SEMIBOLD)
        .child(label.to_owned())
}

fn separator(t: Theme) -> Div {
    div().border_t_1().border_color(rgb(t.border))
}

// These columns are shared by the header, epics and standalone tickets.
fn count_column(content: Div) -> Div {
    content.w(px(52.)).flex_none()
}

fn fact_column(content: Div) -> Div {
    content.w(relative(0.54)).flex_none()
}

fn action_column() -> Div {
    div().w(px(32.)).flex_none()
}

fn table_row() -> Div {
    row().items_center().gap_2().px_2()
}

impl View<'_> {
    pub(super) fn overview(
        &self,
        scope: &[std::path::PathBuf],
        lanes: &Lanes,
        page: &Page,
        cx: &Context<Shell>,
    ) -> Div {
        let mut repos: Vec<_> = self
            .shell
            .home_status_repos()
            .filter(|repo| scope.contains(&repo.root))
            .collect();
        if self.all
            && let Some(model) = &self.shell.model
        {
            let order = crate::view::Picker::project_order(model);
            repos.sort_by_key(|repo| order.iter().position(|root| *root == repo.root));
        }
        let work = self.open_work(&repos, lanes, cx);
        let landed = self.landed(&repos, None, page, cx);
        if self.width >= TWO_PANELS {
            row()
                .w_full()
                .items_start()
                .child(work.flex_none().w(relative(0.59)))
                .child(landed)
        } else {
            stack().w_full().child(work).child(landed)
        }
    }

    pub(super) fn epic_overview(
        &self,
        repo: &Repository,
        parent: &docket_core::Ticket,
        lanes: &Lanes,
        page: &Page,
        cx: &Context<Shell>,
    ) -> Option<Div> {
        let work = Project::read(repo, lanes);
        let indent = work
            .epics
            .iter()
            .find(|row| row.ticket.id == parent.id)
            .map_or(1, |row| row.depth.saturating_add(1));
        let mut children = work
            .epics
            .into_iter()
            .filter(|row| parents(repo, row.ticket).any(|epic| epic.id == parent.id))
            .peekable();
        let landed = lanes
            .has_tickets
            .then(|| self.landed(&[repo], Some(&parent.id), page, cx));
        let feedback = self.shell.epic_message(repo, self.t, cx);
        if children.peek().is_none() {
            return match (landed, feedback) {
                (None, None) => None,
                (landed, feedback) => {
                    Some(stack().max_w(px(720.)).children(landed).children(feedback))
                }
            };
        }
        let subepics = self
            .panel()
            .child(heading("Sub-epics", 16.))
            .children(self.epic_columns())
            .children(children.map(|mut child| {
                child.depth = child.depth.saturating_sub(indent);
                self.epic_row(repo, &child, cx)
            }))
            .children(feedback);
        Some(match landed {
            Some(landed) if self.width >= TWO_PANELS => row()
                .items_start()
                .child(subepics.flex_none().w(relative(0.59)))
                .child(landed),
            Some(landed) => stack().child(subepics).child(landed),
            None => subepics,
        })
    }

    fn epic_columns(&self) -> Option<Div> {
        let t = self.t;
        (self.width >= ALIGNED).then(|| {
            table_row()
                .py_1()
                .text_size(px(11.))
                .child(muted(t, "Epic").flex_1())
                .child(count_column(muted(t, "Closed")))
                .child(fact_column(muted(t, "What’s happening")))
                .child(action_column())
        })
    }

    fn open_work(&self, repos: &[&Repository], lanes: &Lanes, cx: &Context<Shell>) -> Div {
        let t = self.t;
        let mut section = self.panel().child(heading("Epics and other work", 16.));
        let mut has_work = false;
        for repo in repos {
            let work = Project::read(repo, lanes);
            let feedback = self.shell.epic_message(repo, t, cx);
            let has_rows = !work.epics.is_empty() || !work.standalone.is_empty();
            if !has_rows && feedback.is_none() {
                continue;
            }
            has_work |= has_rows;
            let mut project = stack().gap_0();
            if self.all {
                let name = model::name(&repo.root);
                project = project.child(
                    div()
                        .py_1()
                        .child(heading(&name, 13.).text_color(rgb(t.badge_hue(&name)))),
                );
            }
            if !work.epics.is_empty() {
                project = project.children(self.epic_columns());
            }
            for epic in &work.epics {
                project = project.child(self.epic_row(repo, epic, cx));
            }
            if !work.standalone.is_empty() {
                project = project.child(
                    div()
                        .pt_2()
                        .pb_1()
                        .child(heading("Not in an epic", 13.).text_color(rgb(t.muted))),
                );
            }
            for (card, blocker) in work.standalone {
                let reason = blocker
                    .or(card.reason.as_deref())
                    .filter(|r| *r != card.state.label());
                let info = row()
                    .gap_0()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(tone(t, card.state)))
                            .flex_none()
                            .child(card.state.label()),
                    )
                    .children(
                        reason.map(|r| muted(t, format!(" · {r}")).text_size(px(12.)).truncate()),
                    );
                let name = self
                    .ticket_link(&card.ticket, &card.title, "standalone", cx)
                    .map(crate::hit!(format!(
                        "Home work {} {}",
                        card.ticket.id,
                        card.state.label()
                    )));
                let entry = if self.width >= ALIGNED {
                    table_row()
                        .min_h(px(25.))
                        .child(name.flex_1())
                        .child(count_column(div()))
                        .child(fact_column(info))
                        .child(action_column())
                } else {
                    stack().gap_0().px_2().py_1().child(name).child(info)
                };
                project = project.child(separator(t).child(entry));
            }
            section = section.child(project.children(feedback));
        }
        if !has_work {
            section = section.child(self.empty("No open work."));
        }
        if self.all {
            let parked = self.shell.model.as_ref().map_or(0, |m| m.parked.len());
            if parked != 0 {
                let noun = if parked == 1 { "project" } else { "projects" };
                section = section.child(
                    muted(t, format!("{parked} parked {noun} not shown"))
                        .pt_1()
                        .text_size(px(12.)),
                );
            }
        }
        section
    }

    fn epic_menu(&self, repo: &Repository, id: &str, cx: &Context<Shell>) -> Div {
        let t = self.t;
        let (root, target) = (repo.root.clone(), id.to_owned());
        let mut actions = vec![menu::Item::action(
            "Move to Backlog",
            Icon::Archive,
            move |s, w, cx| {
                s.begin_park(&root, Place::Epic, &target, t, w, cx);
            },
        )];
        if repo.finished_epic(id).is_some_and(|n| n > 0) {
            let (root, target) = (repo.root.clone(), id.to_owned());
            actions.push(
                menu::Item::action("Close epic", Icon::Error, move |s, _, cx| {
                    s.begin_close_epic(root.clone(), &target, cx);
                })
                .danger(),
            );
        }
        action_column().child(menu::rail(
            &format!("home-{}", repo.root.display()),
            id,
            div(),
            actions,
            t,
            cx,
        ))
    }

    fn epic_ticket_status(&self, card: &Card, blocker: Option<&str>) -> Div {
        let t = self.t;
        let state = card.state.label();
        let detail = blocker.map_or_else(|| fact(card), str::to_owned);
        let reason = if detail.is_empty() || detail == state {
            String::new()
        } else {
            format!(" · {detail}")
        };
        // Same ticket and queue place as the lane card. Child activity is a separate line.
        row()
            .items_center()
            .gap_0()
            .text_size(px(12.))
            .map(crate::hit!(format!(
                "Home epic ticket {} {state}{reason}",
                card.ticket.id
            )))
            .child(muted(t, "Epic ticket: ").flex_none())
            .child(
                div()
                    .text_color(rgb(tone(t, card.state)))
                    .flex_none()
                    .child(state),
            )
            .children(deck_rank(card).map(|rank| muted(t, format!(" {rank}")).flex_none()))
            .child(muted(t, reason).truncate())
    }

    fn epic_name(&self, repo: &Repository, epic: &Epic<'_>, cx: &Context<Shell>) -> Div {
        let t = self.t;
        let (root, id) = (repo.root.clone(), epic.ticket.id.clone());
        let key = key(
            "epic",
            &Ticket {
                root: Some(root.clone()),
                id: id.clone(),
            },
        );
        let name = self.work_link(key, &epic.ticket.title, cx, move |s, cx| {
            s.open_home_epic(root.clone(), id.clone(), cx);
        });
        let indent = [0., 18., 36., 54.].get(epic.depth).copied().unwrap_or(72.);
        row()
            .items_center()
            .gap_2()
            .pl(px(indent))
            .children((epic.depth > 0).then(|| muted(t, "↳").text_size(px(12.)).flex_none()))
            .child(name)
    }

    fn epic_row(&self, repo: &Repository, epic: &Epic<'_>, cx: &Context<Shell>) -> Div {
        let t = self.t;
        let id = &epic.ticket.id;
        let name = self.epic_name(repo, epic, cx);
        let menu = self.epic_menu(repo, id, cx);
        let progress = if epic.total == 0 {
            "—".into()
        } else {
            format!("{}/{}", epic.closed, epic.total)
        };
        let hue = match epic.activity {
            Activity::Moving => t.color(State::Building),
            Activity::Held => t.color(State::Blocked),
            Activity::Finished => t.closed,
            Activity::Waiting => t.muted,
        };
        let waiting = epic
            .blocker
            .map(|(reason, count)| format!("· {count} waiting for: {reason}"));
        let rollup = row()
            .items_center()
            .gap_2()
            .text_size(px(12.))
            .map(crate::hit!(
                format!(
                    "Home epic child work {id} {} {}",
                    epic.summary,
                    waiting.as_deref().unwrap_or_default()
                )
                .trim_end()
                .to_owned()
            ))
            .when(
                epic.own.is_some() || matches!(epic.activity, Activity::Moving | Activity::Held),
                |d| d.child(muted(t, "Child work:").flex_none()),
            )
            .child(
                div()
                    .flex_none()
                    .text_color(rgb(hue))
                    .child(epic.summary.clone()),
            )
            .children(waiting.map(|reason| muted(t, reason).truncate()));
        let info = stack()
            .gap_0()
            .when_some(epic.own, |d, (card, blocker)| {
                d.py(px(3.)).child(self.epic_ticket_status(card, blocker))
            })
            .child(rollup);
        let count = muted(t, progress).text_size(px(12.));
        let entry = if self.width >= ALIGNED {
            table_row()
                .min_h(px(29.))
                .child(name.flex_1())
                .child(count_column(count))
                .child(fact_column(info))
                .child(menu)
        } else {
            stack()
                .gap_0()
                .px_2()
                .pb_1()
                .child(
                    row()
                        .gap_2()
                        .items_center()
                        .child(name.flex_1())
                        .child(count.flex_none())
                        .child(menu),
                )
                .child(info)
        };
        separator(t)
            .map(crate::hit!(format!(
                "Home epic {id} {}/{} {}",
                epic.closed, epic.total, epic.summary
            )))
            .child(entry)
            .children(
                self.shell
                    .epic_confirmation(repo, id, t, cx)
                    .map(|editor| div().p_2().child(editor)),
            )
    }

    fn ticket_link(
        &self,
        ticket: &Ticket,
        label: &str,
        kind: &str,
        cx: &Context<Shell>,
    ) -> Stateful<Div> {
        let target = ticket.clone();
        self.work_link(key(kind, ticket), label, cx, move |s, cx| {
            s.home_ticket(&target, cx);
        })
    }

    fn work_link(
        &self,
        id: gpui::SharedString,
        label: &str,
        cx: &Context<Shell>,
        action: impl Fn(&mut Shell, &mut Context<Shell>) + Clone + 'static,
    ) -> Stateful<Div> {
        let t = self.t;
        control(
            t,
            id,
            label,
            row()
                .gap_1()
                .items_center()
                .child(div().text_size(px(13.)).truncate().child(label.to_owned()))
                .child(muted(t, "→").flex_none().text_size(px(11.))),
            cx,
            action,
        )
        .hover(move |d| d.text_color(rgb(t.accent)).underline())
        .min_w_0()
    }

    fn landed(
        &self,
        repos: &[&Repository],
        epic: Option<&str>,
        page: &Page,
        cx: &Context<Shell>,
    ) -> Div {
        let today = jiff::Zoned::now().date();
        let [a, b] = [Some(today), today.yesterday().into_iter().next()].map(|date| {
            let date = date.map(|d| d.to_string());
            let mut records: Vec<_> = repos
                .iter()
                .flat_map(|repo| {
                    let order = page.closures.get(&repo.root);
                    let date = date.as_deref();
                    repo.list(Some("closed"), None)
                        .into_iter()
                        .filter(move |record| {
                            record.ticket_type != TicketType::Epic
                                && date.is_some()
                                && record.closed.as_deref() == date
                                && epic
                                    .is_none_or(|id| parents(repo, record).any(|row| row.id == id))
                        })
                        .map(move |record| {
                            (
                                order.and_then(|o| o.get(&record.id)).copied(),
                                *repo,
                                record,
                            )
                        })
                })
                .collect();
            records.sort_by_key(|&(order, _, _)| std::cmp::Reverse(order));
            records
        });
        let panel = self.panel().child(heading("Landed", 16.));
        if a.is_empty() && b.is_empty() {
            return panel.child(self.empty("Nothing landed today or yesterday."));
        }
        panel
            .child(self.landed_day(Day::Today, &a, cx))
            .child(self.landed_day(Day::Yesterday, &b, cx).pt_2())
    }

    fn landed_day(&self, date: Day, records: &[Landed<'_>], cx: &Context<Shell>) -> Div {
        let t = self.t;
        let fold = Fold::Landed(date);
        let expanded = self.folded(&fold);
        let label = match date {
            Day::Today => "Today",
            Day::Yesterday => "Yesterday",
        };
        let mut day = stack().gap_0().child(
            row()
                .items_center()
                .gap_2()
                .pb_1()
                .map(crate::hit!(format!("Landed {label} {}", records.len())))
                .child(heading(label, 13.))
                .child(
                    t.pill(t.closed)
                        .text_size(px(11.))
                        .px(px(6.))
                        .child(records.len().to_string()),
                ),
        );
        for (_, repo, record) in records
            .iter()
            .take(if expanded { records.len() } else { LATEST })
        {
            let project = model::name(&repo.root);
            let target = Ticket {
                root: Some(repo.root.clone()),
                id: record.id.clone(),
            };
            let name = self
                .ticket_link(&target, &record.title, "landed", cx)
                .map(crate::hit!(format!("Landed {}", record.id)));
            day = day.child(
                separator(t).child(
                    row()
                        .gap_2()
                        .items_center()
                        .min_h(px(25.))
                        .child(name.flex_1())
                        .children(self.all.then(|| {
                            muted(t, project.clone())
                                .text_color(rgb(t.badge_hue(&project)))
                                .text_size(px(11.))
                                .flex_none()
                        })),
                ),
            );
        }
        if records.is_empty() {
            day = day.child(self.empty("Nothing landed."));
        }
        if records.len() > LATEST {
            let label = if expanded {
                "Show fewer ↑".to_owned()
            } else {
                format!("Show {} more ↓", records.len().saturating_sub(LATEST))
            };
            day = day.child(div().pt_1().child(self.toggle(fold, &label, cx)));
        }
        day
    }
}

type Landed<'a> = (
    Option<(i64, usize)>,
    &'a Repository,
    &'a docket_core::Ticket,
);
