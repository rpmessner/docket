use super::{Action, Panel, Receipt, Shell};
use crate::theme::Theme;
pub(crate) use crate::view::messages::undo::row;
use gpui::{Div, prelude::*};
use std::path::PathBuf;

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
}

impl Saved {
    pub(super) fn row(&self, t: Theme, cx: &Context<Shell>) -> Div {
        let key = self.key;
        row(
            format!("go-undo-{key}"),
            self.receipt.message(),
            t,
            cx,
            move |s, cx| s.go_action(&Action::Undo(key), cx),
        )
    }
}
