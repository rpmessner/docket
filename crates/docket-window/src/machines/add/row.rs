use super::{Controls, Editor, Event, Shell, State, Theme};
use crate::theme::Icon;
use gpui::{Div, Entity, Window, div, prelude::*, px, rgb};

fn status(icon: Option<Icon>, color: u32, message: String) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(7.))
        .text_color(rgb(color))
        .map(crate::hit!(message.clone()))
        .children(icon.map(|i| i.draw(15., color)))
        .child(message)
}

fn field(
    label: &'static str,
    hint: &'static str,
    editor: &Entity<Editor>,
    checking: bool,
    t: Theme,
    cx: &Context<Shell>,
) -> Div {
    let text = editor.read(cx).text.clone();
    let control = div()
        .relative()
        .w_full()
        .line_height(px(14.))
        .whitespace_nowrap();
    let control = if checking {
        control
            .track_focus(&editor.read(cx).focus)
            .bg(rgb(t.well))
            .rounded_md()
            .border_1()
            .border_color(rgb(t.border))
            .p_2()
            .overflow_hidden()
            .child(text)
    } else {
        control.child(editor.clone()).when(text.is_empty(), |d| {
            d.child(
                div()
                    .absolute()
                    .left(px(11.))
                    .top(px(9.))
                    .text_color(rgb(t.muted))
                    .child(hint),
            )
        })
    };
    div()
        .flex()
        .flex_col()
        .min_w_0()
        .gap_1()
        .child(label)
        .child(control.map(crate::hit!(label)))
}

impl Shell {
    pub(in crate::machines) fn add_button(&self, bar: Div, t: Theme, cx: &Context<Self>) -> Div {
        let open = self.machines.add.open();
        if !self.machines.available && !open {
            return bar;
        }
        bar.child(
            crate::kit::secondary(t, "machine-plus", "+".into(), open.into())
                .w(px(32.))
                .px_0()
                .text_size(px(20.))
                .aria_label("Add machine")
                .aria_expanded(open)
                .tooltip(move |_, cx| {
                    cx.new(|_| crate::connection::Tip("Add machine".into(), t))
                        .into()
                })
                .map(crate::hit!("Add machine"))
                .on_click(cx.listener(move |s, _, _, cx| {
                    s.add_event(if open { Event::Close } else { Event::Open }, cx);
                })),
        )
    }

    pub(crate) fn machine_form(
        &mut self,
        t: Theme,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let form = &self.machines.add;
        if form.state == State::Added {
            let message = format!("{} connected and added", form.name.trim());
            return Some(
                div().flex().pl(px(150.)).py_2().child(
                    status(Some(Icon::Approved), t.colors[1], message)
                        .rounded_md()
                        .px_3()
                        .py_2()
                        .bg(rgb(t.wash(t.colors[1], 12))),
                ),
            );
        }
        if !form.open() {
            return None;
        }
        if form.controls.is_none() {
            let controls = Controls {
                name: Self::machine_input(form.name.clone(), t, cx),
                address: Self::machine_input(form.address.clone(), t, cx),
                cancel: cx.focus_handle(),
                submit: cx.focus_handle(),
            };
            controls.name.read(cx).focus.clone().focus(w, cx);
            self.machines.add.controls = Some(controls);
        }
        let form = &self.machines.add;
        let c = form.controls.as_ref()?;
        let checking = form.state == State::Checking;
        let enabled = form.ready() && self.machines.available;
        let line = if form.pending {
            status(
                Some(Icon::Working),
                t.colors[0],
                "Checking connection…".into(),
            )
        } else if form.state == State::Failed {
            status(Some(Icon::Error), t.colors[2], form.reason.clone())
        } else if !self.machines.available {
            status(
                Some(Icon::Error),
                t.colors[2],
                "Herdr is unavailable.".into(),
            )
        } else {
            status(None, t.muted, "Uses your existing SSH access.".into())
        };
        let fields = Self::add_fields(c, checking, enabled, t, w, cx);
        Some(
            div()
                .flex()
                .flex_col()
                .flex_none()
                .gap_2()
                .px_4()
                .py_2()
                .bg(rgb(t.surface))
                .border_b_1()
                .border_color(rgb(t.border))
                .capture_key_down(cx.listener(Self::add_key))
                .child(fields)
                .child(self.pairing_menu_entry(t, cx))
                .child(line),
        )
    }

    fn add_fields(
        c: &Controls,
        checking: bool,
        enabled: bool,
        t: Theme,
        w: &Window,
        cx: &Context<Self>,
    ) -> Div {
        let cancel = crate::kit::secondary(
            t,
            "machine-cancel",
            "Cancel".into(),
            crate::kit::State::Rest,
        )
        .track_focus(&c.cancel)
        .border_color(rgb(if c.cancel.is_focused(w) {
            t.accent
        } else {
            t.muted
        }))
        .on_click(cx.listener(|s, _, _, cx| s.add_event(Event::Close, cx)));
        let submit = crate::kit::primary(
            t,
            "machine-submit",
            "Add".into(),
            if enabled {
                crate::kit::State::Rest
            } else {
                crate::kit::State::Disabled
            },
        )
        .track_focus(&c.submit)
        .when(c.submit.is_focused(w), |b| {
            b.border_color(rgb(t.foreground))
        })
        .when(enabled, |b| {
            b.map(crate::hit!("Add"))
                .on_click(cx.listener(|s, _, _, cx| s.add_event(Event::Submit, cx)))
        });
        div()
            .flex()
            .items_end()
            .gap_3()
            .child(
                field("Name", "e.g. studio", &c.name, checking, t, cx)
                    .w(px(158.))
                    .flex_none(),
            )
            .child(
                field(
                    "SSH address",
                    "e.g. studio.example",
                    &c.address,
                    checking,
                    t,
                    cx,
                )
                .flex_1()
                .max_w(px(380.)),
            )
            .child(div().flex().gap_2().flex_none().child(cancel).child(submit))
    }
}
