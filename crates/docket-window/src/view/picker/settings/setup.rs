use super::Shell;
use crate::view::picker::{Theme, kit, row, stack};
use gpui::{Div, FontWeight, div, prelude::*, px, rgb};

const CONNECT: &str = "docket settings connect '<ssh url>' '<label>' --owner";
const SYNC: &str = "docket settings sync --owner";

docket_fsm::machine! {
    states { Closed, Open }
    events { Open, Close, CopyConnect, CopySync }
    effects { CopyConnect, CopySync }
    refusals { PanelClosed }
    transitions {
        Closed | Open + Open => Open;
        Closed | Open + Close => Closed;
        Open + CopyConnect => Open / [CopyConnect];
        Open + CopySync => Open / [CopySync];
    }
    refuse {
        Closed + CopyConnect => PanelClosed;
        Closed + CopySync => PanelClosed;
    }
}

impl Shell {
    pub(super) fn settings_setup(&mut self, event: Event, cx: &mut Context<Self>) {
        let Some(screen) = &mut self.settings else {
            return;
        };
        if event == Event::Open
            && !matches!(screen.sync, docket_core::settings::SyncStatus::NoRepository)
        {
            return;
        }
        let Ok(next) = step(screen.setup, event) else {
            return;
        };
        screen.setup = next.to;
        for effect in next.effects {
            let command = match effect {
                Effect::CopyConnect => CONNECT,
                Effect::CopySync => SYNC,
            };
            docket_platform::copy_text(cx, command);
        }
        cx.notify();
    }
}

pub(super) fn panel(t: Theme, cx: &mut Context<Shell>) -> impl IntoElement {
    let panel = stack().max_w(px(640.)).gap_3().p_4().rounded_md().border_1()
        .border_color(rgb(t.border)).bg(rgb(t.surface))
        .child(row().gap_3()
            .child(div().flex_1().text_size(px(16.)).font_weight(FontWeight::BOLD).child("Private settings repository"))
            .child(kit::secondary(t, "close-settings-setup", "Close".into(), kit::State::Rest)
                .map(crate::hit!("Close repository setup"))
                .on_click(cx.listener(|shell, _, _, cx| shell.settings_setup(Event::Close, cx)))))
        .child(div().child("Create an empty private Git repository. On each machine, run these commands from a shared project checkout."))
        .child(command_row(t, "Connect", "Copy the connect command", CONNECT, Event::CopyConnect, cx))
        .child(div().text_size(px(12.)).text_color(rgb(t.muted)).child("Use the same SSH URL on each machine and a different label for each."))
        .child(command_row(t, "Sync", "Copy the sync command", SYNC, Event::CopySync, cx));
    div()
        .id("settings-setup-panel")
        .map(crate::hit!("Private settings repository"))
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .p_4()
        .child(panel)
}

fn command_row(
    t: Theme,
    label: &'static str,
    id: &'static str,
    command: &'static str,
    event: Event,
    cx: &mut Context<Shell>,
) -> Div {
    stack()
        .gap_1()
        .child(
            div()
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(label),
        )
        .child(
            row()
                .gap_2()
                .rounded_md()
                .px_2()
                .py_1()
                .bg(rgb(t.well))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .font_family(crate::theme::mono(cx))
                        .text_size(px(12.))
                        .child(command),
                )
                .child(
                    kit::secondary(t, id, "Copy".into(), kit::State::Rest)
                        .map(crate::hit!(id))
                        .on_click(
                            cx.listener(move |shell, _, _, cx| shell.settings_setup(event, cx)),
                        ),
                ),
        )
}
