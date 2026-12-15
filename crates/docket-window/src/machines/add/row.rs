use super::{Controls, Editor, Event, Shell, State, Theme};
use gpui::{Div, Entity, Window, div, prelude::*, px, rgb};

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
            t.button_frame("machine-plus", false)
                .flex_none()
                .w(px(30.))
                .h(px(28.))
                .px_0()
                .text_size(px(20.))
                .text_color(rgb(t.accent))
                .border_color(rgb(if open { t.accent } else { t.muted }))
                .child("+")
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
                    div()
                        .rounded_md()
                        .px_3()
                        .py_2()
                        .bg(rgb(t.wash(t.colors[1], 12)))
                        .text_color(rgb(t.colors[1]))
                        .map(crate::hit!(message.clone()))
                        .child(format!("✓  {message}")),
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
        let (color, message) = match form.state {
            State::Checking => (t.colors[0], "◌  Checking connection…".to_owned()),
            State::Failed => (t.colors[2], format!("×  {}", form.reason)),
            State::Editing if !self.machines.available => {
                (t.colors[2], "Herdr is unavailable.".into())
            }
            State::Editing if form.pending => (t.colors[0], "◌  Checking connection…".into()),
            State::Editing => (t.muted, "Uses your existing SSH access.".into()),
            State::Closed | State::Added => return None,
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
                .child(
                    div()
                        .text_color(rgb(color))
                        .map(crate::hit!(message.clone()))
                        .child(message),
                ),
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
        let cancel = t
            .button("machine-cancel", "Cancel".into(), false)
            .track_focus(&c.cancel)
            .border_color(rgb(if c.cancel.is_focused(w) {
                t.accent
            } else {
                t.muted
            }))
            .on_click(cx.listener(|s, _, _, cx| s.add_event(Event::Close, cx)));
        let submit = t
            .button_frame("machine-submit", enabled)
            .track_focus(&c.submit)
            .child("Add")
            .when(!enabled, |b| {
                b.cursor_default()
                    .bg(rgb(t.border))
                    .text_color(rgb(t.muted))
            })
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
