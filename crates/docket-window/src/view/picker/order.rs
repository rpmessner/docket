use super::{Choice, Shell, Theme, kit, model, row, stack};
use docket_core::capacity::{BuildSettings, Limits};
use docket_platform::expand_home;
use gpui::{Div, div, prelude::*, px, rgb};
use std::path::{Path, PathBuf};

pub(super) struct ProjectOrder {
    pub(super) roots: Vec<PathBuf>,
    listed: usize,
}

#[derive(Clone, Copy)]
pub(super) enum Direction {
    Up,
    Down,
}

impl Direction {
    fn destination(self, index: usize, len: usize) -> Option<usize> {
        match self {
            Self::Up => index.checked_sub(1),
            Self::Down => Some(index.saturating_add(1)).filter(|next| *next < len),
        }
    }
}

impl ProjectOrder {
    pub(super) fn read(model: &model::Model) -> Self {
        let mut repos = Vec::new();
        for (_, repo) in model.active_projects() {
            if !repo.watched() && !repos.contains(&repo.root) {
                repos.push(repo.root.clone());
            }
        }
        let settings = BuildSettings {
            repos,
            order: model
                .limits
                .order
                .iter()
                .cloned()
                .map(expand_home)
                .collect(),
            ..BuildSettings::default()
        };
        let roots: Vec<_> = settings.ordered().into_iter().cloned().collect();
        let listed = roots
            .iter()
            .take_while(|r| settings.order.contains(r))
            .count();
        Self { roots, listed }
    }

    pub(super) fn index(&self, root: &Path) -> Option<usize> {
        self.roots.iter().position(|r| r == root)
    }

    pub(super) fn place_cell(&self, index: usize, t: Theme) -> Div {
        div()
            .flex_none()
            .w(px(24.))
            .text_size(px(12.))
            .text_color(rgb(t.muted))
            .when(index < self.listed || self.roots.len() == 1, |cell| {
                let place = index.saturating_add(1);
                cell.map(crate::hit!({
                    let name = self
                        .roots
                        .get(index)
                        .map_or_else(String::new, |root| model::name(root));
                    format!("Place {place} {name}")
                }))
                .child(place.to_string())
            })
    }

    fn moved(
        mut self,
        root: &Path,
        direction: Direction,
        saved: &[PathBuf],
    ) -> Option<Vec<PathBuf>> {
        let index = self.index(root)?;
        let to = direction.destination(index, self.roots.len())?;
        self.roots.swap(index, to);
        let listed_after_swap = if to < self.listed {
            self.listed.max(index.saturating_add(1))
        } else {
            self.listed
        };
        let prefix = listed_after_swap.max(to.saturating_add(1));
        let mut active = self.roots.iter().take(prefix).cloned();
        let mut next = Vec::new();
        for path in saved {
            if self.roots.contains(&expand_home(path.clone())) {
                next.extend(active.next());
            } else {
                next.push(path.clone());
            }
        }
        next.extend(active);
        Some(next)
    }

    pub(super) fn arrows(
        &self,
        index: usize,
        root: &Path,
        t: Theme,
        cx: &Context<Shell>,
    ) -> Option<Div> {
        (self.roots.len() > 1).then(|| {
            row().flex_none().gap(px(3.)).pr_2().children(
                [
                    (Direction::Up, "Move up", "↑"),
                    (Direction::Down, "Move down", "↓"),
                ]
                .map(|(direction, label, glyph)| {
                    let enabled = direction.destination(index, self.roots.len()).is_some();
                    let state = if enabled {
                        kit::State::Rest
                    } else {
                        kit::State::Disabled
                    };
                    let root = root.to_path_buf();
                    kit::secondary(
                        t,
                        format!("order-{label}-{}", root.display()),
                        glyph.into(),
                        state,
                    )
                    .px_2()
                    .w(px(32.))
                    .text_size(px(16.))
                    .aria_label(label)
                    .map(crate::hit!({
                        let name = model::name(&root);
                        if enabled {
                            format!("{label} {name}")
                        } else {
                            format!("Disabled {label} {name}")
                        }
                    }))
                    .tooltip(move |_, cx| {
                        cx.new(|_| crate::connection::Tip(label.to_owned(), t))
                            .into()
                    })
                    .when(enabled, |button| {
                        button.on_click(cx.listener(move |s, _, _, cx| {
                            s.move_project(&root, direction, cx);
                        }))
                    })
                }),
            )
        })
    }
}

pub(super) fn with_error(line: Div, error: Option<&String>, t: Theme) -> Div {
    let Some(text) = error else {
        return line;
    };
    stack().child(line).child(
        div()
            .pl(px(32.))
            .pr_2()
            .pb_2()
            .text_sm()
            .text_color(rgb(t.needs_you))
            .map(crate::hit!(text.clone()))
            .child(text.clone()),
    )
}

impl Shell {
    fn move_project(&mut self, root: &Path, direction: Direction, cx: &mut Context<Self>) {
        let (Some(model), Some(menu)) = (&mut self.model, &self.picker.menu) else {
            return;
        };
        let order = ProjectOrder::read(model);
        let Some(next) = order.moved(root, direction, &model.limits.order) else {
            return;
        };
        let selected = self.picker.choices(model, menu).get(menu.active).cloned();
        match Limits::set_order_if(&model.config_path, &next, &model.limits.order) {
            Ok(limits) => {
                model.limits = limits;
                self.last_write = Some(std::time::Instant::now());
                self.picker.select_after_move(model, selected.as_ref());
            }
            Err(error) => {
                let reason = if error.kind() == std::io::ErrorKind::IsADirectory {
                    "the config path is a folder".into()
                } else {
                    model::io_reason(&error)
                };
                if let Some(menu) = &mut self.picker.menu {
                    menu.order_error = Some((
                        root.to_path_buf(),
                        format!("Project order not saved: {reason}. Try again."),
                    ));
                }
            }
        }
        cx.notify();
    }
}

impl super::Picker {
    fn select_after_move(&mut self, model: &model::Model, selected: Option<&Choice>) {
        let Some(menu) = self.menu.as_ref() else {
            return;
        };
        let active =
            selected.and_then(|choice| self.choices(model, menu).iter().position(|c| c == choice));
        if let Some(menu) = self.menu.as_mut() {
            menu.order_error = None;
            menu.active = active.unwrap_or_default();
        }
    }
}
