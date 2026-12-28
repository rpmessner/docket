//! Rendering for the Results tab. Layout and copy follow the approved pictures
//! (docket-u0h design round, Results tab option).
use super::{Shown, State, comments_label, verdict_label};
use crate::{
    Shell,
    kit::{self, State as Rail},
    markdown::{Block, Kind},
    theme::{Icon, Theme},
};
use docket_core::question::review::{self, Comment, Decision, Next};
use gpui::{Div, FontWeight, SharedString, div, prelude::*, px, rgb};

const NEXT_HELP: [(Next, &str); 3] = [
    (
        Next::File,
        "The coordinator proposes tickets, each citing note sections",
    ),
    (
        Next::Discuss,
        "Open a chat about the results before anything is filed",
    ),
    (Next::Park, "Keep the results; nothing is filed now"),
];

fn small(text: impl Into<SharedString>, color: u32) -> Div {
    div()
        .text_size(px(12.))
        .text_color(rgb(color))
        .child(text.into())
}

fn text_of(block: &Block) -> String {
    block.spans.iter().map(|s| s.text.as_str()).collect()
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Where the shown review stands, for its pill and status line.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stand {
    Waiting,
    SentBack,
    Accepted,
}

fn stand(shown: &Shown<'_>) -> Stand {
    match review::verdict(shown.question).map(|v| v.decision) {
        Some(Decision::SendBack) => Stand::SentBack,
        Some(Decision::Accept) => Stand::Accepted,
        None => Stand::Waiting,
    }
}

impl Stand {
    fn pill(self, t: Theme) -> (&'static str, u32) {
        match self {
            Self::Waiting => ("Results to review", t.needs_you),
            Self::SentBack => ("Sent back", t.colors[2]),
            Self::Accepted => ("Accepted", t.colors[1]),
        }
    }
}

impl Shell {
    /// The Decisions pane body while Results is selected.
    pub(crate) fn results_pane(&self, t: Theme, cx: &Context<Self>) -> Div {
        let pane = div().flex().flex_col().flex_1().min_h_0();
        let Some(shown) = self.shown_review() else {
            return pane.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .px_4()
                    .pt_4()
                    .child(div().text_size(px(18.)).child("Results to review \u{b7} 0"))
                    .child(small(
                        "Nothing to review. Results from research builds appear here.",
                        t.muted,
                    )),
            );
        };
        let stand = stand(&shown);
        let scrolled = self.results.scroll.offset().y < px(-24.);
        let count = self.results_count();
        let header = div()
            .flex()
            .flex_col()
            .gap_3()
            .px_4()
            .pt_4()
            .pb_3()
            .border_b_1()
            .border_color(rgb(t.border))
            .map(crate::hit!("Results header"));
        let header = if scrolled {
            header.pt_3().child(self.pinned(&shown, t))
        } else {
            header
                .child(
                    div()
                        .text_size(px(18.))
                        .child(format!("Results to review \u{b7} {count}")),
                )
                .child(self.review_header(&shown, stand, t, cx))
        };
        pane.child(header)
            .child(
                div()
                    .id("results-note")
                    .track_scroll(&self.results.scroll)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .on_scroll(cx.listener(|_, _, _, cx| cx.notify()))
                    .child(
                        div()
                            .px_4()
                            .pt_2()
                            .pb_4()
                            .child(self.review_note(&shown, t, cx)),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .px_4()
                    .py_3()
                    .bg(rgb(t.surface))
                    .border_t_1()
                    .border_color(rgb(t.border))
                    .child(self.review_choices(&shown, stand, t, cx)),
            )
    }

    fn review_header(&self, shown: &Shown<'_>, stand: Stand, t: Theme, cx: &Context<Self>) -> Div {
        let (pill, color) = stand.pill(t);
        let q = shown.question;
        let ticket = q.header.ticket.clone().unwrap_or_default();
        let build = match (q.header.asked_by.as_ref(), super::clock(&q.header.created)) {
            (Some(a), Some(at)) => format!(
                "Build {} \u{b7} finished {at}",
                a.name.as_deref().unwrap_or(&a.address)
            ),
            (Some(a), None) => format!("Build {}", a.name.as_deref().unwrap_or(&a.address)),
            (None, Some(at)) => format!("Finished {at}"),
            (None, None) => String::new(),
        };
        let mut tabs = kit::page_tab_track(t, div().flex().flex_wrap().items_center().gap_1());
        for (i, (path, text)) in self.review_notes().into_iter().enumerate() {
            let on = i == self.results.note;
            let detail = text.map_or_else(
                || "can\u{2019}t read".to_owned(),
                |s| format!("{} lines", s.lines().count()),
            );
            tabs = tabs.child(
                note_tab(
                    t,
                    i,
                    file_name(&path).to_owned(),
                    detail,
                    on,
                    text.is_none(),
                )
                .on_click(cx.listener(move |s, _, _, cx| s.select_note(i, cx))),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_3()
                    .gap_y_1()
                    .text_size(px(12.5))
                    .text_color(rgb(t.muted))
                    .child(t.pill(color).child(pill))
                    .child(
                        div()
                            .font_family(crate::theme::mono_cached())
                            .text_color(rgb(t.accent))
                            .child(ticket),
                    )
                    .child("Research")
                    .when(!build.is_empty(), |d| d.child(build)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(t.foreground))
                    .child(Icon::Document.draw(14., t.muted))
                    .child(q.header.title.clone()),
            )
            .child(
                div()
                    .text_size(px(12.5))
                    .text_color(rgb(t.muted))
                    .child(self.status_line(shown, stand)),
            )
            .child(tabs)
    }

    fn status_line(&self, shown: &Shown<'_>, stand: Stand) -> String {
        match stand {
            Stand::Accepted => {
                "Follow-up work is open. The coordinator proposes tickets that cite note sections."
                    .into()
            }
            Stand::SentBack => {
                "The build is revising the note. It comes back here when the build reports.".into()
            }
            Stand::Waiting => {
                let lead = "Nothing is filed from these results until you finish.";
                let ticket = shown.question.header.ticket.as_deref().unwrap_or_default();
                let children: Vec<_> = self
                    .model
                    .as_ref()
                    .and_then(|m| m.repos.iter().find(|r| r.root == shown.root))
                    .and_then(crate::model::Checkout::readable)
                    .map_or_default(|repo| {
                        repo.list(None, None)
                            .into_iter()
                            .filter(|c| {
                                c.parent.as_deref() == Some(ticket)
                                    && c.status() != docket_core::Status::Closed
                            })
                            .map(|c| c.id.clone())
                            .collect()
                    });
                waiting_line(lead, &children)
            }
        }
    }

    /// The header once the note scrolls: one line, the note still named.
    fn pinned(&self, shown: &Shown<'_>, t: Theme) -> Div {
        let (pill, color) = stand(shown).pill(t);
        let note = self
            .review_notes()
            .get(self.results.note)
            .map_or_default(|(p, _)| file_name(p).to_owned());
        div()
            .flex()
            .items_center()
            .gap_2()
            .min_w_0()
            .text_size(px(13.))
            .child(t.pill(color).child(pill))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(rgb(t.foreground))
                    .child(shown.question.header.title.clone()),
            )
            .child(small(note, t.muted))
    }

    /// The note, drawn with the reader's own prose, with a comment control on each section.
    fn review_note(&self, shown: &Shown<'_>, t: Theme, cx: &Context<Self>) -> Div {
        let mut body = div().flex().flex_col().min_w_0();
        let notes = self.review_notes();
        let Some((path, text)) = notes.get(self.results.note).cloned() else {
            return body;
        };
        let Some(text) = text else {
            return body.child(unreadable(t, &path));
        };
        let comments = self.review_comments();
        let sent = match stand(shown) {
            Stand::SentBack => Some("Sent to the build"),
            Stand::Accepted => Some("Sent with your acceptance"),
            Stand::Waiting => None,
        };
        let blocks = crate::markdown::parse(text);
        let prose = crate::prose::Prose::new(t, self, cx).document(&path, &blocks);
        let composing = self
            .results
            .composer
            .as_ref()
            .filter(|c| self.results.state == State::Composing && c.note == path);
        for (i, block) in blocks.iter().enumerate() {
            if block.kind != Kind::Heading(2) {
                body = body.child(prose.block(i, block));
                continue;
            }
            let heading = text_of(block);
            let here: Vec<_> = comments
                .iter()
                .enumerate()
                .filter(|(_, c)| c.note == path && c.section == heading)
                .collect();
            let (note, section) = (path.clone(), heading.clone());
            body = body.child(
                div()
                    .flex()
                    .items_start()
                    .gap_2()
                    .mt_2()
                    .child(div().flex_1().min_w_0().child(prose.block(i, block)))
                    .when(sent.is_none(), |d| {
                        d.child(comment_button(t, i, here.len()).on_click(cx.listener(
                            move |s, _, w, cx| {
                                s.compose(note.clone(), section.clone(), None, t, w, cx);
                            },
                        )))
                    }),
            );
            for (index, comment) in here {
                let editing = composing.is_some_and(|c| c.replaces == Some(index));
                if !editing {
                    body = body.child(comment_box(t, index, comment, sent, cx));
                }
            }
            if let Some(composer) = composing.filter(|c| c.section == heading) {
                body = body.child(composer_box(t, &heading, composer, cx));
            }
        }
        body
    }
}

fn comment_box(
    t: Theme,
    index: usize,
    comment: &Comment,
    sent: Option<&'static str>,
    cx: &Context<Shell>,
) -> Div {
    let (note, section) = (comment.note.clone(), comment.section.clone());
    div()
        .flex()
        .flex_col()
        .gap_1()
        .my_1()
        .ml(px(2.))
        .px_3()
        .py_2()
        .rounded_r(px(8.))
        .border_l_2()
        .border_color(rgb(t.accent))
        .bg(rgb(t.wash(t.accent, 8)))
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(small("Your comment", t.muted).flex_1())
                .when(sent.is_none(), |d| {
                    d.child(
                        link(t, ("results-edit", index), "Edit").on_click(cx.listener(
                            move |s, _, w, cx| {
                                s.compose(note.clone(), section.clone(), Some(index), t, w, cx);
                            },
                        )),
                    )
                    .child(
                        link(t, ("results-remove", index), "Remove")
                            .on_click(cx.listener(move |s, _, _, cx| s.remove_comment(index, cx))),
                    )
                })
                .when_some(sent, |d, to| d.child(small(to, t.muted))),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(t.foreground))
                .child(comment.text.clone()),
        )
}

fn composer_box(t: Theme, heading: &str, composer: &super::Composer, cx: &Context<Shell>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .my_1()
        .p_3()
        .rounded(px(8.))
        .bg(rgb(t.surface))
        .border_1()
        .border_color(rgb(t.accent))
        .map(crate::hit!("Comment composer"))
        .capture_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, w, cx| s.composer_key(e, w, cx)))
        .child(small(
            format!("Comment on \u{201c}{heading}\u{201d}"),
            t.muted,
        ))
        .children(composer.editor.clone())
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    kit::primary(t, "results-save", "Save comment".into(), Rail::Rest)
                        .map(crate::hit!("Save comment"))
                        .on_click(cx.listener(|s, _, _, cx| s.save_comment(cx))),
                )
                .child(
                    kit::secondary(t, "results-cancel", "Cancel".into(), Rail::Rest)
                        .on_click(cx.listener(|s, _, _, cx| s.cancel_comment(cx))),
                ),
        )
        .child(small(
            "Saved with your review. Nothing is sent until you finish.",
            t.muted,
        ))
}

impl Shell {
    fn review_choices(&self, shown: &Shown<'_>, stand: Stand, t: Theme, cx: &Context<Self>) -> Div {
        if let Some(done) = self.review_receipt(shown, stand, t) {
            return done;
        }
        let readable = self.unreadable_notes().is_empty();
        let count = self.review_comments().len();
        let send = if readable {
            comments_label("Send back with", count)
        } else {
            "Send back".into()
        };
        let can_send = count > 0 || !readable;
        let open = self.results.state == State::Choosing;
        let row = div()
            .flex()
            .flex_wrap()
            .justify_end()
            .items_center()
            .gap_2()
            .child(
                kit::secondary_with_icon(
                    t,
                    "results-send",
                    Icon::Left,
                    send,
                    if can_send { Rail::Rest } else { Rail::Disabled },
                )
                .map(crate::hit!("Send back"))
                .when(can_send, |b| {
                    b.on_click(cx.listener(|s, _, _, cx| {
                        s.finish_review(Decision::SendBack, None, cx);
                    }))
                }),
            )
            .child(split_accept(t, readable, open, cx));
        let hint = if readable {
            "Accept opens follow-up work from this note."
        } else {
            "Accept needs a readable note."
        };
        div()
            .flex()
            .flex_col()
            .gap_1()
            .relative()
            .child(row)
            .child(
                div()
                    .flex()
                    .justify_end()
                    .child(small(hint, if readable { t.muted } else { t.needs_you })),
            )
            .when_some(self.results.error.clone(), |d, e| {
                d.child(div().flex().justify_end().child(small(e, t.colors[2])))
            })
            .when(open, |d| d.child(next_menu(t, cx)))
    }

    fn review_receipt(&self, shown: &Shown<'_>, stand: Stand, t: Theme) -> Option<Div> {
        let verdict = review::verdict(shown.question)?;
        let at = self
            .results
            .finished
            .as_ref()
            .map_or_default(|f| f.at.clone());
        let (color, icon, detail) = match stand {
            Stand::SentBack => {
                let build = shown
                    .question
                    .header
                    .asked_by
                    .as_ref()
                    .map_or_else(String::new, |a| {
                        a.name.clone().unwrap_or_else(|| a.address.clone())
                    });
                let detail = match self.notice_result(&shown.question.header.id) {
                    Some(Ok(())) => format!("Build {build} notified \u{b7} {at}"),
                    Some(Err(_)) => format!(
                        "Sent back \u{b7} not delivered: build {build} is gone. The comments are saved."
                    ),
                    None => String::new(),
                };
                (t.colors[2], Icon::Left, detail)
            }
            Stand::Accepted => {
                let detail = self
                    .results
                    .finished
                    .as_ref()
                    .and_then(|f| f.coordinator.clone())
                    .map_or_else(String::new, |c| {
                        format!("Coordinator {c} notified \u{b7} {at}")
                    });
                (t.colors[1], Icon::Approved, detail)
            }
            Stand::Waiting => return None,
        };
        Some(
            div()
                .flex()
                .flex_wrap()
                .justify_end()
                .items_center()
                .gap_3()
                .map(crate::hit!("Review receipt"))
                .when(!detail.is_empty(), |d| d.child(small(detail, color)))
                .child(kit::status_receipt(
                    verdict_label(verdict),
                    color,
                    Some(icon),
                )),
        )
    }
}

fn waiting_line(lead: &str, children: &[String]) -> String {
    let Some((first, rest)) = children.split_first() else {
        return lead.into();
    };
    let prefix = first.split_once('-').map_or("", |(p, _)| p);
    let short = rest
        .iter()
        .map(|id| {
            id.strip_prefix(prefix)
                .and_then(|s| s.strip_prefix('-'))
                .unwrap_or(id)
        })
        .fold(first.clone(), |all, id| format!("{all}, {id}"));
    let waits = if rest.is_empty() {
        "1 ticket waits"
    } else {
        "tickets wait"
    };
    if rest.is_empty() {
        format!("{lead} {waits}: {short}.")
    } else {
        format!("{lead} {} {waits}: {short}.", children.len())
    }
}

fn link(t: Theme, id: (&'static str, usize), text: &'static str) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .text_size(px(12.))
        .text_color(rgb(t.accent))
        .cursor_pointer()
        .hover(Styled::underline)
        .child(text)
}

fn comment_button(t: Theme, index: usize, count: usize) -> gpui::Stateful<Div> {
    let has = count > 0;
    let color = if has { t.accent } else { t.muted };
    div()
        .id(("results-comment", index))
        .flex()
        .flex_none()
        .items_center()
        .gap_1()
        .h(px(26.))
        .px_2()
        .mt(px(6.))
        .rounded(px(6.))
        .text_size(px(12.))
        .text_color(rgb(color))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(t.surface)))
        .map(crate::hit!(format!("Comment {index}")))
        .child(Icon::Question.draw(13., color))
        .child(match count {
            0 => "Comment".to_owned(),
            1 => "1 comment".to_owned(),
            n => format!("{n} comments"),
        })
}

fn note_tab(
    t: Theme,
    index: usize,
    name: String,
    detail: String,
    on: bool,
    broken: bool,
) -> gpui::Stateful<Div> {
    let ink = if broken {
        t.colors[2]
    } else if on {
        t.foreground
    } else {
        t.muted
    };
    let slot = div()
        .flex()
        .items_center()
        .gap_2()
        .h(px(28.))
        .px_2()
        .rounded_t(px(6.))
        .text_size(px(12.5))
        .text_color(rgb(ink))
        .border_1()
        .border_color(gpui::transparent_black());
    kit::page_tab(t, slot, ("results-note-tab", index), on)
        .aria_label(name.clone())
        .child(Icon::Document.draw(13., if on { t.accent } else { t.muted }))
        .child(name)
        .child(small(detail, t.muted))
}

fn unreadable(t: Theme, path: &str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_4()
        .rounded(px(8.))
        .bg(rgb(t.wash(t.colors[2], 10)))
        .map(crate::hit!("Unreadable note"))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .text_color(rgb(t.colors[2]))
                .font_weight(FontWeight::SEMIBOLD)
                .child(Icon::Error.draw(14., t.colors[2]))
                .child(format!("Can\u{2019}t read {path}")),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(t.foreground))
                .child("The build reported this note, but it is not on main. Send it back so the build lands the note, then review it here."),
        )
}

/// Accept, split: its chevron opens "Accept and next".
fn split_accept(t: Theme, readable: bool, open: bool, cx: &Context<Shell>) -> Div {
    let state = if readable { Rail::Rest } else { Rail::Disabled };
    let caret_ink = if readable {
        t.on(if open { t.foreground } else { t.accent })
    } else {
        t.muted
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .child(
            kit::primary(t, "results-accept", "Accept".into(), state)
                .rounded_r(px(0.))
                .pr_3()
                .map(crate::hit!("Accept"))
                .when(readable, |b| {
                    b.on_click(cx.listener(|s, _, _, cx| {
                        s.finish_review(Decision::Accept, None, cx);
                    }))
                }),
        )
        .child(
            kit::primary(t, "results-next", String::new(), state)
                .rounded_l(px(0.))
                .relative()
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .top_1()
                        .bottom_1()
                        .w(px(1.))
                        .bg(rgb(t.on(t.accent))),
                )
                .px_2()
                .when(open, |d| d.bg(rgb(t.foreground)))
                .map(crate::hit!("Accept and next"))
                .aria_label("Accept and next")
                .aria_expanded(open)
                .child(Icon::Down.draw(14., caret_ink))
                .when(readable, |b| {
                    b.on_click(cx.listener(|s, _, _, cx| s.toggle_next(cx)))
                }),
        )
}

fn next_menu(t: Theme, cx: &Context<Shell>) -> Div {
    let mut menu = kit::menu_panel(t)
        .absolute()
        .bottom(px(58.))
        .right(px(0.))
        .w(px(300.))
        .p_1();
    for (n, (next, help)) in NEXT_HELP.into_iter().enumerate() {
        let title = format!("Accept and {}", next.name());
        menu = menu.child(
            div()
                .id(("results-next-item", n))
                .flex()
                .flex_col()
                .gap(px(2.))
                .px_3()
                .py_2()
                .rounded(px(6.))
                .cursor_pointer()
                .when(n == 0, |d| d.bg(rgb(t.wash(t.accent, 15))))
                .hover(|s| s.bg(rgb(t.wash(t.accent, 15))))
                .map(crate::hit!(title.clone()))
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(rgb(t.foreground))
                        .child(title),
                )
                .child(small(help, t.muted))
                .on_click(cx.listener(move |s, _, _, cx| {
                    s.finish_review(Decision::Accept, Some(next), cx);
                })),
        );
    }
    menu
}

#[cfg(test)]
pub(super) fn waiting_text(lead: &str, children: &[String]) -> String {
    waiting_line(lead, children)
}
