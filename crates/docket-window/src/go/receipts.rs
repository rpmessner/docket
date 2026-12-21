use super::{Action, Panel, Receipt, Shell};
use crate::{
    kit,
    theme::{Icon, Theme},
};
use gpui::{Div, SharedString, div, prelude::*, px, rgb};
use std::path::{Path, PathBuf};

pub(super) struct Saved {
    pub root: PathBuf,
    pub key: u64,
    pub receipt: Receipt,
}
impl Panel {
    pub(super) fn remember(&mut self, root: PathBuf, receipt: Receipt) {
        self.serial = self.serial.saturating_add(1);
        self.receipts.push_back(Saved {
            root,
            key: self.serial,
            receipt,
        });
        if self.receipts.len() > 5 {
            self.receipts.pop_front();
        }
    }
    pub(super) fn latest(&self, root: &Path) -> Option<&Saved> {
        self.receipts.iter().rev().find(|r| r.root == root)
    }
}

pub(crate) fn row(
    id: String,
    message: String,
    t: Theme,
    cx: &Context<Shell>,
    undo: impl Fn(&mut Shell, &mut Context<Shell>) + Clone + 'static,
) -> Div {
    let keyboard = undo.clone();
    #[cfg(test)]
    let target = if id.starts_with("go-undo-") {
        "Undo Go".to_owned()
    } else {
        id.clone()
    };
    let button = kit::secondary(t, SharedString::from(id), "Undo".into(), kit::State::Rest)
        .map(crate::hit!(target))
        .aria_label(format!("Undo {message}"))
        .map(crate::hit!(format!("Undo {message}")))
        .on_key_down(cx.listener(move |s, e: &gpui::KeyDownEvent, _, cx| {
            if super::approved::activate(e) {
                keyboard(s, cx);
                cx.stop_propagation();
            }
        }))
        .on_click(cx.listener(move |s, _, _, cx| {
            cx.stop_propagation();
            undo(s, cx);
        }));
    div()
        .flex()
        .items_center()
        .min_w_0()
        .gap(px(8.))
        .px(px(8.))
        .py(px(2.))
        .bg(rgb(t.surface))
        .text_size(px(12.5))
        .line_height(px(18.))
        .text_color(rgb(t.muted))
        .child(Icon::Approved.draw(14., t.muted))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .map(crate::hit!(message.clone()))
                .child(message),
        )
        .child(button)
}
impl Saved {
    pub(super) fn row(&self, backlog: bool, t: Theme, cx: &Context<Shell>) -> Div {
        let key = self.key;
        let root = self.root.clone();
        row(
            format!("go-undo-{key}"),
            self.receipt.message(),
            t,
            cx,
            move |s, cx| {
                if backlog {
                    s.new_action_at(&root, &Action::Undo(key), true, cx);
                } else {
                    s.go_action(&Action::Undo(key), cx);
                }
            },
        )
    }
}
