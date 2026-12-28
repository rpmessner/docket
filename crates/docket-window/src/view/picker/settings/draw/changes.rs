use super::{card, muted, radio, template_name, title};
use crate::view::picker::{
    Shell, Theme, row,
    settings::say::{setting_label, value_label},
};
use docket_core::settings::{Keep, Shown};
use gpui::{Div, div, prelude::*, rgb};

pub(super) fn stale_notice(t: Theme, shown: &Shown) -> Div {
    card(t)
        .gap_1()
        .border_l_2()
        .border_color(rgb(t.needs_you))
        .child(
            title("These settings changed on another machine. Here is the new preview.")
                .map(crate::hit!("Settings changed elsewhere")),
        )
        .child(muted(
            t,
            if shown.conflicts.is_empty() {
                "Nothing was saved. Check the new preview before saving."
            } else {
                "Nothing was saved. Choose which settings to keep before saving."
            },
        ))
}

pub(super) fn template_impact(
    t: Theme,
    shown: &Shown,
    update: &docket_core::settings::TemplateUpdate,
) -> Div {
    let mut pane = card(t)
        .gap_2()
        .child(title(format!(
            "Preview {} update · version {} → {}",
            template_name(update.template),
            update.from,
            update.to
        )))
        .child(div().child(format!("1 project affected: {}", shown.project)))
        .child(muted(
            t,
            "Only settings you haven’t changed follow the updated template.",
        ));
    for (setting, value) in &update.kept {
        pane = pane.child(div().child(format!(
            "Stays as you set it: {} · {}",
            setting_label(setting),
            value_label(setting, value)
        )));
    }
    pane
}

pub(super) fn conflicts(t: Theme, shown: &Shown, cx: &mut Context<Shell>) -> Vec<Div> {
    shown
        .conflicts
        .iter()
        .enumerate()
        .map(|(i, conflict)| {
            let setting = setting_label(&conflict.setting);
            let meanwhile = value_label(&conflict.setting, &conflict.meanwhile);
            let mut card = card(t)
                .gap_2()
                .child(title(format!("Which {setting} setting should stay?")))
                .child(muted(
                    t,
                    format!("Until you save a choice, {setting} uses {meanwhile}."),
                ));
            for (source, value, keep) in [
                ("Changed elsewhere", &conflict.elsewhere, Keep::Elsewhere),
                ("Your edit", &conflict.mine, Keep::Mine),
            ] {
                let key = conflict.setting.clone();
                let label = value_label(&key, value);
                let source_text = if value == &conflict.meanwhile {
                    format!("{source} · stricter")
                } else {
                    source.into()
                };
                card = card.child(
                    row()
                        .id((source, i))
                        .gap_2()
                        .px_3()
                        .py_2()
                        .rounded_md()
                        .border_1()
                        .border_color(rgb(t.border))
                        .cursor_pointer()
                        .hover(|d| d.bg(rgb(t.wash(t.accent, 10))))
                        .map(crate::hit!(format!("{setting}: {source}")))
                        .child(radio(t, false))
                        .child(div().child(label))
                        .child(muted(t, source_text))
                        .on_click(cx.listener(move |shell, _, _, cx| {
                            shell.with_settings(cx, |s| s.resolve(&key, keep));
                        })),
                );
            }
            card
        })
        .collect()
}
