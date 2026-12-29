use super::{Shell, View, muted, row, stack};
use crate::kit;
use gpui::{Div, ElementId, FontWeight, ScrollHandle, Stateful, div, prelude::*, px, rgb};

impl View<'_> {
    pub(super) fn read_notices(&self, problems: &[String], cx: &Context<Shell>) -> Vec<Div> {
        if !problems.is_empty() && self.shell.all_projects() {
            return vec![self.outage(problems, cx)];
        }
        problems
            .iter()
            .enumerate()
            .map(|(i, reason)| self.notice(i, reason, cx))
            .collect()
    }

    fn retry(&self, id: impl Into<ElementId>, fill: u32, cx: &Context<Shell>) -> Stateful<Div> {
        let t = self.t;
        kit::flat_button(
            t,
            id,
            "Try again",
            div()
                .text_size(px(12.))
                .text_color(rgb(self.t.accent))
                .child("Try again"),
        )
        .on_click(cx.listener(|shell, _, _, cx| shell.retry_home_reads(cx)))
        .hover(Styled::underline)
        .focus_visible(move |d| kit::ring(d, t).bg(rgb(fill)))
        .flex_none()
        .whitespace_nowrap()
    }

    fn notice(&self, i: usize, reason: &str, cx: &Context<Shell>) -> Div {
        let fill = self.t.wash(self.t.needs_you, 10);
        row()
            .items_center()
            .justify_between()
            .p_3()
            .rounded(px(6.))
            .bg(rgb(fill))
            .child(div().min_w_0().child(reason.to_owned()))
            .child(self.retry(("home-retry", i), fill, cx))
    }

    fn outage(&self, problems: &[String], cx: &Context<Shell>) -> Div {
        let t = self.t;
        let fill = t.wash(t.needs_you, 10);
        let open = self.shell.home.read_details;
        let count = problems.len();
        let unit = if count == 1 { "notice" } else { "notices" };
        let details = kit::flat_button(
            t,
            "home-read-details",
            "Details",
            row()
                .items_center()
                .gap_1()
                .text_size(px(12.))
                .text_color(rgb(t.accent))
                .child("Details")
                .child(if open { "⌃" } else { "⌄" }),
        )
        .on_click(cx.listener(|shell, _, _, cx| {
            shell.home.read_details = !shell.home.read_details;
            if shell.home.read_details {
                shell.home.read_details_scroll = ScrollHandle::new();
            }
            cx.notify();
        }))
        .aria_expanded(open)
        .focus_visible(move |d| kit::ring(d, t).bg(rgb(fill)))
        .whitespace_nowrap()
        .flex_none();
        stack()
            .gap_0()
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(t.border))
            .overflow_hidden()
            .child(
                row()
                    .items_center()
                    .px_3()
                    .py(px(4.))
                    .bg(rgb(fill))
                    .child(
                        div()
                            .size(px(7.))
                            .flex_none()
                            .rounded_full()
                            .bg(rgb(t.needs_you)),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Some reads unavailable"),
                    )
                    .child(muted(t, format!("{count} {unit}")).text_size(px(12.)))
                    .child(div().flex_1())
                    .child(details)
                    .child(self.retry("home-outage-retry", fill, cx)),
            )
            .when(open, |d| d.child(self.outage_reasons(problems, cx)))
    }

    fn outage_reasons(&self, problems: &[String], cx: &Context<Shell>) -> Stateful<Div> {
        let t = self.t;
        kit::scroll_pane(
            t,
            "home-read-reasons",
            "Read reasons",
            self.shell.home.read_details_scroll.clone(),
        )
        .occlude()
        .focus_visible(move |d| kit::ring(d, t).bg(rgb(t.background)))
        .flex_none()
        .max_h(px(355.))
        .child(
            stack()
                .gap_0()
                .children(problems.iter().enumerate().map(|(i, reason)| {
                    row()
                        .items_center()
                        .justify_between()
                        .px_3()
                        .py(px(4.))
                        .border_t_1()
                        .border_color(rgb(t.border))
                        .text_size(px(12.))
                        .line_height(px(17.))
                        .child(
                            div()
                                .min_w_0()
                                .map(crate::hit!(reason.clone()))
                                .child(reason.clone()),
                        )
                        .child(self.retry(("home-reason-retry", i), t.background, cx))
                })),
        )
    }
}
