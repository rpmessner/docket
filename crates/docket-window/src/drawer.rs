pub(super) mod ticket_rules;

use crate::{Shell, epic_progress::EpicProgress, markdown};
use docket_core::{Repository, Status, Ticket, TicketType, graph};

use std::io::{self, Read};

mod custom_steps;

#[derive(Default)]
pub(super) struct Sections {
    waiting: Vec<String>,
    unblocks: Vec<String>,
    children: Vec<String>,
    pub documents: Vec<String>,
    question: bool,
    step_results: Option<io::Result<Vec<docket_core::doc::StepResult>>>,
    blocks: Option<Vec<markdown::Block>>,
    document_path: Option<std::path::PathBuf>,
    listing_failed: bool,
    ticket_rules: Option<Result<ticket_rules::Card, String>>,
}

fn read_file(repo: &Repository, id: &str, name: &str) -> io::Result<String> {
    read_path(&repo.root, &format!("builds/{id}/{name}"))
}
pub(super) fn read_path(root: &std::path::Path, path: &str) -> io::Result<String> {
    let mut file = docket_platform::open_beneath(root, std::path::Path::new(path))?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("not a document"));
    }
    let mut text = String::new();
    file.read_to_string(&mut text)?;
    Ok(text)
}
impl Sections {
    fn groups(&self) -> impl Iterator<Item = (&'static str, &[String])> {
        [
            ("Waiting on", self.waiting.as_slice()),
            ("Unblocks", self.unblocks.as_slice()),
        ]
        .into_iter()
        .chain((!self.children.is_empty()).then_some(("Children", self.children.as_slice())))
    }
    pub(super) fn links(&self, id: &str) -> bool {
        self.groups().any(|(_, ids)| ids.iter().any(|s| s == id))
    }
    fn read(repo: &Repository, ticket: &Ticket, document: Option<&str>, question: bool) -> Self {
        let open_first = |mut tickets: Vec<&Ticket>| {
            tickets.sort_by_key(|t| t.status() == Status::Closed);
            tickets.into_iter().map(|t| t.id.clone()).collect()
        };
        let listing = graph::drawer_documents(&repo.root, &ticket.id);
        let (documents, listing_failed) = match listing {
            Ok(files) => (files, false),
            Err(_error) => (Vec::new(), true),
        };
        let mut document_path = None;
        let blocks = match document {
            None => Some(markdown::parse(&ticket.body)),
            Some(name) if documents.iter().any(|d| d == name) => {
                match read_file(repo, &ticket.id, name) {
                    Ok(text) => {
                        document_path = Some(repo.root.join("builds").join(&ticket.id).join(name));
                        Some(markdown::document(&text))
                    }
                    Err(_error) => None,
                }
            }
            Some(_) => None,
        };
        let tickets = repo.list(None, None);
        Self {
            waiting: {
                let mut ids = ticket.blocked_by.clone();
                ids.sort_by_key(|id| repo.blocker_closed(ticket, id));
                ids
            },
            unblocks: open_first(
                tickets
                    .iter()
                    .copied()
                    .filter(|t| t.blocked_by.contains(&ticket.id))
                    .collect(),
            ),
            children: open_first(
                tickets
                    .into_iter()
                    .filter(|t| t.parent.as_ref() == Some(&ticket.id))
                    .collect(),
            ),
            documents,
            question,
            step_results: document
                .is_none()
                .then(|| docket_core::doc::read_step_results(&repo.root, &ticket.id)),
            blocks,
            document_path,
            listing_failed,
            ticket_rules: document
                .is_none()
                .then(|| ticket_rules::Card::read(&repo.root, &ticket.id))
                .flatten(),
        }
    }
}
impl Shell {
    pub(super) fn ticket_id(&self) -> Option<&str> {
        if self.screen.graph() {
            self.graph.state().0
        } else {
            self.selected.as_deref()
        }
    }
    pub(super) fn refresh_drawer(&mut self) {
        self.reconcile_pause_reader();
        self.reconcile_first_reader();
        let next = self.read_drawer();
        if self.drawer.document_path != next.document_path
            || (next.document_path.is_some() && self.drawer.blocks != next.blocks)
        {
            self.mermaid.replace(if next.document_path.is_some() {
                next.blocks.as_deref().unwrap_or_default()
            } else {
                &[]
            });
        }
        if !self.ticket_rule_editor.as_ref().is_some_and(|editor| {
            self.ticket_id()
                .zip(self.repo())
                .is_some_and(|(id, repo)| editor.matches(&repo.root, id))
                && next.ticket_rules.is_some()
        }) {
            self.ticket_rule_editor = None;
        }
        self.drawer = next;
    }

    fn read_drawer(&self) -> Sections {
        if !self.screen.drawer() {
            return Sections::default();
        }
        let Some(repo) = self.repo() else {
            return Sections::default();
        };
        let Some(ticket) = self.ticket_id().and_then(|id| repo.get(id)) else {
            return Sections::default();
        };
        if let Some(watch) = self
            .model
            .as_ref()
            .and_then(|m| m.stage_feed.watch.as_ref())
        {
            let dir = repo.root.join("builds").join(&ticket.id);
            for path in [&dir, &dir.join("evidence")] {
                if path.symlink_metadata().is_ok_and(|m| m.is_dir()) {
                    drop(watch.directory(path));
                }
            }
        }
        let question = self.waiting_question(&ticket.id).is_some();
        Sections::read(repo, ticket, self.document.as_deref(), question)
    }
}

use crate::{
    Event, kit,
    theme::{Icon, Theme},
};
use gpui::{Div, FontWeight, div, prelude::*, px, rgb};

fn ruled_row(divider: bool, t: Theme) -> Div {
    div().py(px(7.)).when(divider, |row| {
        row.border_b_1()
            .border_color(gpui::Hsla::from(rgb(t.border)).opacity(0.45))
    })
}

struct RelationRow<'a> {
    label: &'static str,
    index: usize,
    id: &'a str,
    blocker_label: &'a str,
    other: &'a Ticket,
    status: crate::display_state::StatusLabel,
    paused: bool,
    column: Option<gpui::Pixels>,
    divider: bool,
}

fn relation_row(row: &RelationRow<'_>, t: Theme, cx: &Context<Shell>) -> gpui::Stateful<Div> {
    let text = |value: String| crate::selection::Pane::Reader.plain(cx, value);
    let target = row.id.to_owned();
    let title_color = if row.other.status() == Status::Closed {
        t.closed
    } else {
        t.foreground
    };
    let label = row.status.label();
    let status = t
        .pill(row.status.color(t))
        .gap_1()
        .child(row.status.mark(t, 11.))
        .child(label)
        .map(crate::hit!(format!("{} {} {label}", row.label, row.id)))
        .map(crate::hit!(format!("{} {} status", row.label, row.id)));
    ruled_row(row.divider, t)
        .id((row.label, row.index))
        .map(crate::hit!(format!("{} {}", row.label, row.id)))
        .flex()
        .items_center()
        .gap_2()
        .cursor_pointer()
        .hover(move |d| d.bg(rgb(t.surface)))
        .child(t.ticket_id(row.blocker_label.to_owned(), true, cx))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(rgb(title_color))
                .map(crate::hit!(format!("{} {} title", row.label, row.id)))
                .child(text(row.other.title.clone())),
        )
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap_1()
                .when(row.paused, |column| {
                    column.child(
                        crate::pause::badge(t)
                            .map(crate::hit!(format!("{} {} Paused", row.label, row.id))),
                    )
                })
                .when_some(row.column, Styled::w)
                .child(status),
        )
        .on_click(cx.listener(move |s, event, _, cx| {
            if s.selection.is_click(event) {
                s.activate(Event::Pick, Some(target.clone()), cx);
            }
        }))
}

fn heading(text: impl Into<String>, t: Theme, cx: &Context<Shell>) -> Div {
    div()
        .pt_2()
        .text_xs()
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(t.muted))
        .child(crate::selection::Pane::Reader.plain(cx, text.into()))
}
impl Shell {
    pub(super) fn write_go(&mut self, target: Option<&str>, enabled: bool) -> Result<(), String> {
        let id = target
            .filter(|id| Some(*id) == self.ticket_id())
            .ok_or("Open that ticket first.")?;
        let index = self.ticket_index().ok_or("Repository unavailable.")?;
        let checkout = self
            .model
            .as_mut()
            .and_then(|model| model.repos.get_mut(index))
            .ok_or("Repository unavailable.")?;
        let crate::model::Health::Readable(repo) = &mut checkout.health else {
            return Err("Repository unavailable.".into());
        };
        Repository::discover(&repo.root)
            .and_then(|_| repo.edit_go(id, enabled, Some(docket_core::Role::Owner)))
            .map_err(|e| format!("Go not saved. {}. Try again.", crate::model::cause(&e)))?;
        if enabled {
            crate::jev::after_go(&repo.root);
        }
        Ok(())
    }

    pub(super) fn reader_gutter(&self) -> gpui::Pixels {
        px(if self.split_visible() { 10. } else { 16. })
    }

    fn document_bar(&self, bar: Div, t: Theme, cx: &Context<Self>) -> Div {
        let doc_name = self
            .evidence
            .name()
            .or(self.document.as_deref())
            .unwrap_or("Document")
            .to_owned();
        let doc_tip = doc_name.clone();
        bar.when_some(self.ticket_id(), |d, id| {
            let id = id.to_owned();
            d.child(
                div()
                    .flex()
                    .items_center()
                    .flex_none()
                    .gap_0()
                    .child(kit::icon_button(
                        t,
                        "back",
                        "Back to ticket",
                        Icon::Left,
                        32.,
                        kit::State::Rest,
                        cx.listener(|s, _, _, cx| s.navigate(Event::Back, cx)),
                    ))
                    .child(
                        t.ticket_id_style(div().flex_none(), true, cx)
                            .id("document-ticket")
                            .map(crate::hit!("document ticket"))
                            .cursor_pointer()
                            .hover(Styled::underline)
                            .child(id)
                            .on_click(cx.listener(|s, _, _, cx| s.navigate(Event::Back, cx))),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .text_sm()
                    .text_color(rgb(t.muted))
                    .child("/"),
            )
        })
        .child(
            div()
                .id("document-name")
                .map(crate::hit!("document name"))
                .flex_1()
                .min_w_0()
                .truncate()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(t.foreground))
                .role(gpui::Role::Heading)
                .aria_label(doc_name.clone())
                .tooltip(move |_, cx| {
                    cx.new(|_| crate::connection::Tip(doc_tip.clone(), t))
                        .into()
                })
                .child(crate::selection::Pane::Title.plain(cx, doc_name)),
        )
    }

    fn reader_bar(&self, t: Theme, ticket: Option<&Ticket>, cx: &Context<Self>) -> Div {
        let scrolled = self.scroll.drawer.offset().y < px(0.);
        let bar = div()
            .flex()
            .items_center()
            .flex_none()
            .gap_2()
            .px(self.reader_gutter())
            .py_3()
            .bg(rgb(t.surface))
            .border_b_2()
            .border_color(rgb(if scrolled { t.accent } else { t.muted }))
            .map(crate::hit!("reader header"));
        let bar = if self.screen.document() {
            self.document_bar(bar, t, cx)
        } else {
            let id = self.ticket_id().unwrap_or_default().to_owned();
            bar.child(
                t.ticket_id_style(div().flex_1().min_w_0().truncate(), false, cx)
                    .id("reader-number")
                    .when_some(ticket, |number, ticket| {
                        let title = ticket.title.clone();
                        number
                            .role(gpui::Role::Heading)
                            .aria_label(format!("{id}: {title}"))
                            .tooltip(move |_, cx| {
                                cx.new(|_| crate::connection::Tip(title.clone(), t)).into()
                            })
                    })
                    .child(crate::selection::Pane::Title.plain(cx, id)),
            )
        };
        bar.child(kit::icon_button(
            t,
            "close-ticket",
            "Close",
            Icon::Error,
            66.,
            kit::State::Rest,
            cx.listener(|s, _, _, cx| s.navigate(Event::Close, cx)),
        ))
    }

    pub(super) fn ticket_reading(&self, t: Theme, repo: &Repository, cx: &Context<Self>) -> Div {
        let ticket = self.ticket_id().and_then(|id| repo.get(id));
        let document = self.screen.document();
        let mut content = div()
            .id("ticket")
            .map(crate::hit!("reader body"))
            .track_scroll(&self.scroll.drawer)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .when(!document, Styled::overflow_x_hidden);
        content = match self.ticket_id() {
            _ if let Some(page) = self.evidence_view(t, cx) => content.child(page),
            None => content.child("Pick a ticket to read it here."),
            Some(id) => {
                if let Some(ticket) = repo.get(id) {
                    content.child(self.details(t, repo, ticket, cx))
                } else {
                    content.child(format!(
                        "{id} was removed. Close this ticket and pick another."
                    ))
                }
            }
        };
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .w_full()
            .map(crate::hit!("reader panel"))
            .bg(rgb(t.chrome))
            .child(self.reader_bar(t, ticket, cx))
            .children(self.evidence.error.as_ref().map(|e| {
                div()
                    .map(crate::hit!("reader error"))
                    .px(self.reader_gutter())
                    .pt_2()
                    .text_color(rgb(t.colors[2]))
                    .child(e.replacen("Go not saved.", "Approval not saved.", 1))
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .mx(self.reader_gutter())
                    .my_3()
                    .overflow_hidden()
                    .map(crate::hit!("reader viewport"))
                    .when(document, |d| d.map(crate::hit!("document viewport")))
                    .child(crate::scroll_cue::wrap(
                        content,
                        &self.scroll.drawer,
                        t.chrome,
                        t,
                    )),
            )
            .children(
                ticket
                    .filter(|ticket| {
                        !self.saved_columns_view()
                            && !document
                            && ticket.status() != Status::Closed
                            && self.unreadable_record(repo, ticket).is_none()
                    })
                    .map(|ticket| self.reader_approval(repo, ticket, t, cx)),
            )
            .when(self.saved_columns_view() && !document, |body| {
                body.children(
                    ticket
                        .and_then(|ticket| self.reader_chat(&ticket.id, t, cx))
                        .map(|(button, error)| {
                            div()
                                .flex()
                                .items_center()
                                .justify_end()
                                .gap_2()
                                .px_3()
                                .py_2()
                                .children(error)
                                .child(button)
                        }),
                )
            })
    }
    fn question_link(
        &self,
        ticket: &str,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<gpui::Stateful<Div>> {
        let id = self.waiting_question(ticket)?.header.id.clone();
        let root = self.repo()?.root.clone();
        Some(
            div()
                .id("question")
                .map(crate::hit!("View open question"))
                .cursor_pointer()
                .text_color(rgb(t.accent))
                .hover(Styled::underline)
                .child("View open question →")
                .on_click(cx.listener(move |s, _, _, cx| {
                    if s.all_projects() {
                        s.ticket_question(&root, &id, cx);
                    } else {
                        s.activate(Event::ShowQuestions, Some(id.clone()), cx);
                    }
                })),
        )
    }
    fn click_document(&mut self, name: &str, cx: &mut Context<Self>) {
        self.handled_release = true;
        self.source = "click";
        self.evidence.error = self.open_listed(name).err();
        self.source = "window";
        self.evidence.launch(cx);
        cx.notify();
    }
    fn reader_ticket_status(
        &self,
        repo: &Repository,
        ticket: &Ticket,
    ) -> Option<crate::display_state::Display> {
        (ticket.ticket_type != TicketType::Epic).then(|| {
            if self.saved_columns_view() {
                self.saved_ticket_display(repo, ticket)
            } else {
                self.ticket_display(repo, ticket)
            }
        })
    }

    #[cfg(test)]
    pub(crate) fn parity_reader(
        &self,
        repo: &Repository,
        ticket: &Ticket,
    ) -> Option<crate::display_state::ParityStatus> {
        self.reader_ticket_status(repo, ticket)
            .map(crate::display_state::Display::parity)
    }

    fn ticket_metadata(
        &self,
        repo: &Repository,
        ticket: &Ticket,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let text = |value: String| crate::selection::Pane::Reader.plain(cx, value);
        let metadata = format!("· {} · P{}", ticket.ticket_type.as_str(), ticket.priority);
        let Some(reading) = self.reader_ticket_status(repo, ticket) else {
            let mut progress = EpicProgress::default();
            for child in self.drawer.children.iter().filter_map(|id| repo.get(id)) {
                progress.add(self.ticket_display(repo, child).status.lane());
            }
            return div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .map(crate::hit!("Reader epic progress"))
                .child(text("Children:".into()))
                .child(progress.render(t, &ticket.id, text))
                .child(text(metadata));
        };
        let label = reading.label();
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x_2()
            .gap_y_1()
            .text_xs()
            .child(
                reading
                    .status
                    .text(t)
                    .child(text(label.into()))
                    .map(crate::hit!(format!("Reader status {label}"))),
            )
            .child(text(metadata))
            .when_some(
                reading.reason.filter(|_| ticket.status() != Status::Closed),
                |row, reason| {
                    row.child(
                        div()
                            .min_w_0()
                            .pl_2()
                            .border_l_1()
                            .border_color(rgb(t.border))
                            .map(crate::hit!("reader status reason"))
                            .map(crate::hit!(format!("Reader {} · {reason}", ticket.id)))
                            .child(text(reason)),
                    )
                },
            )
            .when(
                !self.saved_columns_view()
                    && repo.pause_for(&ticket.id).is_some()
                    && self.build_reading(&ticket.id) != Some(true),
                |row| row.child(crate::pause::badge(t).map(crate::hit!("Reader status Paused"))),
            )
    }
    fn details(&self, t: Theme, repo: &Repository, ticket: &Ticket, cx: &Context<Self>) -> Div {
        let mut body = div().flex().flex_col().gap_1().pb_4();
        let text = |value: String| crate::selection::Pane::Reader.plain(cx, value);
        if let Some(name) = &self.document {
            if self.drawer.blocks.is_none() {
                return body.child(format!("Could not read builds/{}/{name}. Check that the file exists and is readable text.",ticket.id));
            }
        } else {
            body = body.child(
                div()
                    .text_size(px(18.))
                    .font_weight(FontWeight::BOLD)
                    .line_height(px(24.))
                    .mb_2()
                    .child(text(ticket.title.clone())),
            );
            let trial = self.trial_card(&ticket.id, crate::selection::Pane::Reader, t, cx);
            body = body.child(self.ticket_metadata(repo, ticket, t, cx));
            body = body.children(trial);
            if !ticket.labels.is_empty() {
                body = body.child(text(ticket.labels.join(" · ")));
            }
            let mut dates = format!("Created {}", ticket.created);
            if let Some(date) = &ticket.closed {
                dates.push_str(" · Closed ");
                dates.push_str(date);
            }
            body = body.child(div().text_xs().text_color(rgb(t.muted)).child(text(dates)));
            let card =
                self.ticket_rules_card(self.drawer.ticket_rules.as_ref(), repo, ticket, t, cx);
            let replacing_body = self.ticket_rule_previewing() && card.is_some();
            body = body.children(card);
            if replacing_body {
                return body;
            }
            if let Some(Ok(results)) = &self.drawer.step_results
                && !results.is_empty()
            {
                body = body.child(custom_steps::results(t, results));
            }
            if self.drawer.question {
                body = body.children(self.question_link(&ticket.id, t, cx));
            }
            body = self.relationships(body, t, repo, ticket, cx);
            let docs_heading = if self.drawer.documents.is_empty() {
                "Documents".to_owned()
            } else {
                format!(
                    "Documents {}",
                    Theme::count_bracket(self.drawer.documents.len())
                )
            };
            body = body.child(heading(docs_heading, t, cx));
            if self.drawer.listing_failed {
                body =
                    body.child("Could not list documents. Check the build directory permissions.");
            } else if self.drawer.documents.is_empty() {
                body = body.child(text("None".into()));
            }
            body = self.document_links(body, t, cx);
        }
        self.markdown_body(body, t, ticket, cx)
    }
    fn foreign_ticket(
        &self,
        edge: &docket_core::ForeignBlocker,
        id: &str,
    ) -> Option<(usize, &Repository, &Ticket)> {
        let root = edge.repo.as_ref()?;
        let (index, checkout) = self
            .model
            .as_ref()?
            .repos
            .iter()
            .enumerate()
            .find(|(_, r)| &r.root == root)?;
        let repo = checkout.readable()?;
        Some((index, repo, repo.get(id)?))
    }
    pub(super) fn follow_blocker(&mut self, id: &str) -> Result<(), String> {
        let Some(edge) = self
            .repo()
            .and_then(|r| r.get(self.ticket_id()?))
            .and_then(|t| t.foreign_blockers.get(id))
        else {
            return Ok(());
        };
        let (index, _, _) = self
            .foreign_ticket(edge, id)
            .ok_or("Blocker unavailable.")?;
        self.change_repo(index);
        self.transition(Event::Switch, None)?;
        self.transition(Event::Home, None)
    }
    fn relationships(
        &self,
        mut body: Div,
        t: Theme,
        repo: &Repository,
        ticket: &Ticket,
        cx: &Context<Self>,
    ) -> Div {
        let text = |value: String| crate::selection::Pane::Reader.plain(cx, value);
        let no_blockers = self.drawer.waiting.is_empty() && self.drawer.unblocks.is_empty();
        if no_blockers
            && self.unreadable_record(repo, ticket).is_none()
            && repo.owner_hold(&ticket.id, self.live.as_ref()).is_none()
        {
            body = body.child(
                div()
                    .pt_1()
                    .text_xs()
                    .text_color(rgb(t.muted))
                    .child(text("No blockers".into())),
            );
        }
        for (label, ids) in self.drawer.groups() {
            if ids.is_empty() {
                continue;
            }
            body = body.child(heading(
                format!("{label} {}", Theme::count_bracket(ids.len())),
                t,
                cx,
            ));
            let entries: Vec<_> = ids
                .iter()
                .filter_map(|id| {
                    let foreign = ticket.foreign_blockers.get(id);
                    let other = repo.get(id).map(|ticket| (repo, ticket)).or_else(|| {
                        let (_, repo, ticket) = self.foreign_ticket(foreign?, id)?;
                        Some((repo, ticket))
                    });
                    if let Some(other) = other {
                        let (other_repo, other) = other;
                        Some((
                            id,
                            Ok((
                                other_repo,
                                other,
                                self.ticket_display(other_repo, other).status,
                            )),
                        ))
                    } else {
                        foreign.map(|edge| (id, Err(edge)))
                    }
                })
                .collect();
            let column = (label == "Children").then(|| {
                use docket_core::ticket_state::State as Work;
                let width = entries
                    .iter()
                    .filter_map(|(_, row)| {
                        let Ok((_, _, status)) = row else { return None };
                        Some(match status.0 {
                            Some(Work::NeedsApproval) => 130,
                            Some(Work::FinishingUp) => 96,
                            None
                            | Some(
                                Work::Building
                                | Work::OnDeck
                                | Work::Blocked
                                | Work::Stuck
                                | Work::Done,
                            ) => 74_u16,
                        })
                    })
                    .max()
                    .unwrap_or(74);
                px(f32::from(width))
            });
            let last = entries.len().saturating_sub(1);
            let mut rows = div().flex().flex_col();
            for (index, (id, entry)) in entries.into_iter().enumerate() {
                let divider = index < last;
                rows = match entry {
                    Ok((other_repo, other, status)) => rows.child(relation_row(
                        &RelationRow {
                            label,
                            index,
                            id,
                            blocker_label: ticket.blocker_label(id),
                            other,
                            status,
                            column,
                            paused: other_repo.pause_for(id).is_some()
                                && self.build_reading(id) != Some(true),
                            divider,
                        },
                        t,
                        cx,
                    )),
                    Err(edge) => rows.child(
                        ruled_row(divider, t)
                            .text_color(rgb(t.muted))
                            .child(text(format!("{} · unavailable", edge.label))),
                    ),
                };
            }
            body = body.child(rows);
        }
        body
    }
    fn document_links(&self, mut body: Div, t: Theme, cx: &Context<Self>) -> Div {
        let text = |value: String| crate::selection::Pane::Reader.plain(cx, value);
        for (index, name) in self.drawer.documents.iter().enumerate() {
            let target = name.clone();
            body = body.child(
                div()
                    .id(("document", index))
                    .map(crate::hit!(name.clone()))
                    .py_1()
                    .cursor_pointer()
                    .text_color(rgb(t.accent))
                    .hover(Styled::underline)
                    .child(text(name.clone()))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.click_document(&target, cx);
                    })),
            );
        }
        body
    }
    fn markdown_body(&self, mut body: Div, t: Theme, ticket: &Ticket, cx: &Context<Self>) -> Div {
        if !self.screen.document() {
            body = body.child(div().my_2().border_t_1().border_color(rgb(t.border)));
        }
        if let Some(blocks) = &self.drawer.blocks {
            if blocks.is_empty() {
                return body.child(if self.screen.document() {
                    "This document has no text."
                } else {
                    "This ticket has no text."
                });
            }
            let source = self.document.as_ref().map_or_else(
                || format!("tickets/{}.md", ticket.id),
                |name| format!("builds/{}/{name}", ticket.id),
            );
            let prose = crate::prose::Prose::new(t, self, cx).document(&source, blocks);
            body = body.children(blocks.iter().enumerate().map(|(i, b)| prose.block(i, b)));
        }
        body
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sections_sort_open_first_and_restrict_document_paths() {
        use std::{fs::File, io::Write};
        let tmp = tempfile::tempdir().expect("repo");
        let tickets = tmp.path().join("tickets");
        let docs = tmp.path().join("builds/test-1");
        std::fs::create_dir_all(&tickets).expect("tickets");
        std::fs::create_dir_all(docs.join("evidence")).expect("docs");
        let template = include_str!("../../docket-core/tests/fixtures/canonical.ticket");
        for (id, blocked) in [
            ("test-1", "[test-2, test-3]"),
            ("test-2", "[]"),
            ("test-3", "[]"),
            ("test-4", "[test-1]"),
        ] {
            let mut text = template
                .replace("test-1", id)
                .replace("blocked_by: []", &format!("blocked_by: {blocked}"));
            if id == "test-2" {
                text = text
                    .replace("status: open", "status: closed")
                    .replace("closed: null", "closed: 2026-12-13")
                    .replace("close_reason: null", "close_reason: done");
            }
            File::create_new(tickets.join(format!("{id}.md")))
                .expect("ticket")
                .write_all(text.as_bytes())
                .expect("write");
        }
        for name in ["brief.md", "report-2.md", "evidence/test.md"] {
            File::create_new(docs.join(name))
                .expect("doc")
                .write_all(b"# Note")
                .expect("write");
        }
        std::os::unix::fs::symlink(tickets.join("test-1.md"), docs.join("link.md")).expect("link");
        let repo = Repository::load(tmp.path()).expect("load");
        let ticket = repo.get("test-1").expect("ticket");
        let sections = Sections::read(&repo, ticket, None, true);
        assert_eq!(sections.waiting, ["test-3", "test-2"]);
        assert_eq!(sections.unblocks, ["test-4"]);
        assert!(sections.question);
        assert_eq!(
            sections.documents,
            ["brief.md", "evidence/test.md", "report-2.md"]
        );
        assert!(sections.links("test-4"));
        assert!(
            Sections::read(&repo, ticket, Some("../../tickets/test-1.md"), false)
                .blocks
                .is_none()
        );
        assert!(
            Sections::read(&repo, ticket, Some("brief.md"), false)
                .blocks
                .is_some()
        );
    }
}
