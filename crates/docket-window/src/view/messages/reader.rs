use super::*;
impl Shell {
    fn mail_link(root: &Path, name: &str, t: Theme, cx: &Context<Self>) -> gpui::Stateful<Div> {
        let target = name.to_owned();
        let project = root.to_owned();
        kit::control(
            t,
            SharedString::from(format!("mail-link-{name}")),
            target.clone(),
            kit::Kind::Link,
            t.accent,
            false.into(),
        )
        .min_w_0()
        .h(px(20.))
        .px_0()
        .bg(gpui::transparent_black())
        .text_size(px(14.))
        .truncate()
        .on_click(cx.listener(move |s, _, _, cx| {
            if s.all_projects() && !s.target_project(&project) {
                return;
            }
            if let Err(e) = s.open_target(&target, None, &[]) {
                s.desk.mail.error = Some(e);
            }
            cx.notify();
        }))
    }
    fn mail_actions(root: &Path, m: &Message, t: Theme, cx: &Context<Self>) -> Div {
        let mut bar = row()
            .flex_none()
            .flex_wrap()
            .justify_end()
            .map(crate::hit!("message actions"));
        let actions: &[_] = match m.state {
            State::Read => &[
                (Action::MarkUnread, "Mark unread", kit::Kind::Link),
                (Action::Dismiss, "Dismiss", kit::Kind::Secondary),
                (Action::Save, "Save", kit::Kind::Primary),
            ],
            State::Saved => &[
                (Action::Dismiss, "Dismiss", kit::Kind::Secondary),
                (Action::Move, "Move to inbox", kit::Kind::Primary),
            ],
            State::Dismissed => &[(Action::Restore, "Restore", kit::Kind::Primary)],
            State::Unread | State::Absent => &[],
        };
        for &(action, name, kind) in actions {
            let path = root.to_owned();
            let expected = m.clone();
            bar = bar.child(
                kit::control(t, name, name.into(), kind, t.accent, false.into()).on_click(
                    cx.listener(move |s, _, _, cx| {
                        s.change_message(&path, &expected, action, false, cx);
                    }),
                ),
            );
            if action == Action::MarkUnread {
                bar = bar.child(div().flex_1());
            }
        }
        bar
    }
    fn mail_header(root: &Path, m: &Message, t: Theme, cx: &Context<Self>) -> Div {
        let text = &m.content;
        let saved = m.state == State::Saved;
        row()
            .flex_wrap()
            .child(if saved {
                Icon::Pin.draw(16., t.colors[0])
            } else {
                Icon::Question.draw(16., t.identity)
            })
            .child(label(text.author.clone(), t.identity).min_w_0().truncate())
            .child(label(
                if text.asked.is_some() {
                    "answered"
                } else {
                    "sent"
                },
                t.muted,
            ))
            .child(label(time(m), t.muted))
            .child(div().flex_1())
            .when_some(text.ticket.as_deref(), |d, id| {
                d.child(Self::mail_link(root, id, t, cx))
            })
    }
    fn message_body(&self, blocks: &[crate::markdown::Block], t: Theme, cx: &Context<Self>) -> Div {
        let prose = crate::prose::Prose::new(t, self, cx).document("message.md", blocks);
        let shown = if self.desk.mail.expanded {
            blocks.len()
        } else {
            3
        };
        stack()
            .gap_0()
            .text_size(px(16.))
            .line_height(px(24.))
            .children(blocks.iter().take(shown).enumerate().map(|(i, b)| {
                prose.block(i, b).when(
                    matches!(
                        b.kind,
                        crate::markdown::Kind::Table(_) | crate::markdown::Kind::Code
                    ),
                    |d| d.text_size(px(14.)).line_height(px(20.)),
                )
            }))
    }
    pub(super) fn message_reader(
        &self,
        root: &Path,
        m: &Message,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let text = &m.content;
        let panel = &self.desk.mail;
        let blocks = crate::markdown::parse(&text.body);
        let content = stack()
            .gap(px(10.))
            .pb_4()
            .flex_none()
            .child(Self::mail_header(root, m, t, cx))
            .child(
                label(text.title.clone(), t.foreground)
                    .line_clamp(3)
                    .text_ellipsis()
                    .map(crate::hit!("message heading"))
                    .text_size(px(20.))
                    .line_height(px(26.))
                    .font_weight(gpui::FontWeight::SEMIBOLD),
            )
            .when_some(text.asked.as_ref(), |d, q| {
                d.child(
                    stack()
                        .gap_1()
                        .px_3()
                        .py_2()
                        .bg(rgb(t.wash(t.accent, 8)))
                        .border_l_2()
                        .border_color(rgb(t.accent))
                        .child(label("You asked", t.identity).text_size(px(13.)))
                        .child(label(q.clone(), t.foreground)),
                )
            })
            .child(self.message_body(&blocks, t, cx))
            .child(
                row()
                    .flex_wrap()
                    .children(
                        text.evidence
                            .iter()
                            .map(|name| Self::mail_link(root, name, t, cx)),
                    )
                    .child(div().flex_1())
                    .when(blocks.len() > 3, |d| {
                        d.child(
                            kit::control(
                                t,
                                "mail-more",
                                if panel.expanded {
                                    "Show less"
                                } else {
                                    "Read full message"
                                }
                                .into(),
                                kit::Kind::Link,
                                t.accent,
                                false.into(),
                            )
                            .h(px(20.))
                            .px_0()
                            .bg(gpui::transparent_black())
                            .text_size(px(14.))
                            .child(
                                if panel.expanded {
                                    Icon::Right
                                } else {
                                    Icon::Down
                                }
                                .draw(15., t.accent),
                            )
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.desk.mail.expanded = !s.desk.mail.expanded;
                                cx.notify();
                            })),
                        )
                    }),
            );
        self.mail_reader_frame(content, Self::mail_actions(root, m, t, cx), t)
    }

    fn mail_reader_frame(&self, content: Div, actions: Div, t: Theme) -> Div {
        let panel = &self.desk.mail;
        let desk = self.local_ledger() && self.desk.needs_you.mail_reader();
        stack()
            .when(!desk, Styled::p_4)
            .when(desk, Styled::flex_1)
            .min_h_0()
            .flex_shrink(1.)
            .child(
                crate::scroll_cue::wrap_fitted(
                    div()
                        .id("message-reader")
                        .min_h_0()
                        .overflow_y_scroll()
                        .track_scroll(&panel.reader)
                        .map(crate::hit!("message reader"))
                        .when(desk, |area| area.p_4().flex_1())
                        .child(content),
                    &panel.reader,
                    t.background,
                    t,
                )
                .flex_shrink(1.)
                .when(desk, Styled::flex_1),
            )
            .child(if desk {
                Self::review_action_rail(actions.justify_end(), t)
            } else {
                actions
            })
    }
}
