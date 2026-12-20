use super::{Evidence, Icon, Pull, Shell, State, Theme, checks, disclosure};
use docket_core::design_review::Change;
use gpui::{Div, FontWeight, SharedString, div, prelude::*, px, rgb};

fn failed(p: &Pull, c: &Change) -> bool {
    p.review.gaps.iter().any(|g| g.subject == c.key)
        || p.evidence
            .pictures()
            .iter()
            .any(|pic| pic.capture.key == c.key)
}

fn cell() -> Div {
    div()
        .flex()
        .flex_none()
        .w(px(48.))
        .items_center()
        .justify_center()
}

fn header(t: Theme) -> Div {
    div()
        .flex()
        .items_center()
        .text_color(rgb(t.muted))
        .text_size(px(12.))
        .child(div().flex_1().child("Change"))
        .children(
            ["Visual", "Before", "After"].map(|title| cell().map(crate::hit!(title)).child(title)),
        )
}

fn entry(t: Theme, p: &Pull, c: &Change, problem: bool) -> Div {
    let name = if p.review.tickets.len() == 1 {
        c.key.split_once('/').map_or(&*c.key, |(_, key)| key)
    } else {
        &c.key
    };
    let mut marks = div().flex().flex_none().items_center().h(px(18.));
    for item in ["Visual change", "Before", "After"] {
        let (icon, color, status) = if p
            .review
            .gaps
            .iter()
            .any(|g| g.subject == c.key && g.item == item)
        {
            (Icon::Square, t.colors[0], "Missing")
        } else if let Some(pic) = p
            .evidence
            .pictures()
            .iter()
            .find(|pic| pic.capture.key == c.key && pic.capture.side == item)
        {
            super::picture_sign(pic.state, t)
        } else if item != "Visual change"
            && matches!(p.evidence, Evidence::Checking | Evidence::Failed(_))
        {
            let state = if p.evidence == Evidence::Checking {
                super::PictureState::Checking
            } else {
                super::PictureState::Setup
            };
            super::picture_sign(state, t)
        } else {
            super::picture_sign(super::PictureState::Passed, t)
        };
        let label = format!("{name} {item}: {status}");
        marks = marks.child(
            cell()
                .id(SharedString::from(format!("{}-{}-{item}", p.url, c.key)))
                .role(gpui::Role::Image)
                .map(crate::hit!(label.clone()))
                .aria_label(label)
                .map(crate::hit!(format!("{name} {item} cell")))
                .child(icon.draw(15., color)),
        );
    }
    let desc = c.description.clone().map(|text| {
        div()
            .text_color(rgb(t.muted))
            .text_size(px(12.5))
            .map(crate::hit!(format!("{name} description")))
            .child(text.clone())
            .when(!problem, Styled::truncate)
            .id(SharedString::from(format!("{}-{}", p.url, c.key)))
            .tooltip(move |_, cx| cx.new(|_| crate::connection::Tip(text.clone(), t)).into())
    });
    let left = div().flex().flex_col().flex_1().min_w_0().child(
        div()
            .font_weight(FontWeight::SEMIBOLD)
            .map(crate::hit!(format!("{name} name")))
            .child(name.to_owned()),
    );
    let line = div().flex().gap_2().items_start();
    let row = div()
        .border_t_1()
        .border_color(rgb(t.border))
        .pt_1()
        .map(crate::hit!(format!("{name} row")));
    if problem {
        row.child(line.child(left).child(marks)).children(desc)
    } else {
        row.child(line.child(left.children(desc)).child(marks))
    }
}

fn title(p: &Pull, problems: usize) -> String {
    let r = &p.review;
    let count = r.changes.len();
    let changes = if count == 1 {
        "1 change".to_owned()
    } else {
        format!("{count} changes")
    };
    if problems > 0 {
        let need = if problems == 1 { "needs" } else { "need" };
        format!("Not ready · {problems} of {changes} {need} fixes")
    } else if !r.gaps.is_empty() {
        match r.gaps.len() {
            1 => "Not ready: 1 item missing".into(),
            n => format!("Not ready: {n} items missing"),
        }
    } else {
        format!(
            "Design evidence ready · {changes} · {} pictures",
            r.images.len()
        )
    }
}

fn heading(p: &Pull, problems: usize, ready: bool) -> String {
    let r = &p.review;
    let local = r.source.is_local();
    let missing_local = p
        .evidence
        .pictures()
        .iter()
        .filter(|pic| pic.state == super::PictureState::Missing)
        .count();
    if ready {
        if local {
            let n = r.images.len();
            let noun = if n == 1 { "picture" } else { "pictures" };
            format!("Design evidence ready · {n} local {noun}")
        } else {
            format!("Design evidence ready · {} pictures", r.images.len())
        }
    } else if local
        && r.gaps.is_empty()
        && missing_local > 0
        && missing_local == p.evidence.pictures().len()
    {
        if missing_local == 1 {
            "Not ready · 1 local picture missing".into()
        } else {
            format!("Not ready · {missing_local} local pictures missing")
        }
    } else {
        title(p, problems)
    }
}

pub(super) fn render(
    shell: &Shell,
    p: &Pull,
    t: Theme,
    cx: &Context<Shell>,
    panel: Div,
    align_controls: bool,
) -> Div {
    let r = &p.review;
    let (problems, passed): (Vec<_>, Vec<_>) = r.changes.iter().partition(|c| failed(p, c));
    let open = shell.pulls.disclosures.get(&p.url) == Some(&State::Open);
    let ready = r.gaps.is_empty() && p.evidence == Evidence::Checked;
    let [missing, good, bad] = t.colors;
    let local = r.source.is_local();
    let heading = heading(p, problems.len(), ready);
    let mut top = div()
        .flex()
        .items_center()
        .justify_between()
        .gap_x_2()
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(if ready { good } else { bad }))
        .child(
            div()
                .flex()
                .items_center()
                .flex_wrap()
                .gap_2()
                .min_w_0()
                .child(
                    div()
                        .min_w_0()
                        // Remote evidence keeps its full title (changes and pictures) as the
                        // test name, which the wake tests read; local evidence uses its heading.
                        .map(crate::hit!(if local {
                            heading.clone()
                        } else {
                            title(p, problems.len())
                        }))
                        .child(heading),
                )
                .when(local, |d| d.child(crate::local_evidence_pill(t))),
        );
    let panel = panel.when(ready && align_controls, Styled::mr_1);
    if ready {
        top = top
            .flex_wrap()
            .when(align_controls, |d| d.mr(px(-8.)))
            .child(disclosure(p, t, open, None, cx).when(align_controls, Styled::ml_auto));
        if !open {
            return panel.child(top);
        }
    } else {
        top = top.flex_wrap().child(
            div()
                .text_color(rgb(t.muted))
                .text_size(px(12.))
                .child(r.tickets.join(", ")),
        );
    }
    let mut panel = panel.line_height(px(18.)).child(top);
    for gap in &r.gaps {
        let text = gap.to_string();
        panel = panel.child(
            div()
                .flex()
                .gap(px(6.))
                .items_center()
                .text_color(rgb(missing))
                .map(crate::hit!(text.clone()))
                .child(Icon::Square.draw(16., missing))
                .child(text),
        );
    }
    for (index, pic) in p.evidence.pictures().iter().enumerate() {
        panel = panel.child(shell.picture_row(p, pic, t, cx).when(index > 0, |row| {
            row.mt_1().pt_2().border_t_1().border_color(rgb(t.border))
        }));
    }
    panel = panel.child(checks(t, r).text_size(px(12.)));
    if !problems.is_empty() || open {
        panel = panel
            .child(header(t))
            .children(problems.into_iter().map(|c| entry(t, p, c, true)));
        if open {
            panel = panel.children(passed.iter().map(|c| entry(t, p, c, false)));
        }
    }
    if !ready && !passed.is_empty() {
        let verified = matches!(p.evidence, Evidence::Checked | Evidence::Pictures(_));
        panel = panel.child(disclosure(p, t, open, verified.then_some(passed.len()), cx));
    }
    panel
}
