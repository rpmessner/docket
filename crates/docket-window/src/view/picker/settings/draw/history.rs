use super::{
    RISKS, Screen, State, Step, blurb, card, chosen, muted, options, quiet_pill, step_label,
};
use crate::view::picker::{Shell, Theme, kit, row, stack};
use docket_core::rules::Risk;
use docket_core::settings::{History, HistoryRow};
use gpui::{Div, FontWeight, div, prelude::*, px, rgb};

pub(super) fn title(text: impl Into<gpui::SharedString>) -> Div {
    div()
        .text_size(px(16.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}

pub(super) fn read_warning(t: Theme, s: &Screen, cx: &mut Context<Shell>) -> Div {
    let detail = if let Some(good) = &s.last_good {
        let seconds = good.age_seconds;
        let (n, unit) = match seconds {
            0..=59 => (seconds, "second"),
            60..=3599 => (seconds / 60, "minute"),
            3600..=86399 => (seconds / 3600, "hour"),
            _ => (seconds / 86400, "day"),
        };
        let plural = if n == 1 { "" } else { "s" };
        format!(
            "Using the last good copy: version {}, from {n} {unit}{plural} ago. You can look at it, but you can't save changes.",
            good.version
        )
    } else {
        "There’s no last good copy. Everything needs your Approve until the settings can be read again.".into()
    };
    div().px_4().pt_4().child(
        card(t)
            .max_w(px(1136.))
            .gap_2()
            .border_l_2()
            .border_color(rgb(t.needs_you))
            .child(
                title("These settings can't be read")
                    .map(crate::hit!("These settings can't be read")),
            )
            .child(
                div()
                    .map(crate::hit!(if s.last_good.is_some() {
                        "Using the last good copy"
                    } else {
                        "Everything needs your Approve"
                    }))
                    .child(detail),
            )
            .child(
                row()
                    .gap_2()
                    .child(
                        kit::secondary(t, "settings-retry", "Try again".into(), kit::State::Rest)
                            .px_2()
                            .map(crate::hit!("Try again"))
                            .on_click(cx.listener(|shell, _, _, cx| {
                                shell.with_settings(cx, Screen::retry);
                            })),
                    )
                    .when(s.last_good.is_some() && s.history.is_none(), |d| {
                        d.child(
                            kit::secondary(
                                t,
                                "settings-recover",
                                "Go back to a version".into(),
                                kit::State::Rest,
                            )
                            .px_2()
                            .map(crate::hit!("Go back to a version"))
                            .on_click(cx.listener(
                                |shell, _, _, cx| shell.with_settings(cx, Screen::show_history),
                            )),
                        )
                    }),
            ),
    )
}

pub(super) fn read_only_pane(t: Theme, s: &Screen) -> Div {
    let step = s.step;
    let mut pane = card(t)
        .gap_2()
        .child(
            row()
                .gap_2()
                .child(title(step_label(step)))
                .child(quiet_pill(t, "Read only")),
        )
        .child(muted(t, blurb(step)));
    if let Some((label, _)) = options(step).get(chosen(step, &s.saved)) {
        pane = pane.child(
            div()
                .py_2()
                .px_3()
                .rounded_md()
                .bg(rgb(t.well))
                .child(*label),
        );
    }
    if step == Step::Approve {
        for (risk, label) in RISKS {
            if s.saved.checklist.ticked.contains(&risk) {
                pane = pane.child(muted(t, label));
            }
        }
        if let Some(n) = s
            .saved
            .checklist
            .size_over
            .filter(|_| s.saved.checklist.ticked.contains(&Risk::Size))
        {
            pane = pane.child(muted(t, format!("A pull request over {n} lines")));
        }
    }
    pane
}

pub(super) fn history_pane(t: Theme, s: &Screen, cx: &mut Context<Shell>) -> Div {
    let mut pane = card(t).gap_0().child(
        row()
            .gap_3()
            .pb_2()
            .child(title("Settings history"))
            .child(div().flex_1())
            .child(
                kit::navigation_link(
                    t,
                    "settings-history-back",
                    "Back to settings".into(),
                    kit::LinkArrow::Back,
                    kit::State::Rest,
                )
                .px_2()
                .map(crate::hit!("Back to settings"))
                .on_click(
                    cx.listener(|shell, _, _, cx| shell.with_settings(cx, Screen::show_history)),
                ),
            ),
    );
    let Some(result) = &s.history else {
        return pane;
    };
    let History { rows, unavailable } = match result {
        Ok(history) => history,
        Err(reason) => return pane.child(muted(t, reason.clone())),
    };
    if rows.is_empty() && unavailable.is_empty() {
        return pane
            .child(
                div()
                    .pt_3()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("No saved versions yet")
                    .map(crate::hit!("No saved versions yet.")),
            )
            .child(muted(
                t,
                "The first time you save this project's settings, the version will appear here.",
            ));
    }
    for item in rows.iter().rev() {
        pane = pane.child(history_row(t, s, item, cx));
    }
    if !unavailable.is_empty() {
        pane = pane.child(
            muted(
                t,
                format!("Couldn't read versions: {}.", unavailable.join(", ")),
            )
            .pt_3(),
        );
    }
    pane
}

fn history_row(t: Theme, s: &Screen, item: &HistoryRow, cx: &mut Context<Shell>) -> Div {
    let entry = &item.entry;
    let version = entry.version;
    let current = s.state != State::CantRead && s.versions == version;
    let by = if entry.by == "owner" {
        "You"
    } else {
        &entry.by
    };
    let date = entry.at.parse::<jiff::Timestamp>().map_or_else(
        |_| entry.at.clone(),
        |at| {
            at.to_zoned(jiff::tz::TimeZone::system())
                .strftime("%b %d, %Y at %H:%M")
                .to_string()
        },
    );
    let text = stack()
        .gap_0()
        .min_w_0()
        .flex_1()
        .child(
            row()
                .gap_2()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!("Version {version}")),
                )
                .when(current, |d| d.child(quiet_pill(t, "Current"))),
        )
        .child(muted(t, format!("{date} · {by}")))
        .when_some(entry.restores, |d, from| {
            d.child(
                muted(t, format!("Restored version {from}"))
                    .map(crate::hit!(format!("Restores version {from}"))),
            )
        })
        .when_some(entry.why.clone(), |d, why| d.child(div().mt_1().child(why)));
    row()
        .items_center()
        .gap_2()
        .py_3()
        .border_t_1()
        .border_color(rgb(t.border))
        .child(text)
        .when(item.same_as_current && !current, |d| {
            d.child(muted(t, "Same as current"))
        })
        .when(
            s.state == State::Viewing && !current && !item.same_as_current,
            |d| {
                d.child(
                    kit::secondary(
                        t,
                        ("settings-restore", version),
                        "Preview restore".into(),
                        kit::State::Rest,
                    )
                    .px_2()
                    .map(crate::hit!(format!("Preview restore version {version}")))
                    .on_click(
                        cx.listener(move |shell, _, w, cx| shell.preview_restore(version, w, cx)),
                    ),
                )
            },
        )
}
