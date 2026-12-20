use super::{Event, ExchangeAction, Sheet, State, Work};
use crate::Shell;
use docket_core::pull::signed::{
    Direction,
    exchange::{Comparison, Progress},
};
use gpui::{AppContext, Context};
use std::{io, path::Path, sync::Arc, time::Instant};

fn sheet_code(fingerprint: &str) -> String {
    let Some((first, rest)) = fingerprint.split_at_checked(19) else {
        return fingerprint.to_owned();
    };
    let Some(second) = rest.strip_prefix('-').filter(|s| s.len() == 19) else {
        return fingerprint.to_owned();
    };
    format!("{first} {second}")
}

impl Sheet {
    pub(super) fn show_live_code(&mut self, comparison: Comparison) {
        self.approving = comparison.approving;
        self.recording = comparison.recording;
        self.deadline = Some(comparison.deadline);
        self.code = Some(sheet_code(&comparison.code));
        self.target = Some(comparison.target);
        if self.role == Direction::Recording {
            self.projects = comparison
                .projects
                .iter()
                .filter_map(|key| {
                    Path::new(key)
                        .file_name()
                        .and_then(|name| name.to_str())
                        .map(str::to_owned)
                })
                .collect();
            self.excluded.clear();
            self.fire(Event::Receive);
        } else {
            self.fire(Event::Ready);
        }
    }

    fn apply_live(&mut self, action: ExchangeAction, result: io::Result<Progress>) {
        self.work.finish();
        match result {
            Ok(Progress::PeerConfirmed) if self.state == State::Compare => {
                self.fire(Event::PeerConfirmed);
            }
            Ok(Progress::Paired {
                transcript_id,
                epoch,
            }) => {
                self.pair = Some((transcript_id, epoch));
                self.work = Work::Idle;
                self.target = None;
                self.fire(Event::PairPinned);
            }
            Ok(Progress::Expired) => self.fire(Event::Timeout),
            Ok(Progress::Unresolved) => self.fire(Event::Unreachable),
            Ok(Progress::Cancelled)
                if action != ExchangeAction::Cancel
                    && self.remaining(Instant::now()).is_some_and(|d| d.is_zero()) =>
            {
                self.fire(Event::Timeout);
            }
            Ok(Progress::Cancelled) => self.fire(Event::Cancel),
            Err(error) if self.state == State::Waiting => {
                // A lost reply is not evidence that the other side did not pin.
                self.error = Some(error.to_string());
            }
            Err(error) if action != ExchangeAction::Status => {
                self.error = Some(error.to_string());
                self.fire(Event::Unreachable);
            }
            Ok(Progress::Comparing | Progress::PeerConfirmed) | Err(_) => {}
        }
    }
}

impl Shell {
    pub(super) fn begin_live_pairing(&mut self, cx: &mut Context<Self>) {
        if self.pairing.state != State::Start
            || self.pairing.work.running()
            || self.pairing.selected().is_empty()
        {
            return;
        }
        self.pairing.fire(Event::Begin);
        let Some(route) = self.pairing.route.clone() else {
            self.pairing.fire(Event::Unreachable);
            return;
        };
        self.pairing.work.start();
        let peer = Arc::clone(&self.pairing.peer);
        let projects = self.pairing.selected();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { peer.open_exchange(route, &projects) })
                .await;
            let _result = this.update(cx, |shell, cx| {
                shell.pairing.work.finish();
                match result {
                    Ok(comparison) => {
                        shell.pairing.show_live_code(comparison);
                        if shell.pairing.work.cancelling() {
                            shell.advance_live_pairing(ExchangeAction::Cancel, cx);
                        }
                    }
                    Err(_) if shell.pairing.work.cancelling() => shell.pairing.fire(Event::Cancel),
                    Err(error) => {
                        shell.pairing.error = Some(error.to_string());
                        shell.pairing.fire(Event::Unreachable);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn advance_live_pairing(&mut self, action: ExchangeAction, cx: &mut Context<Self>) {
        if action == ExchangeAction::Cancel {
            self.pairing.work.request_cancel();
        }
        if self.pairing.work.running() {
            if action == ExchangeAction::Confirm && self.pairing.state == State::Compare {
                self.pairing.work.request_confirm();
            }
            return;
        }
        let Some(target) = self.pairing.target.clone() else {
            return;
        };
        if action == ExchangeAction::Confirm {
            if self.pairing.state != State::Compare {
                return;
            }
            self.pairing.fire(Event::Confirm);
        }
        self.pairing.work.start();
        let peer = Arc::clone(&self.pairing.peer);
        let role = self.pairing.role;
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { peer.advance_exchange(action, role, &target) })
                .await;
            let _result = this.update(cx, |shell, cx| {
                shell.pairing.apply_live(action, result);
                if matches!(shell.pairing.work, Work::ConfirmRequested) {
                    shell.advance_live_pairing(ExchangeAction::Confirm, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn unpair_live(&mut self, cx: &mut Context<Self>) {
        if self.pairing.work.running() || self.pairing.state != State::UnpairConfirm {
            return;
        }
        let Some((transcript, epoch)) = self.pairing.pair.clone() else {
            return;
        };
        self.pairing.work.start();
        let peer = Arc::clone(&self.pairing.peer);
        let route = self.pairing.route.clone();
        let role = self.pairing.role;
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    peer.unpair_live(role, route.as_ref(), &transcript, epoch)
                })
                .await;
            let _result = this.update(cx, |shell, cx| {
                shell.pairing.work.finish();
                match result {
                    Ok(true) => shell.pairing.fire(Event::ConfirmUnpair),
                    Ok(false) => shell.pairing.fire(Event::ConfirmUnpairOffline),
                    Err(error) => shell.pairing.error = Some(error.to_string()),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn transcript_fingerprint_fits_the_existing_two_rows() {
        let presented = super::sheet_code("7F3A-9C14-2B8E-4D01-A5E2-6C90-18FB-3D4A");
        assert_eq!(
            presented.split_once(' '),
            Some(("7F3A-9C14-2B8E-4D01", "A5E2-6C90-18FB-3D4A"))
        );
    }
}
