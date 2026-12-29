use super::super::text_line;
use super::{Project, Selection, View, line, row, stack, status};
use crate::{
    kit::{self, LinkArrow, State},
    selection::Pane::{Reader, Title},
};
use docket_core::remote::TicketRow;
use gpui::{Div, prelude::*, px, rgb};

impl View<'_> {
    pub(super) fn reader(&self, sel: &Selection, projects: &[&Project]) -> Div {
        let t = self.t;
        let mut back = self.s.prefs.page.clone();
        let label = if sel.document.is_some() {
            back.tickets.selection = Some(Selection {
                document: None,
                ..sel.clone()
            });
            "Back to ticket".into()
        } else {
            back.tickets.selection = None;
            format!("Back to {}", format!("{:?}", self.finder).to_lowercase())
        };
        #[cfg(test)]
        let target = label.clone();
        let back_link = kit::navigation_link(t, "return", label, LinkArrow::Back, State::Rest)
            .map(crate::hit!(target))
            .on_click(
                self.cx
                    .listener(move |shell, _, _, cx| shell.machine_page(back.clone(), cx)),
            );
        let mut drawer = stack()
            .p_4()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .bg(rgb(t.surface))
            .rounded_md();
        let Some(ticket) = projects
            .iter()
            .find(|p| p.key == sel.project)
            .and_then(|p| p.sections.tickets.as_ref())
            .and_then(|section| section.rows.as_ref())
            .and_then(|rows| rows.iter().find(|r| r.id == sel.ticket))
        else {
            return drawer.child(back_link).child(self.warning(format!(
                "Unavailable on {}: ticket not found.",
                self.machine
            )));
        };
        let (state, ink) = status(ticket);
        drawer = drawer
            .child(
                row()
                    .child(text_line(Title, self.cx, ticket.id.clone()).text_color(rgb(t.accent)))
                    .child(t.pill(t.color(ink)).child(state))
                    .child(Title.plain(self.cx, format!("P{}", ticket.priority)))
                    .child(gpui::div().flex_1())
                    .child(back_link),
            )
            .child(
                text_line(Title, self.cx, ticket.title.clone())
                    .text_size(px(20.))
                    .font_weight(gpui::FontWeight::SEMIBOLD),
            );
        if let Some((name, version)) = &sel.document {
            drawer =
                drawer.child(text_line(Reader, self.cx, name.clone()).text_color(rgb(t.identity)));
            if !ticket
                .documents
                .iter()
                .flatten()
                .any(|d| d.name == *name && d.version.as_ref() == Some(version))
            {
                return drawer.child(self.warning(format!(
                    "Unavailable on {}: document changed or missing. Reopen it from the ticket.",
                    self.machine
                )));
            }
            let doc = self.s.document.as_ref().filter(|d| d.matches(self.s, sel));
            return match doc.and_then(|d| d.result.as_ref()) {
                Some(Ok(text)) => self.prose(drawer, text),
                Some(Err(reason)) => {
                    drawer.child(self.warning(format!("Unavailable on {}: {reason}", self.machine)))
                }
                None if doc.is_some() => drawer.child(format!("Reading {}…", self.machine)),
                None => drawer.child(format!(
                    "Unavailable on {}: refresh the ticket first.",
                    self.machine
                )),
            };
        }
        if !ticket.blocked_by.is_empty() {
            drawer = drawer.child(Reader.plain(
                self.cx,
                format!("Blocked by {}", ticket.blocked_by.join(", ")),
            ));
        }
        for value in [
            ticket.parent.as_ref(),
            ticket.stage.as_ref(),
            ticket.close_reason.as_ref(),
        ]
        .into_iter()
        .flatten()
        {
            drawer =
                drawer.child(text_line(Reader, self.cx, value.clone()).text_color(rgb(t.muted)));
        }
        self.prose(drawer.child(self.documents(ticket, sel)), &ticket.body)
    }

    fn documents(&self, ticket: &TicketRow, sel: &Selection) -> Div {
        let Some(docs) = &ticket.documents else {
            return self.warning(format!(
                "Unavailable on {}: cannot list documents.",
                self.machine
            ));
        };
        if docs.is_empty() {
            return line("No documents for this ticket.".into());
        }
        let mut links = row().flex_wrap().child("Documents");
        for (i, d) in docs.iter().enumerate() {
            let Some(version) = &d.version else {
                links = links.child(line(format!(
                    "{} · Unavailable on {}: not readable text or over 1 MiB.",
                    d.name, self.machine
                )));
                continue;
            };
            let mut page = self.s.prefs.page.clone();
            page.tickets.selection = Some(Selection {
                document: Some((d.name.clone(), version.clone())),
                ..sel.clone()
            });
            links = links.child(
                kit::navigation_link(
                    self.t,
                    ("far-doc", i),
                    d.name.clone(),
                    LinkArrow::Forward,
                    State::Rest,
                )
                .on_click(
                    self.cx
                        .listener(move |shell, _, _, cx| shell.machine_page(page.clone(), cx)),
                ),
            );
        }
        links
    }

    // Deliberately inert: the local prose component resolves relative paths locally.
    fn prose(&self, mut drawer: Div, text: &str) -> Div {
        for paragraph in text.split("\n\n") {
            drawer = drawer.child(
                text_line(Reader, self.cx, paragraph.to_owned())
                    .text_size(px(16.))
                    .line_height(px(26.))
                    .mt_2()
                    .flex_none(),
            );
        }
        drawer
    }
}
