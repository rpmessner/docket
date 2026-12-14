use super::{Choice, Shell, Theme, model};
use gpui::{AvailableSpace, Div, Stateful, Window, prelude::*, px, size};
use std::{cmp::Reverse, path::PathBuf};

pub(crate) fn width(button: Div, window: &mut Window, cx: &mut Context<Shell>) -> u32 {
    let space = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
    let mut element = button.text_size(px(13.)).into_any_element();
    u32::from(element.layout_as_root(space, window, cx).width.ceil())
}

struct Shortcut {
    index: usize,
    root: PathBuf,
    count: usize,
    pinned: bool,
}

fn more(t: Theme, count: usize) -> Stateful<Div> {
    t.button("more-projects", format!("+{count} more need you"), false)
        .flex_none()
}

impl Shell {
    fn ranked(&self, model: &model::Model) -> Vec<Shortcut> {
        let limit = if self.size.width < px(860.) { 2 } else { 4 };
        let mut projects = Vec::new();
        for (index, repo) in model.repos.iter().enumerate() {
            if index == self.repo && !self.all_projects() {
                continue;
            }
            let pinned = self.picker.pins.contains(&repo.root);
            let count = self
                .project_counts(index)
                .into_iter()
                .fold(0usize, usize::saturating_add);
            if pinned || count > 0 {
                projects.push(Shortcut {
                    index,
                    root: repo.root.clone(),
                    count,
                    pinned,
                });
            }
        }
        projects.sort_by_cached_key(|p| model::name(&p.root).to_lowercase());
        for p in projects.iter_mut().filter(|p| p.pinned).skip(limit) {
            p.pinned = false;
        }
        projects.retain(|p| p.pinned || p.count > 0);
        projects.sort_by_key(|p| (!p.pinned, Reverse(if p.pinned { 0 } else { p.count })));
        projects
    }

    fn shortcut(&self, p: &Shortcut, t: Theme, cx: &Context<Self>) -> Stateful<Div> {
        let choice = Choice::Project(p.root.clone());
        t.button_frame(("shortcut", p.index), false)
            .flex()
            .items_center()
            .flex_none()
            .px_2()
            .max_w(px(if p.count == 0 { 124. } else { 180. }))
            .map(crate::hit!(choice.label()))
            .child(self.project_label(&choice, t))
            .on_click(cx.listener(move |s, _, _, cx| s.choose_scope(&choice, cx)))
    }

    pub(super) fn shortcuts(
        &self,
        mut header: Div,
        model: &model::Model,
        available: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let projects = self.ranked(model);
        let t = model.theme.for_window(window);
        let mut remaining = projects.iter().filter(|p| p.count > 0).count();
        let mut used = 0u32;
        let mut shown = 0;
        // Measure whole buttons, including the gap before the next control. The
        // last waiting project can fit even when the overflow control cannot.
        for (i, p) in projects.iter().enumerate() {
            let button = gpui::div().flex().child(self.shortcut(p, t, cx));
            used = used
                .saturating_add(width(button, window, cx))
                .saturating_add(8);
            if used > available {
                break;
            }
            remaining = remaining.saturating_sub(usize::from(p.count > 0));
            if remaining == 0
                || used
                    .saturating_add(width(
                        gpui::div().flex().child(more(t, remaining)),
                        window,
                        cx,
                    ))
                    .saturating_add(8)
                    <= available
            {
                shown = i.saturating_add(1);
            }
        }
        for project in projects.iter().take(shown) {
            header = header.child(self.shortcut(project, t, cx));
        }
        let first: Vec<_> = projects
            .into_iter()
            .skip(shown)
            .filter(|p| p.count > 0)
            .map(|p| p.root)
            .collect();
        if first.is_empty() {
            return header;
        }
        header.child(
            more(t, first.len())
                .on_click(cx.listener(move |s, _, w, cx| s.open_picker(first.clone(), w, cx))),
        )
    }
}
