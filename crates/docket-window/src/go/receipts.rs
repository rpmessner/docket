use super::{Action, Panel, Receipt, Shell};
use crate::theme::Theme;
pub(crate) use crate::view::messages::undo::row;
use gpui::{Div, prelude::*};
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
