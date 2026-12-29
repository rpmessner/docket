use super::{Choice, Shell, Theme, menu_machine::Event, model, stack};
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
    pub(super) fn destination(self, index: usize, len: usize) -> Option<usize> {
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
    /// One place up or down, from the keyboard.
    pub(super) fn move_project(
        &mut self,
        root: &Path,
        direction: Direction,
        cx: &mut Context<Self>,
    ) {
        let Some(model) = &self.model else {
            return;
        };
        let order = ProjectOrder::read(model);
        let Some(to) = order
            .index(root)
            .and_then(|i| direction.destination(i, order.roots.len()))
        else {
            return;
        };
        self.place_project(root, to, Event::KeyMove, cx);
    }

    /// `root` takes place `to`: what a drag onto a row (`Drop`) and an Alt+arrow (`KeyMove`)
    /// both write, through the menu's table.
    pub(super) fn place_project(
        &mut self,
        root: &Path,
        to: usize,
        event: Event,
        cx: &mut Context<Self>,
    ) {
        let Some(model) = &self.model else {
            return;
        };
        let next = ProjectOrder::read(model).placed(root, to, &model.limits.order);
        let Some(menu) = &mut self.picker.menu else {
            return;
        };
        menu.over = None;
        menu.dragging = None;
        let Some(next) = next else {
            menu.step(Event::Cancel);
            cx.notify();
            return;
        };
        if menu.step(event) != Some(true) {
            cx.notify();
            return;
        }
        let selected = match (&self.model, &self.picker.menu) {
            (Some(model), Some(menu)) => self.picker.choices(model, menu).get(menu.active).cloned(),
            _ => None,
        };
        let Some(model) = &mut self.model else {
            return;
        };
        match Limits::set_order_if(&model.config_path, &next, &model.limits.order) {
            Ok(limits) => {
                model.limits = limits;
                self.last_write = Some(std::time::Instant::now());
                if let Some(menu) = &mut self.picker.menu {
                    menu.step(Event::Saved);
                }
                self.picker.select_after_move(model, selected.as_ref());
            }
            Err(error) => {
                let reason = if error.kind() == std::io::ErrorKind::IsADirectory {
                    "the config path is a folder".into()
                } else {
                    model::io_reason(&error)
                };
                if let Some(menu) = &mut self.picker.menu {
                    menu.step(Event::WriteFailed);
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
        for (index, direction, to) in [
            (1, Direction::Up, Some(0)),
            (1, Direction::Down, Some(2)),
            (0, Direction::Down, Some(1)),
            (2, Direction::Up, Some(1)),
            (0, Direction::Up, None),
            (2, Direction::Down, None),
        ] {
            assert_eq!(direction.destination(index, 3), to, "{index}");
        }
        let moved = order(&["a", "b", "c"], 3).placed(Path::new("b"), 2, &saved);
        assert_eq!(moved, Some(roots(&["a", "c", "b"])));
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
        assert_eq!(
            order(&["a", "b"], 2).placed(Path::new("a"), 0, &saved),
            None
        );
        assert_eq!(
            order(&["a", "b"], 2).placed(Path::new("a"), 2, &saved),
            None
        );
        assert_eq!(
            order(&["a", "b"], 2).placed(Path::new("x"), 1, &saved),
            None
        );
    }
}
