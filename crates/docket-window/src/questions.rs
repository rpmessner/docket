use crate::{Effect, Event, Shell, State, editor::Editor, navigation, theme::Theme};
use docket_core::question::{Action, Asker, Kind, Question, Questions, State as Status, delivery};
use docket_wire::Response;
use gpui::{AppContext, Context, Entity};
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};
mod cards;
mod feedback;

#[derive(Clone)]
struct Notice {
    asker: Asker,
    message: String,
    revision: usize,
    status: Status,
    result: Option<Result<(), String>>,
}
#[derive(Default)]
pub(super) struct Inbox {
    editors: BTreeMap<String, Entity<Editor>>,
    marked: BTreeMap<String, BTreeSet<usize>>,
    notices: BTreeMap<String, Notice>,
    pending: Option<String>,
    error: Option<(String, String)>,
    heights: BTreeMap<String, gpui::Pixels>,
    exits: BTreeMap<String, feedback::Exit>,
    start: Option<(String, Duration)>,
    highlight: Option<Instant>,
    pub(super) last_write: Option<Instant>,
    snapshot: bool,
    pub(super) preview: Option<(usize, String, String)>,
}
impl Inbox {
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
            marked: self.marked.clone(),
            notices: self.notices.clone(),
            preview: self.preview.clone(),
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
fn waiting(q: &Question) -> bool {
    matches!(q.header.status, Status::Open | Status::SetAside)
}
impl Shell {
    fn questions(&self) -> &[Question] {
        self.model
            .as_ref()
            .and_then(|m| m.questions.get(&self.repo()?.root))
            .map_or(&[], Vec::as_slice)
    }
    pub(super) fn waiting_question(&self, id: &str) -> Option<&Question> {
        self.questions()
            .iter()
            .find(|q| q.header.ticket == id && waiting(q))
    }
    fn question(&self, id: &str) -> Option<&Question> {
        self.questions().iter().find(|q| q.header.id == id)
    }
    pub(super) fn prepare_editors(&mut self, t: Theme, cx: &mut Context<Self>) {
        if !matches!(self.screen, State::Questions | State::Evidence) {
            return;
        }
        let ids: Vec<_> = self
            .questions()
            .iter()
            .filter(|q| waiting(q))
            .map(|q| q.header.id.clone())
            .collect();
        self.inbox.editors.retain(|id, _| ids.contains(id));
        self.inbox.heights.retain(|id, _| ids.contains(id));
        for id in ids {
            self.inbox.heights.entry(id.clone()).or_default();
            self.inbox
                .editors
                .entry(id)
                .or_insert_with(|| cx.new(|cx| Editor::new(t, cx)));
        }
    }
    pub(super) fn refresh_evidence(&mut self) {
        if self.screen == State::Evidence
            && let Some((n, _, _)) = self.inbox.preview
            && let Some(id) = self.selected.clone()
        {
            self.inbox.preview = self.preview(&id, n);
        }
    }
    fn preview(&self, id: &str, n: usize) -> Option<(usize, String, String)> {
        let item = self.question(id)?.evidence.get(n)?;
        let repo = self.repo()?;
        let root = self.model.as_ref()?.roots.get(&repo.root)?;
        let text = if let Some(ticket) = repo.get(item) {
            format!(
                "# {}\n\n{} · P{}\n\n{}",
                ticket.title,
                ticket.status.as_str(),
                ticket.priority,
                ticket.body
            )
        } else if item.starts_with("http://") || item.starts_with("https://") {
            format!("External link · [Open in your browser]({item})")
        } else {
            crate::drawer::read_path(root, item).unwrap_or_else(|_e| {
                format!("Could not read {item}. Check that the file exists and is readable text.")
            })
        };
        Some((n, item.clone(), text))
    }
    pub(super) fn question_action(&mut self, id: &str, cmd: Command) -> Result<(), String> {
        let event = cmd.event();
        let from = self.screen;
        let result: Result<(), String> = (|| {
            let step = navigation::step(from, event).map_err(|e| format!("{e:?}"))?;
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
                    self.inbox.preview = Some(self.preview(id, n).ok_or("unknown evidence entry")?);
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
        self.transition(event, Some(id.to_owned()))
    }
    fn respond(&mut self, id: &str, r: Response) -> Result<(), String> {
        if self.inbox.exits.contains_key(id) {
            return Err("Response already recorded. Wait for the card to move.".into());
        }
        let q = self.question(id).ok_or("question removed")?;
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
                let root = &self.repo().ok_or("no repo")?.root;
                if !Questions::open(root)
                    .and_then(|store| store.show(id))
                    .is_ok_and(|latest| &latest == q)
                {
                    return Err(
                        "The question changed. Check the latest answer before resending.".into(),
                    );
                }
                let notice = self
                    .inbox
                    .notices
                    .get_mut(id)
                    .filter(|n| n.revision == revision && matches!(n.result, Some(Err(_))))
                    .ok_or("no failed notification to resend")?;
                notice.result = None;
                self.inbox.pending = Some(id.to_owned());
                return Ok(());
            }
            Response::Accept => Action::Accept,
            Response::Pick(items) => Action::Pick(items),
            Response::Write(text) if text.trim().is_empty() => {
                return Err("Write an answer before sending.".into());
            }
            Response::Write(text) => Action::Write(text),
            Response::RequestEvidence => Action::RequestEvidence,
            Response::SetAside => Action::SetAside,
            Response::Reopen => Action::Reopen,
        };
        let root = self.repo().ok_or("no repo")?.root.clone();
        let receipt = waiting(q).then(|| cards::receipt(&action));
        let change = Questions::open(&root)
            .and_then(|store| store.respond(q, action))
            .map_err(|e| format!("Could not save response: {e}"))?;
        self.inbox.last_write = Some(Instant::now());
        self.inbox.notices.remove(id);
        if let (Some(asker), Some(message)) =
            (change.question.header.asked_by.clone(), change.notification)
        {
            self.inbox.notices.insert(
                id.to_owned(),
                Notice {
                    asker,
                    message,
                    revision: change.question.history.len(),
                    status: change.question.header.status,
                    result: None,
                },
            );
            self.inbox.pending = Some(id.to_owned());
        }
        if let Some(card) = self
            .model
            .as_mut()
            .and_then(|m| m.questions.get_mut(&root))
            .and_then(|qs| qs.iter_mut().find(|q| q.header.id == id))
        {
            let original = std::mem::replace(card, change.question);
            if let Some(label) = receipt {
                self.inbox.recorded(original, label);
            }
        }
        self.inbox.editors.remove(id);
        self.inbox.marked.remove(id);
        Ok(())
    }
    pub(super) fn deliver(&mut self, cx: &mut Context<Self>) {
        self.deliver_using(cx, delivery::send);
    }
    pub(super) fn deliver_using(
        &mut self,
        cx: &mut Context<Self>,
        send: impl FnOnce(&Asker, &str, Status, &str) -> Result<(), String> + Send + 'static,
    ) {
        self.schedule_feedback(cx);
        let Some(id) = self.inbox.pending.take() else {
            return;
        };
        let Some(job) = self.inbox.notices.get(&id).cloned() else {
            return;
        };
        let revision = job.revision;
        let repo = self.repo().map(|r| crate::model::name(&r.root));
        cx.spawn(async move |this, cx| {
            let (id, delivered) = cx
                .background_spawn(async move {
                    let result = send(&job.asker, &id, job.status, &job.message);
                    (id, result)
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                if let Err(reason) = &delivered
                    && let Some(log) = &shell.journal
                {
                    log.record(
                        "window",
                        repo,
                        None,
                        docket_wire::Detail::NoticeFailed {
                            question: id.clone(),
                            reason: reason.clone(),
                        },
                    );
                }
                if let Some(notice) = shell
                    .inbox
                    .notices
                    .get_mut(&id)
                    .filter(|n| n.revision == revision)
                {
                    notice.result = Some(delivered);
                    cx.notify();
                }
            }));
        })
        .detach();
    }
    fn click_question(&mut self, id: &str, cmd: Command, cx: &mut Context<Self>) {
        self.flush_wheel();
        self.handled_release = true;
        self.source = "click";
        drop(self.question_action(id, cmd));
        self.source = "window";
        self.deliver(cx);
        cx.notify();
    }
}
