use crate::{Effect, Event, Shell, State, answered, editor::Editor, navigation, theme::Theme};
use docket_core::{
    owner_ops::{self, QuestionError, QuestionNotice, QuestionRepeat},
    question::{Action, Asker, Kind, Question, Questions, State as Status, delivery},
};
use docket_wire::Response;
use gpui::{AppContext, Context, Entity};
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};
mod cards;
pub(crate) mod design;
mod feedback;
mod notice;
pub(crate) use notice::AnswerDelivery;
use notice::{Doubt, Notice};

/// One answer whose notice failed, for the footer warning.
pub(super) struct Undelivered {
    pub title: String,
    pub target: String,
    pub timed_out: bool,
}
#[derive(Default)]
pub(super) struct Inbox {
    design: Option<design::Review>,
    pub(super) editors: BTreeMap<String, Entity<Editor>>,
    editor_snapshots: BTreeMap<String, crate::editor::EditorSnapshot>,
    marked: BTreeMap<String, BTreeSet<usize>>,
    always: BTreeMap<String, usize>,
    notices: BTreeMap<String, Notice>,
    pending: Option<String>,
    pub(super) error: Option<(String, String)>,
    heights: BTreeMap<String, gpui::Pixels>,
    exits: BTreeMap<String, feedback::Exit>,
    start: Option<(String, Duration)>,
    highlight: Option<Instant>,
    pub(crate) snapshot: bool,
    pub(super) answers: answered::Panel,
}
impl Inbox {
    pub(crate) fn has_pending_write(&self) -> bool {
        self.pending.is_some()
    }
    pub(super) fn finish_receipt(&mut self, id: &str) {
        // A click in Answered may beat the waiting card's collapse timer.
        // The timer checks this map before touching the selected question.
        self.exits.remove(id);
    }
    pub(super) fn exiting(&self, id: &str) -> bool {
        self.exits.contains_key(id)
    }
    pub(super) fn card_error(&self, id: &str) -> Option<&str> {
        self.error
            .as_ref()
            .filter(|(key, _)| key == id)
            .map(|(_, error)| error.as_str())
    }
    pub(super) fn restore_exits(&mut self, snapshot: &mut Self) {
        self.exits = std::mem::take(&mut snapshot.exits);
    }
    pub(super) fn snapshot(&mut self) -> Self {
        Self {
            exits: std::mem::take(&mut self.exits),
            highlight: self.highlight,
            snapshot: true,
            editor_snapshots: self.editor_snapshots.clone(),
            design: self.design.clone(),
            answers: answered::Panel::restore(&self.answers.position()),
            marked: self.marked.clone(),
            always: self.always.clone(),
            notices: self.notices.clone(),
            error: self.error.clone(),
            ..Self::default()
        }
    }
}
#[derive(Clone)]
pub(super) enum Command {
    Focus,
    Inspect(usize),
    Reply(Response),
}
impl Command {
    fn event(&self) -> Event {
        match self {
            Self::Focus => Event::ShowQuestions,
            Self::Inspect(_) => Event::Inspect,
            Self::Reply(r) => match r {
                Response::Accept => Event::Accept,
                Response::Pick(_) => Event::Choose,
                Response::Write(_) => Event::Write,
                Response::Reopen => Event::Reopen,
                Response::SetAside => Event::Defer,
                Response::RequestEvidence => Event::AskEvidence,
                Response::Resend => Event::Resend,
                Response::Mark(_) => Event::Mark,
            },
        }
    }
}
fn response_error(error: &QuestionError) -> String {
    match error {
        QuestionError::EmptyAnswer => "Write an answer before sending.".into(),
        QuestionError::Save(e) => format!(
            "Could not save response: {}. Try again.",
            crate::model::cause(e)
        ),
    }
}

/// Waiting in Questions. Reviews of research results wait in Results instead.
pub(super) fn waiting(q: &Question) -> bool {
    matches!(q.header.status, Status::Open | Status::SetAside) && q.header.kind != Kind::Review
}

pub(super) fn open_decision(q: &Question) -> bool {
    q.header.status == Status::Open && waiting(q)
}
impl Shell {
    /// Queue delivery of a published answer to its asker, as Questions does.
    pub(super) fn queue_notice(&mut self, q: &Question, root: &std::path::Path, message: String) {
        let id = q.header.id.clone();
        self.inbox.notices.insert(
            id.clone(),
            Notice::new(QuestionNotice::new(q, root, message)),
        );
        self.inbox.pending = Some(id);
    }
    /// Settle a test delivery without Herdr, retrying if the live send already failed.
    #[cfg(test)]
    pub(crate) fn settle_notice(&mut self, id: &str, result: Result<(), String>) {
        if let Some(notice) = self.inbox.notices.get_mut(id) {
            if result.is_ok() {
                notice.resend();
            }
            notice.settle(result);
        }
        self.inbox.pending = None;
    }
    /// The delivery result for a question's latest answer, once known.
    pub(super) fn notice_result(&self, id: &str) -> Option<Result<(), String>> {
        self.inbox.notices.get(id)?.result.clone()
    }
    /// Show a published question without waiting for the next disk refresh.
    pub(super) fn replace_question(&mut self, root: &std::path::Path, question: Question) {
        if let Some(card) = self
            .model
            .as_mut()
            .and_then(|m| m.questions.get_mut(root))
            .and_then(|qs| qs.iter_mut().find(|q| q.header.id == question.header.id))
        {
            *card = question;
        }
    }
    pub(super) fn open_decision_count(&self, index: usize) -> usize {
        self.repo_questions(index)
            .iter()
            .filter(|q| open_decision(q))
            .count()
    }
    pub(super) fn waiting_count(&self, index: usize) -> usize {
        let questions = self.repo_questions(index);
        let waiting_now = questions.iter().filter(|q| waiting(q));
        let Some(inbox) = self
            .model
            .as_ref()
            .and_then(|m| self.question_view(&m.repos.get(index)?.root))
        else {
            return waiting_now.count();
        };
        // A receipt holds its place until Leaving, even after a disk refresh.
        // A deferred or reopened question is already counted by the store.
        waiting_now
            .chain(inbox.exits.values().filter_map(|exit| {
                (exit.phase == feedback::State::Receipt
                    && !questions
                        .iter()
                        .any(|q| q.header.id == exit.original.header.id && waiting(q)))
                .then_some(&exit.original)
            }))
            .count()
    }
    pub(crate) fn questions(&self) -> &[Question] {
        self.model
            .as_ref()
            .and_then(|m| m.questions.get(self.inbox_root()?))
            .map_or(&[], Vec::as_slice)
    }
    pub(super) fn checkout_questions(&self, root: &std::path::Path) -> &[Question] {
        self.model
            .as_ref()
            .and_then(|m| m.questions.get(root))
            .map_or(&[], Vec::as_slice)
    }
    pub(super) fn repo_questions(&self, index: usize) -> &[Question] {
        self.model
            .as_ref()
            .and_then(|m| m.questions.get(&m.repos.get(index)?.root))
            .map_or(&[], Vec::as_slice)
    }
    pub(super) fn waiting_question(&self, id: &str) -> Option<&Question> {
        self.repo_questions(self.ticket_index()?)
            .iter()
            .find(|q| q.header.ticket.as_deref() == Some(id) && waiting(q))
    }
    fn question(&self, id: &str) -> Option<&Question> {
        self.questions().iter().find(|q| q.header.id == id)
    }
    pub(super) fn prepare_editors(
        &mut self,
        t: Theme,
        window: &gpui::Window,
        cx: &mut Context<Self>,
    ) {
        if !self.questions_visible() {
            return;
        }
        if self.desk.answers == answered::State::Detail
            && !self.questions().iter().any(|q| {
                self.desk.question.as_ref() == Some(&q.header.id)
                    && q.header.status == Status::Answered
            })
        {
            self.answer_view(answered::Event::Answers);
            self.desk.question = None;
            self.desk.engaged = None;
        }
        self.prepare_design(cx);
        if self.desk.answers != answered::State::Waiting {
            if self.desk.answers == answered::State::List && self.has_answer_history() {
                self.inbox.answers.prepare(t, cx);
            }
            return;
        }
        let ids: Vec<_> = self
            .questions()
            .iter()
            .filter(|q| waiting(q))
            .map(|q| q.header.id.clone())
            .collect();
        self.inbox.editors.retain(|id, _| ids.contains(id));
        self.inbox.always.retain(|id, _| ids.contains(id));
        self.inbox.heights.retain(|id, _| ids.contains(id));
        for id in ids {
            self.inbox.heights.entry(id.clone()).or_default();
            let restored = self
                .inbox
                .snapshot
                .then(|| self.inbox.editor_snapshots.get(&id).cloned())
                .flatten();
            self.inbox.editors.entry(id).or_insert_with(|| {
                cx.new(|cx| {
                    let mut editor = match restored {
                        Some(state) => Editor::restored(t, state, cx),
                        None => Editor::new(t, cx),
                    };
                    editor.focus = editor.focus.tab_stop(true);
                    editor
                })
            });
        }
        if !self.inbox.snapshot {
            self.inbox.editor_snapshots = self
                .inbox
                .editors
                .iter()
                .map(|(id, editor)| (id.clone(), editor.read(cx).snapshot(window)))
                .collect();
        }
    }
    fn inspect(&mut self, id: &str, n: usize) -> Result<(), String> {
        let q = self.question(id).ok_or("unknown question")?;
        let target = q.evidence.get(n).ok_or("unknown evidence entry")?.clone();
        let siblings = crate::prose::question_links(q, self.evidence_root(true));
        self.open_target(&target, Some(id), &siblings)
    }
    pub(super) fn question_action(&mut self, id: &str, cmd: Command) -> Result<(), String> {
        if self.all_projects() {
            if matches!(cmd, Command::Focus) {
                self.leave_all();
            } else if !matches!(self.combined_row(), crate::scope::Row::Question(_, selected) if selected == id)
            {
                return Err("Open the project’s question first.".into());
            }
        }
        let event = cmd.event();
        let from = self.desk.decision;
        let result: Result<(), String> = (|| {
            let step = navigation::step(from, event).map_err(|e| format!("{e:?}"))?;
            if !self.questions_visible() && !matches!(cmd, Command::Focus) {
                return Err("Open Questions first.".into());
            }
            if from == State::Evidence
                && self.size.width < gpui::px(860.)
                && !matches!(cmd, Command::Focus)
            {
                return Err("go back to the question first".into());
            }
            if self.question(id).is_none() {
                return Err("unknown question in this repo".into());
            }
            match cmd {
                Command::Focus => (),
                Command::Inspect(n) if step.effects.contains(&Effect::Preview) => {
                    self.inspect(id, n)?;
                }
                Command::Reply(response) if step.effects.contains(&Effect::Respond) => {
                    self.respond(id, response)?;
                }
                Command::Inspect(_) | Command::Reply(_) => {
                    return Err("not a question action".into());
                }
            }
            Ok(())
        })();
        if let Err(reason) = result {
            if !self.inbox.exits.contains_key(id) {
                self.inbox.error = Some((id.to_owned(), reason.clone()));
            }
            self.log_transition(
                from,
                event,
                self.question(id).map(|_| id.to_owned()),
                Some(&String::from("question action refused")),
            );
            return Err(reason);
        }
        self.inbox.error = None;
        if event == Event::Inspect {
            return Ok(());
        }
        self.decision_transition(event, Some(id.to_owned()))?;
        if event == Event::Reopen && self.desk.answers == answered::State::Detail {
            self.decision_transition(Event::ShowQuestions, Some(id.to_owned()))?;
            self.show_reopened_at_desk(id);
        }
        Ok(())
    }
    pub(crate) fn answer_deliveries<'a>(
        &'a self,
        root: &std::path::Path,
    ) -> impl Iterator<Item = (&'a Question, AnswerDelivery)> {
        let inbox = self.question_view(root);
        self.model
            .as_ref()
            .and_then(|m| m.questions.get(root))
            .into_iter()
            .flatten()
            .filter_map(move |q| {
                let notice = inbox?.notices.get(&q.header.id)?;
                // A timed-out send shows here as well as on its Answered row; a dismissed one is let go.
                if notice.revision != q.history.len() || notice.doubt == Doubt::Dismissed {
                    return None;
                }
                Some((q, notice.handoff()?))
            })
    }
    /// Answers saved whose notice did not settle and the owner has not let go.
    pub(super) fn undelivered(&self, root: &std::path::Path) -> Vec<Undelivered> {
        let Some(inbox) = self.question_view(root) else {
            return Vec::new();
        };
        self.model
            .as_ref()
            .and_then(|m| m.questions.get(root))
            .into_iter()
            .flatten()
            .filter_map(|q| {
                let n = inbox.notices.get(&q.header.id)?;
                (n.revision == q.history.len()
                    && matches!(n.result, Some(Err(_)))
                    && n.doubt != Doubt::Dismissed)
                    .then(|| Undelivered {
                        title: q.header.title.clone(),
                        target: n.target.clone(),
                        timed_out: n.doubt == Doubt::Timed,
                    })
            })
            .collect()
    }
    pub(super) fn failed_answers(&self, root: &std::path::Path) -> usize {
        self.undelivered(root).len()
    }
    /// The terminal a timed-out notice may or may not have reached, while the owner can still act on it.
    pub(super) fn timed_out_target(&self, q: &Question) -> Option<&str> {
        let n = self.inbox.notices.get(&q.header.id)?;
        (n.revision == q.history.len() && n.doubt == Doubt::Timed && n.result.is_some())
            .then_some(n.target.as_str())
    }
    /// Let go of a timed-out notice: no row line, no warning, no mark.
    pub(super) fn dismiss_notice(&mut self, id: &str) {
        if let Some(n) = self.inbox.notices.get_mut(id)
            && n.doubt == Doubt::Timed
        {
            n.doubt = Doubt::Dismissed;
        }
    }
    fn prepare_resend_answer(
        &mut self,
        root: &std::path::Path,
        id: &str,
    ) -> Result<Notice, String> {
        let q = self
            .model
            .as_ref()
            .and_then(|m| m.questions.get(root)?.iter().find(|q| q.header.id == id))
            .ok_or("question removed")?;
        if !Questions::open(root)
            .and_then(|store| store.show(id))
            .is_ok_and(|latest| &latest == q)
        {
            return Err("The question changed. Check the latest answer before resending.".into());
        }
        let revision = q.history.len();
        let (inbox, _) = self.question_view_mut(root).ok_or("no question notices")?;
        let notice = inbox
            .notices
            .get_mut(id)
            .filter(|n| n.revision == revision && matches!(n.result, Some(Err(_))))
            .ok_or("no failed notification to resend")?;
        if !notice.resend() {
            return Err("no failed notification to resend".into());
        }
        inbox.error = None;
        Ok(notice.clone())
    }
    pub(crate) fn resend_desk_answer(
        &mut self,
        root: &std::path::Path,
        id: &str,
        cx: &mut Context<Self>,
    ) {
        match self.prepare_resend_answer(root, id) {
            Ok(notice) => {
                self.send_answer_notice(id.to_owned(), notice, cx, delivery::answer_result);
            }
            Err(reason) => {
                if let Some((inbox, _)) = self.question_view_mut(root) {
                    inbox.error = Some((id.to_owned(), reason));
                }
            }
        }
        cx.notify();
    }
    fn response_card(&self, id: &str, response: &Response) -> Result<&Question, String> {
        let q = self.question(id).ok_or("question removed")?;
        if q.header.kind == Kind::Design {
            self.check_design(q, response)?;
        }
        Ok(q)
    }
    fn respond(&mut self, id: &str, r: Response) -> Result<(), String> {
        let q = self.response_card(id, &r)?;
        let revision = q.history.len();
        let action = match r {
            Response::Mark(index) => {
                if !waiting(q)
                    || q.header.kind != Kind::Multi
                    || q.header.options.get(index).is_none()
                {
                    return Err("not a multi option".into());
                }
                let checked = self.inbox.marked.entry(id.to_owned()).or_default();
                if !checked.insert(index) {
                    checked.remove(&index);
                }
                return Ok(());
            }
            Response::Resend => {
                let root = self.inbox_root().ok_or("no repo")?.to_owned();
                self.prepare_resend_answer(&root, id)?;
                self.inbox.pending = Some(id.to_owned());
                return Ok(());
            }
            Response::Accept => Action::Accept,
            Response::Pick(items) => Action::Pick(items),
            Response::Write(text) => Action::Write(text),
            Response::RequestEvidence => Action::RequestEvidence,
            Response::SetAside => Action::SetAside,
            Response::Reopen => Action::Reopen,
        };
        owner_ops::validate_question(&action).map_err(|e| response_error(&e))?;
        let root = self
            .decision_checkout()
            .and_then(crate::model::Checkout::readable)
            .ok_or("no repo")?
            .root
            .clone();
        // A receipt belongs to one recorded action, not to the question forever.
        // Let the store validate a different action against the latest revision.
        if self.inbox.exiting(id) && q.history.last().is_some_and(|entry| entry.action == action) {
            return Err("Response already recorded. Wait for the card to move.".into());
        }
        let receipt = cards::receipt(&action);
        let repeat = if matches!(action, Action::Write(_) | Action::Pick(_))
            && self.inbox.always.get(id) == Some(&revision)
        {
            QuestionRepeat::Always
        } else {
            QuestionRepeat::Once
        };
        let change = owner_ops::respond_question(&root, q, action, repeat, self.parked(&root))
            .map_err(|e| response_error(&e))?;
        self.last_write = Some(Instant::now());
        self.inbox.notices.remove(id);
        if let Some(job) = change.notice {
            self.inbox.notices.insert(id.to_owned(), Notice::new(job));
            self.inbox.pending = Some(id.to_owned());
        }
        if let Some(card) = self
            .model
            .as_mut()
            .and_then(|m| m.questions.get_mut(&root))
            .and_then(|qs| qs.iter_mut().find(|q| q.header.id == id))
        {
            self.alerts.published(card, &change.question);
            let original = std::mem::replace(card, change.question);
            if original.header.status != Status::Answered
                || self.desk.answers != answered::State::Detail
            {
                self.inbox.recorded(original, receipt);
            }
        }
        self.inbox.editors.remove(id);
        self.inbox.marked.remove(id);
        self.inbox.always.remove(id);
        Ok(())
    }
    pub(super) fn deliver(&mut self, cx: &mut Context<Self>) {
        self.deliver_using(cx, delivery::answer_result);
    }
    pub(super) fn deliver_using(
        &mut self,
        cx: &mut Context<Self>,
        send: impl FnOnce(
            Option<&Asker>,
            Option<&docket_core::coordinator::Route>,
            &str,
            Status,
            &str,
        ) -> (String, Result<(), delivery::DeliveryError>)
        + Send
        + 'static,
    ) {
        self.schedule_feedback(cx);
        let Some(id) = self.inbox.pending.take() else {
            return;
        };
        let Some(job) = self.inbox.notices.get(&id).cloned() else {
            return;
        };
        self.send_answer_notice(id, job, cx, send);
    }

    fn send_answer_notice(
        &self,
        id: String,
        job: Notice,
        cx: &Context<Self>,
        send: impl FnOnce(
            Option<&Asker>,
            Option<&docket_core::coordinator::Route>,
            &str,
            Status,
            &str,
        ) -> (String, Result<(), delivery::DeliveryError>)
        + Send
        + 'static,
    ) {
        let revision = job.revision;
        let root = job.job.root.clone();
        let repo = Some(crate::model::name(&root));
        let config = self.model.as_ref().map(|m| m.routing.clone());
        cx.spawn(async move |this, cx| {
            let (id, (target, outcome)) = cx
                .background_spawn(async move {
                    let result = job.job.deliver_using(config.as_ref(), send);
                    (id, result)
                })
                .await;
            let timed = matches!(outcome, Err(delivery::DeliveryError::Uncertain(_)));
            let delivered = outcome.map_err(delivery::DeliveryError::reason);
            drop(this.update(cx, |shell, cx| {
                if let Some(log) = &shell.journal {
                    let detail = match &delivered {
                        Ok(()) => docket_wire::Detail::NoticeSent {
                            subject: format!("question {id}"),
                        },
                        Err(reason) => docket_wire::Detail::NoticeFailed {
                            question: id.clone(),
                            reason: reason.clone(),
                        },
                    };
                    log.record("window", repo, None, detail);
                }
                if let Some((inbox, _)) = shell.question_view_mut(&root)
                    && let Some(notice) = inbox
                        .notices
                        .get_mut(&id)
                        .filter(|n| n.revision == revision)
                {
                    notice.target = target;
                    notice.settle(delivered);
                    notice.doubt = if timed { Doubt::Timed } else { Doubt::Settled };
                    cx.notify();
                }
            }));
        })
        .detach();
    }
    pub(super) fn click_question(&mut self, id: &str, cmd: Command, cx: &mut Context<Self>) {
        self.flush_wheel();
        self.handled_release = true;
        self.source = "click";
        drop(self.question_action(id, cmd));
        self.source = "window";
        self.evidence.launch(cx);
        self.deliver(cx);
        cx.notify();
    }
}
