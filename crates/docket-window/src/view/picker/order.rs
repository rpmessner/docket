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

    /// The saved order after `root` moves one place, as the arrows did.
    fn moved(self, root: &Path, direction: Direction, saved: &[PathBuf]) -> Option<Vec<PathBuf>> {
        let index = self.index(root)?;
        let to = direction.destination(index, self.roots.len())?;
        self.placed(root, to, saved)
    }

    /// The saved order after `root` takes place `to`: one write for an arrow, a drag or a key.
    /// The listed prefix grows only as far as the move needs, so a neighbour that was unlisted
    /// stays unlisted.
    pub(super) fn placed(
        mut self,
        root: &Path,
        to: usize,
        saved: &[PathBuf],
    ) -> Option<Vec<PathBuf>> {
        let index = self.index(root)?;
        if to >= self.roots.len() || to == index {
            return None;
        }
        let moving = self.roots.remove(index);
        self.roots.insert(to, moving);
        let listed_after = if to < self.listed {
            self.listed.max(index.saturating_add(1))
        } else {
            self.listed
        };
        let prefix = listed_after.max(to.saturating_add(1));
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

#[cfg(test)]
mod tests {
    use super::{Direction, ProjectOrder};
    use std::path::{Path, PathBuf};

    fn roots(names: &[&str]) -> Vec<PathBuf> {
        names.iter().map(PathBuf::from).collect()
    }

    fn order(names: &[&str], listed: usize) -> ProjectOrder {
        ProjectOrder {
            roots: roots(names),
            listed,
        }
    }

    #[test]
    fn one_place_is_what_the_arrow_wrote() {
        let saved = roots(&["a", "b", "c"]);
        for (root, direction, to) in [
            ("b", Direction::Up, 0),
            ("b", Direction::Down, 2),
            ("a", Direction::Down, 1),
            ("c", Direction::Up, 1),
        ] {
            let arrow = order(&["a", "b", "c"], 3).moved(Path::new(root), direction, &saved);
            let placed = order(&["a", "b", "c"], 3).placed(Path::new(root), to, &saved);
            assert_eq!(arrow, placed, "{root} to {to}");
        }
    }

    #[test]
    fn a_drag_over_several_rows_writes_the_order_those_arrows_would_have() {
        let saved = roots(&["a", "b", "c", "d"]);
        let dragged = order(&["a", "b", "c", "d"], 4).placed(Path::new("a"), 2, &saved);
        assert_eq!(dragged, Some(roots(&["b", "c", "a", "d"])));
        let upward = order(&["a", "b", "c", "d"], 4).placed(Path::new("d"), 0, &saved);
        assert_eq!(upward, Some(roots(&["d", "a", "b", "c"])));
    }

    #[test]
    fn a_drag_keeps_unlisted_neighbours_unlisted() {
        let saved = roots(&["a"]);
        let next = order(&["a", "b", "c", "d"], 1).placed(Path::new("d"), 2, &saved);
        assert_eq!(next, Some(roots(&["a", "b", "d"])));
    }

    #[test]
    fn staying_put_or_leaving_the_list_writes_nothing() {
        let saved = roots(&["a", "b"]);
        assert_eq!(order(&["a", "b"], 2).placed(Path::new("a"), 0, &saved), None);
        assert_eq!(order(&["a", "b"], 2).placed(Path::new("a"), 2, &saved), None);
        assert_eq!(order(&["a", "b"], 2).placed(Path::new("x"), 1, &saved), None);
    }
}
