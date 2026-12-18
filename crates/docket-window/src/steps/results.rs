use super::*;
use crate::kit;
use docket_core::{
    question::delivery::DeliveryError,
    steps::{Delivery as Saved, DeliveryState},
};
use std::path::Path;

pub(super) enum Attempt {
    First(Notice),
    Resend(Saved),
}
impl Attempt {
    pub(super) fn run(self, root: &Path) -> (Option<Saved>, Result<(), DeliveryError>) {
        let notice = match self {
            Self::First(n) => Ok(n),
            Self::Resend(saved) => Steps::open(root).and_then(|s| s.resend(&saved)),
        };
        match notice.and_then(|n| n.attempt_recorded()) {
            Ok((saved, result)) => (Some(saved), result),
            Err(e) => (None, Err(DeliveryError::Uncertain(e.to_string()))),
        }
    }
}

pub(super) fn label(row: &OwnerStep) -> String {
    row.ticket.as_ref().map_or_else(
        || outcome(row.state).into(),
        |ticket| format!("{ticket} · {}", outcome(row.state)),
    )
}

impl Shell {
    pub(super) fn result_list(
        &self,
        root: &Path,
        problem: Option<&str>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let model = self.model.as_ref()?;
        let local: Vec<_> = self
            .steps
            .notices
            .iter()
            .filter(|l| l.root == root)
            // A concurrent sender can win the claim. Its next definitive
            // receipt supersedes our local uncertainty about that attempt.
            .filter(|l| {
                l.state != Delivery::Uncertain
                    || !model
                        .step_results
                        .get(&(l.root.clone(), l.id.clone()))
                        .is_some_and(|r| {
                            matches!(
                                r.state,
                                DeliveryState::Delivered
                                    | DeliveryState::Cleared
                                    | DeliveryState::Failed
                            )
                        })
            })
            .collect();
        let mut list = div()
            .flex()
            .flex_col()
            .gap_2()
            .mt_2()
            .text_size(px(13.))
            .children(local.iter().map(|l| l.render(t, problem)));
        let mut failures = Vec::new();
        let mut visible = !local.is_empty();
        for row in self.owner_rows(self.repo) {
            if local.iter().any(|l| l.id == row.id) {
                continue;
            }
            let Some(saved) = model.step_results.get(&(root.into(), row.id.clone())) else {
                continue;
            };
            match saved.state {
                DeliveryState::Failed => failures.push((row, saved)),
                // A persisted claim without a local task may have been interrupted.
                DeliveryState::Uncertain | DeliveryState::Sending => {
                    visible = true;
                    list = list.child(
                        div()
                            .py_1()
                            .text_color(rgb(t.needs_you))
                            .map(crate::hit!("Delivery uncertain"))
                            .child(format!("{} · Delivery uncertain", label(row))),
                    );
                }
                DeliveryState::New | DeliveryState::Delivered | DeliveryState::Cleared => {}
            }
        }
        if failures.is_empty() {
            return visible.then_some(list);
        }
        failures.sort_by_key(|(row, _)| &row.resolved);
        let count = failures.len();
        let heading = format!(
            "{count} result{} not delivered",
            if count == 1 { "" } else { "s" }
        );
        let error = t.colors[2];
        let group = div()
            .flex()
            .flex_col()
            .rounded_md()
            .bg(rgb(t.wash(error, 10)))
            .p_2()
            .gap_1()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_color(rgb(error))
                    .map(crate::hit!(heading.clone()))
                    .child(Icon::Error.draw(16., error))
                    .child(heading),
            )
            .children(
                failures
                    .into_iter()
                    .map(|(row, saved)| self.failure(root, row, saved, t, cx)),
            );
        Some(list.child(group))
    }

    fn failure(
        &self,
        root: &Path,
        row: &OwnerStep,
        saved: &Saved,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let key = (root.to_owned(), row.id.clone());
        let expanded = self.steps.selected_result.as_ref() == Some(&key);
        let caption = format!("{} · {}", label(row), row.instruction.trim_end_matches('.'));
        let toggle = kit::disclosure(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap_2()
                .child(if expanded { Icon::Down } else { Icon::Right }.draw(16., t.accent))
                .child(div().min_w_0().flex_1().child(caption.clone())),
            SharedString::from(format!("result-{}", row.id)),
            "Step result",
            expanded,
        )
        .aria_label(caption)
        .map(crate::hit!(format!("Expand result {}", row.id)))
        .on_click(cx.listener(move |s, _, _, cx| {
            s.steps.selected_result = (!expanded).then(|| key.clone());
            cx.notify();
        }));
        let line = div()
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .py_1()
            .rounded_md()
            .child(toggle);
        if !expanded {
            return line;
        }
        let id = row.id.clone();
        let target = root.to_owned();
        let receipt = saved.clone();
        let title = label(row);
        let resend = kit::secondary(
            t,
            SharedString::from(format!("resend-{id}")),
            "Resend".into(),
            kit::State::Rest,
        )
        .on_click(cx.listener(move |s, _, _, cx| {
            s.steps.selected_result = None;
            s.send_step(
                target.clone(),
                id.clone(),
                title.clone(),
                Attempt::Resend(receipt.clone()),
                cx,
            );
            cx.notify();
        }));
        let key = (root.to_owned(), row.id.clone());
        let receipt = saved.clone();
        let clear = kit::secondary(
            t,
            SharedString::from(format!("clear-{}", row.id)),
            "Clear".into(),
            kit::State::Rest,
        )
        .on_click(cx.listener(move |s, _, _, cx| {
            s.clear_result(key.clone(), receipt.clone(), cx);
        }));
        line.bg(rgb(t.chrome))
            .child(div().flex().flex_none().gap_2().child(resend).child(clear))
    }

    fn clear_result(&mut self, key: (PathBuf, String), receipt: Saved, cx: &mut Context<Self>) {
        self.steps.selected_result = None;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let root = key.0.clone();
            let result = cx
                .background_spawn(async move { Steps::open(&root)?.clear_delivery(&receipt) })
                .await;
            drop(this.update(cx, |s, cx| {
                if let Some(model) = &mut s.model {
                    match result {
                        Ok(()) => {
                            s.last_write = Some(std::time::Instant::now());
                            model.step_results.remove(&key);
                        }
                        Err(e) => model
                            .notices
                            .push(format!("Could not clear step result: {e}")),
                    }
                }
                cx.notify();
            }));
        })
        .detach();
    }
}
