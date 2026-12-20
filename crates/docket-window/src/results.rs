//! The Results tab (docket-u0h): a research build's notes, read in place,
//! commented by section, and finished with Send back or a split Accept.
//!
//! Where a research ticket stands lives in docket-core (`question::review`);
//! this module owns only what the owner is doing in the pane.
use crate::{Shell, editor::Editor, theme::Theme};
use docket_core::question::{
    Action, Question, Questions, State as Status,
    review::{self, Comment, Decision, Drafts, Next, Verdict},
};
use gpui::{AppContext, Context, Entity};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::{Instant, SystemTime},
};

mod view;

docket_fsm::machine! {
    states { Reading, Composing, Choosing, Finished }
    events { Comment, Save, Cancel, Remove, Menu, Finish, Leave }
    effects { OpenComposer, CloseComposer, SaveDraft, RemoveDraft, Publish, ClearReceipt }
    refusals { NothingOpen, Unsaved, Done }
    transitions {
        Reading | Composing | Choosing + Comment => Composing / [OpenComposer];
        Composing + Save => Reading / [SaveDraft, CloseComposer];
        Composing + Cancel => Reading / [CloseComposer];
        Choosing + Cancel => Reading;
        Reading | Choosing + Remove => Reading / [RemoveDraft];
        Reading + Menu => Choosing;
        Choosing + Menu => Reading;
        Reading | Choosing + Finish => Finished / [Publish];
        Reading | Composing | Choosing + Leave => Reading / [CloseComposer];
        Finished + Leave => Reading / [ClearReceipt];
    }
    refuse {
        Finished + Comment => Done;
        Reading | Choosing + Save => NothingOpen;
        Finished + Save => Done;
        Reading + Cancel => NothingOpen;
        Finished + Cancel => Done;
        Composing + Remove => Unsaved;
        Finished + Remove => Done;
        Composing + Menu => Unsaved;
        Finished + Menu => Done;
        Composing + Finish => Unsaved;
        Finished + Finish => Done;
    }
}

impl Refused {
    const fn reason(self) -> &'static str {
        match self {
            Self::NothingOpen => "No comment is open.",
            Self::Unsaved => "Save or cancel your comment first.",
            Self::Done => "This review is finished.",
        }
    }
}

/// A comment being written under one section.
struct Composer {
    note: String,
    section: String,
    /// Index of the draft being edited, if any.
    replaces: Option<usize>,
    editor: Option<Entity<Editor>>,
    restored: Option<crate::editor::EditorSnapshot>,
}

#[derive(Clone)]
struct Note {
    modified: Option<SystemTime>,
    text: Option<String>,
}

/// The review the owner just finished, kept for its receipt until they leave.
#[derive(Clone)]
pub(crate) struct Finished {
    root: PathBuf,
    question: Question,
    at: String,
    coordinator: Option<String>,
}

pub(crate) struct Results {
    state: State,
    note: usize,
    composer: Option<Composer>,
    drafts: Option<(String, Vec<Comment>)>,
    notes: BTreeMap<PathBuf, Note>,
    finished: Option<Finished>,
    error: Option<String>,
    scroll: gpui::ScrollHandle,
    snapshot: bool,
}

impl std::fmt::Debug for Results {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Results")
            .field("state", &self.state)
            .field("note", &self.note)
            .finish_non_exhaustive()
    }
}

impl Default for Results {
    fn default() -> Self {
        Self {
            state: State::Reading,
            note: 0,
            composer: None,
            drafts: None,
            notes: BTreeMap::new(),
            finished: None,
            error: None,
            scroll: gpui::ScrollHandle::default(),
            snapshot: false,
        }
    }
}

impl Results {
    /// A copy for a screenshot; the composer's text comes from its last frame.
    pub(crate) fn snapshot(&self) -> Self {
        Self {
            state: self.state,
            note: self.note,
            composer: self.composer.as_ref().map(|c| Composer {
                note: c.note.clone(),
                section: c.section.clone(),
                replaces: c.replaces,
                editor: None,
                restored: c.restored.clone(),
            }),
            drafts: self.drafts.clone(),
            notes: self.notes.clone(),
            finished: self.finished.clone(),
            error: self.error.clone(),
            scroll: self.scroll.clone(),
            snapshot: true,
        }
    }
}

/// Local time of day for a receipt or a report.
fn clock(stamp: &str) -> Option<String> {
    let Ok(at) = stamp.parse::<jiff::Timestamp>() else {
        return None;
    };
    Some(
        at.to_zoned(jiff::tz::TimeZone::system())
            .strftime("%H:%M")
            .to_string(),
    )
}

/// What the receipt says once a review is finished.
pub(crate) fn verdict_label(v: &Verdict) -> String {
    match (v.decision, v.next) {
        (Decision::SendBack, _) => comments_label("Sent back with", v.comments.len()),
        (Decision::Accept, Some(next)) => format!("Accepted \u{b7} {}", next.name()),
        (Decision::Accept, None) => "Accepted".into(),
    }
}

fn comments_label(lead: &str, n: usize) -> String {
    match n {
        0 => lead.trim_end_matches(" with").to_owned(),
        1 => format!("{lead} 1 comment"),
        n => format!("{lead} {n} comments"),
    }
}

/// The research ticket waits on the owner: Blocked lane, labelled with the review.
/// Sent back, the build is working again, so the card stays where it is.
pub(crate) fn label_board(
    questions: &[Question],
    board: &mut docket_core::graph::dashboard::Dashboard<'_>,
) {
    if !questions
        .iter()
        .any(|q| q.header.kind == docket_core::question::Kind::Review)
    {
        return;
    }
    for row in &mut board.rows {
        let [blocked, ready, building, done] = &mut row.cells;
        for cell in [&mut *blocked, &mut *ready, &mut *building, &mut *done] {
            for card in &mut cell.cards {
                if !review::research(card.ticket) {
                    continue;
                }
                let label = match review::stage(questions, &card.ticket.id) {
                    review::State::Waiting => "results to review",
                    review::State::Revising => "revising after your comments",
                    review::State::Building | review::State::Accepted => continue,
                };
                card.detail = format!("{} \u{b7} {label}", card.ticket.id);
                card.compact = Some(label.into());
            }
        }
        for from in [&mut *ready, &mut *building] {
            while let Some(at) = from.cards.iter().position(|c| {
                review::research(c.ticket)
                    && review::stage(questions, &c.ticket.id) == review::State::Waiting
            }) {
                let mut card = from.cards.remove(at);
                from.count = from.count.saturating_sub(1);
                card.waiting = true;
                blocked.cards.push(card);
                blocked.count = blocked.count.saturating_add(1);
            }
        }
    }
    for (n, header) in board.headers.iter_mut().enumerate() {
        header.count = board
            .rows
            .iter()
            .filter_map(|r| r.cells.get(n))
            .fold(0, |sum, c| sum.saturating_add(c.count));
    }
}

/// The review on screen: waiting, or the one just finished.
pub(crate) struct Shown<'a> {
    pub(crate) root: &'a Path,
    pub(crate) question: &'a Question,
    pub(crate) finished: bool,
}

impl Shell {
    fn result_roots(&self) -> Vec<&Path> {
        if self.machines.decision_data().is_some() || self.watched() {
            return Vec::new();
        }
        let Some(model) = &self.model else {
            return Vec::new();
        };
        if self.all_projects() {
            return model
                .active_projects()
                .filter(|(_, r)| r.readable().is_some())
                .map(|(_, r)| r.root.as_path())
                .collect();
        }
        self.decision_checkout()
            .filter(|r| r.readable().is_some())
            .map_or_default(|r| vec![r.root.as_path()])
    }

    fn waiting_reviews_at(&self, root: &Path) -> impl Iterator<Item = &Question> {
        self.checkout_questions(root).iter().filter(|q| {
            q.header.kind == docket_core::question::Kind::Review
                && matches!(
                    q.header.status,
                    Status::Open | Status::SetAside | Status::NeedsEvidence
                )
        })
    }

    pub(crate) fn project_review_count(&self, index: usize) -> usize {
        self.model
            .as_ref()
            .and_then(|m| m.repos.get(index))
            .filter(|r| r.readable().is_some())
            .map_or(0, |r| self.waiting_reviews_at(&r.root).count())
    }

    /// Reviews waiting for the owner, oldest first.
    fn waiting_reviews(&self) -> Vec<(&Path, &Question)> {
        let mut rows: Vec<_> = self
            .result_roots()
            .into_iter()
            .flat_map(|root| self.waiting_reviews_at(root).map(move |q| (root, q)))
            .collect();
        rows.sort_by(|a, b| a.1.header.created.cmp(&b.1.header.created));
        rows
    }

    pub(crate) fn results_count(&self) -> usize {
        self.waiting_reviews().len()
    }

    /// `Some(count)` while the Results tab belongs on the strip.
    pub(crate) fn results_tab(&self) -> Option<usize> {
        let count = self.results_count();
        (count > 0 || self.results.finished.is_some() || self.desk.results).then_some(count)
    }

    pub(crate) fn shown_review(&self) -> Option<Shown<'_>> {
        if let Some(done) = &self.results.finished {
            return Some(Shown {
                root: &done.root,
                question: &done.question,
                finished: true,
            });
        }
        self.waiting_reviews()
            .into_iter()
            .next()
            .map(|(root, question)| Shown {
                root,
                question,
                finished: false,
            })
    }

    pub(crate) fn show_results(&mut self, cx: &mut Context<Self>) {
        if self
            .pointer_transition(crate::Event::ShowQuestions, None)
            .is_ok()
        {
            self.desk.decision = crate::State::Questions;
            self.desk.preview.clear();
            self.answer_view(crate::answered::Event::Questions);
            self.desk.results = true;
            cx.notify();
        }
    }

    fn results_step(&mut self, event: Event) -> Option<Step> {
        match step(self.results.state, event) {
            Ok(next) => {
                self.results.error = None;
                self.results.state = next.to;
                Some(next)
            }
            Err(why) => {
                self.results.error = Some(why.reason().into());
                None
            }
        }
    }

    /// Comments saved for the review on screen.
    pub(crate) fn review_comments(&self) -> Vec<Comment> {
        match self.shown_review() {
            Some(shown) if shown.finished => {
                review::verdict(shown.question).map_or_default(|v| v.comments.clone())
            }
            Some(shown) => self
                .results
                .drafts
                .as_ref()
                .filter(|(id, _)| *id == shown.question.header.id)
                .map_or_default(|(_, c)| c.clone()),
            None => Vec::new(),
        }
    }

    /// Notes the review names, with their text when readable.
    pub(crate) fn review_notes(&self) -> Vec<(String, Option<&str>)> {
        let Some(shown) = self.shown_review() else {
            return Vec::new();
        };
        shown
            .question
            .evidence
            .iter()
            .filter(|n| review::is_note(n))
            .map(|n| {
                let text = self
                    .results
                    .notes
                    .get(&shown.root.join(n))
                    .and_then(|note| note.text.as_deref());
                (n.clone(), text)
            })
            .collect()
    }

    /// Before render: notes, drafts, the composer's editor, leaving a finished review.
    pub(crate) fn prepare_results(
        &mut self,
        t: Theme,
        window: &gpui::Window,
        cx: &mut Context<Self>,
    ) {
        let visible = self.desk.results && self.desk.decision == crate::State::Questions;
        if !visible && self.results.state == State::Finished {
            self.leave_results();
        }
        let Some((root, question)) = self
            .shown_review()
            .map(|s| (s.root.to_owned(), s.question.clone()))
        else {
            self.results.composer = None;
            return;
        };
        for note in question.evidence.iter().filter(|n| review::is_note(n)) {
            let path = root.join(note);
            let mut modified = None;
            if let Ok(at) = std::fs::metadata(&path).and_then(|m| m.modified()) {
                modified = Some(at);
            }
            if self
                .results
                .notes
                .get(&path)
                .is_some_and(|n| n.modified == modified && modified.is_some())
            {
                continue;
            }
            let readable = review::unreadable(&root, std::slice::from_ref(note)).is_empty();
            let text = match std::fs::read_to_string(&path) {
                Ok(text) if readable => Some(text),
                Ok(_) | Err(_) => None,
            };
            self.results.notes.insert(path, Note { modified, text });
        }
        let id = &question.header.id;
        if !self.results.snapshot && self.results.drafts.as_ref().is_none_or(|(d, _)| d != id) {
            let drafts = Drafts::open(&root).and_then(|d| d.load(id));
            match drafts {
                Ok(comments) => self.results.drafts = Some((id.clone(), comments)),
                Err(e) => {
                    self.results.drafts = Some((id.clone(), Vec::new()));
                    self.results.error = Some(format!(
                        "Could not read saved comments: {}",
                        crate::model::cause(&e)
                    ));
                }
            }
        }
        if let Some(composer) = &mut self.results.composer
            && let Some(editor) = &composer.editor
        {
            if !self.results.snapshot {
                composer.restored = Some(editor.read(cx).snapshot(window));
            }
        } else if let Some(composer) = &mut self.results.composer {
            let restored = composer.restored.clone();
            let draft = composer
                .replaces
                .and_then(|i| self.results.drafts.as_ref()?.1.get(i))
                .map_or_default(|c| c.text.clone());
            composer.editor = Some(cx.new(|cx| {
                let mut editor = match restored {
                    Some(state) => Editor::restored(t, state, cx),
                    None => Editor::draft(t, draft, cx),
                };
                editor.focus = editor.focus.tab_stop(true);
                editor
            }));
        }
    }

    fn leave_results(&mut self) {
        if let Some(next) = self.results_step(Event::Leave) {
            for effect in next.effects {
                match effect {
                    Effect::CloseComposer => self.results.composer = None,
                    Effect::ClearReceipt => {
                        self.results.finished = None;
                        self.results.note = 0;
                        self.results.scroll = gpui::ScrollHandle::default();
                    }
                    Effect::OpenComposer
                    | Effect::SaveDraft
                    | Effect::RemoveDraft
                    | Effect::Publish => {}
                }
            }
        }
    }

    pub(crate) fn select_note(&mut self, index: usize, cx: &mut Context<Self>) {
        self.results.note = index;
        self.results.scroll = gpui::ScrollHandle::default();
        cx.notify();
    }

    /// Open the composer under a section, or on a saved comment to edit it.
    pub(crate) fn compose(
        &mut self,
        note: String,
        section: String,
        replaces: Option<usize>,
        t: Theme,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        if self.results_step(Event::Comment).is_some() {
            let draft = replaces
                .and_then(|i| self.review_comments().get(i).map(|c| c.text.clone()))
                .unwrap_or_default();
            let editor = cx.new(|cx| {
                let mut editor = Editor::draft(t, draft, cx);
                editor.focus = editor.focus.tab_stop(true);
                editor
            });
            editor.read(cx).focus.clone().focus(window, cx);
            self.results.composer = Some(Composer {
                note,
                section,
                replaces,
                editor: Some(editor),
                restored: None,
            });
        }
        cx.notify();
    }

    /// Whether the open composer's editor holds keyboard focus.
    pub(crate) fn composer_focused(&self, w: &gpui::Window, cx: &gpui::App) -> bool {
        self.results
            .composer
            .as_ref()
            .and_then(|c| c.editor.as_ref())
            .is_some_and(|e| e.read(cx).focus.is_focused(w))
    }

    /// Esc cancels the open comment and Ctrl-Enter saves it, as the buttons do. Runs before
    /// the editor, which would otherwise insert a line for Ctrl-Enter.
    pub(crate) fn composer_key(
        &mut self,
        e: &gpui::KeyDownEvent,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        match e.keystroke.key.as_str() {
            "escape" => self.cancel_comment(cx),
            "enter" if e.keystroke.modifiers.control => self.save_comment(cx),
            _ => return,
        }
        cx.stop_propagation();
        window.prevent_default();
    }

    pub(crate) fn cancel_comment(&mut self, cx: &mut Context<Self>) {
        if let Some(next) = self.results_step(Event::Cancel)
            && next.effects.contains(&Effect::CloseComposer)
        {
            self.results.composer = None;
        }
        cx.notify();
    }

    fn write_drafts(&mut self, comments: Vec<Comment>) -> Result<(), String> {
        let shown = self.shown_review().ok_or("No review is open.")?;
        let (root, id) = (shown.root.to_owned(), shown.question.header.id.clone());
        Drafts::open(&root)
            .and_then(|d| d.save(&id, &comments))
            .map_err(|e| format!("Could not save comment: {}", crate::model::cause(&e)))?;
        self.results.drafts = Some((id, comments));
        Ok(())
    }

    pub(crate) fn save_comment(&mut self, cx: &mut Context<Self>) {
        let Some(composer) = &self.results.composer else {
            return;
        };
        let text = composer
            .editor
            .as_ref()
            .map_or_default(|e| e.read(cx).text.trim().to_owned());
        if text.is_empty() {
            self.results.error = Some("Write a comment before saving.".into());
            cx.notify();
            return;
        }
        if text.len() > review::COMMENT_LIMIT {
            self.results.error = Some("Shorten the comment to save it.".into());
            cx.notify();
            return;
        }
        let comment = Comment {
            note: composer.note.clone(),
            section: composer.section.clone(),
            text,
        };
        let mut comments = self.review_comments();
        match composer.replaces.filter(|i| *i < comments.len()) {
            Some(i) => {
                if let Some(slot) = comments.get_mut(i) {
                    *slot = comment;
                }
            }
            None => comments.push(comment),
        }
        if let Err(e) = self.write_drafts(comments) {
            self.results.error = Some(e);
        } else if self.results_step(Event::Save).is_some() {
            self.results.composer = None;
        }
        cx.notify();
    }

    pub(crate) fn remove_comment(&mut self, index: usize, cx: &mut Context<Self>) {
        if step(self.results.state, Event::Remove).is_ok() {
            let mut comments = self.review_comments();
            if index < comments.len() {
                comments.remove(index);
            }
            match self.write_drafts(comments) {
                Ok(()) => {
                    self.results_step(Event::Remove);
                }
                Err(e) => self.results.error = Some(e),
            }
        } else {
            self.results_step(Event::Remove);
        }
        cx.notify();
    }

    pub(crate) fn toggle_next(&mut self, cx: &mut Context<Self>) {
        self.results_step(Event::Menu);
        cx.notify();
    }

    /// Notes that cannot be read stop Accept; each becomes a whole-note comment on Send back.
    fn unreadable_notes(&self) -> Vec<String> {
        self.review_notes()
            .into_iter()
            .filter(|(_, text)| text.is_none())
            .map(|(n, _)| n)
            .collect()
    }

    /// Finish the review on screen: publish the verdict, then apply its effects.
    pub(crate) fn finish_review(
        &mut self,
        decision: Decision,
        next: Option<Next>,
        cx: &mut Context<Self>,
    ) {
        if let Err(e) = self.publish_review(decision, next, cx) {
            self.results.error = Some(e);
        }
        cx.notify();
    }

    fn publish_review(
        &mut self,
        decision: Decision,
        next: Option<Next>,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        let shown = self
            .shown_review()
            .filter(|s| !s.finished)
            .ok_or("No review is waiting.")?;
        let (root, card) = (shown.root.to_owned(), shown.question.clone());
        step(self.results.state, Event::Finish).map_err(|why| why.reason().to_owned())?;
        let unreadable = self.unreadable_notes();
        let mut comments = self.review_comments();
        if decision == Decision::Accept && !unreadable.is_empty() {
            return Err("Accept needs a readable note.".into());
        }
        if decision == Decision::SendBack && comments.is_empty() {
            comments = unreadable
                .into_iter()
                .map(|note| Comment {
                    note,
                    section: String::new(),
                    text: "Can\u{2019}t read this note on main. Land it, then report again.".into(),
                })
                .collect();
        }
        if decision == Decision::SendBack && comments.is_empty() {
            return Err("Comment on a section before sending back.".into());
        }
        let verdict = Verdict {
            decision,
            next,
            comments,
        };
        let event = verdict.event();
        let change = Questions::open(&root)
            .and_then(|store| store.respond(&card, Action::Review(verdict)))
            .map_err(|e| {
                format!(
                    "Could not save your review: {}. Try again.",
                    crate::model::cause(&e)
                )
            })?;
        self.last_write = Some(Instant::now());
        self.results_step(Event::Finish);
        if let Err(e) = Drafts::open(&root).and_then(|d| d.save(&card.header.id, &[])) {
            self.results.error = Some(format!(
                "Saved, but old drafts remain: {}",
                crate::model::cause(&e)
            ));
        }
        let coordinator = self
            .model
            .as_ref()
            .and_then(|m| m.coordinator(&root))
            .map(str::to_owned);
        self.apply_review(&root, &change, event, next, coordinator.as_deref(), cx);
        self.replace_question(&root, change.question.clone());
        self.results.finished = Some(Finished {
            root: root.clone(),
            at: change
                .question
                .header
                .answered
                .as_deref()
                .and_then(clock)
                .unwrap_or_default(),
            question: change.question,
            coordinator,
        });
        self.deliver(cx);
        Ok(())
    }

    /// The review machine's effects, applied after the verdict is published.
    fn apply_review(
        &mut self,
        root: &Path,
        change: &docket_core::question::Change,
        event: review::Event,
        next: Option<Next>,
        coordinator: Option<&str>,
        cx: &Context<Self>,
    ) {
        let q = &change.question;
        let ticket = q.header.ticket.clone().unwrap_or_default();
        let effects = review::step(review::State::Waiting, event).map_or(&[][..], |s| s.effects);
        for effect in effects {
            match effect {
                review::Effect::CloseTicket => {
                    let reason = format!(
                        "Results accepted{}",
                        next.map_or(String::new(), |n| format!(" \u{b7} {}", n.name()))
                    );
                    if let Err(e) = close_research(root, &ticket, reason) {
                        self.results.error = Some(format!(
                            "Accepted, but {ticket} is still open: {}",
                            crate::model::cause(&e)
                        ));
                    }
                }
                review::Effect::NotifyCoordinator => Self::wake(
                    root,
                    coordinator,
                    docket_core::question::delivery::Wake::ResultsAccepted {
                        ticket: ticket.clone(),
                        question: q.header.id.clone(),
                        next,
                    },
                    cx,
                ),
                review::Effect::DeliverComments => {
                    if let Some(message) = &change.notification
                        && !self.parked(root)
                    {
                        self.queue_notice(q, root, message.clone());
                    }
                }
            }
        }
    }
}

fn close_research(
    root: &Path,
    id: &str,
    reason: String,
) -> Result<(), docket_core::RepositoryError> {
    docket_core::Repository::write(root, |repo| {
        let mut ticket = repo
            .get(id)
            .cloned()
            .ok_or_else(|| std::io::Error::other("missing research ticket"))?;
        ticket.transition(
            docket_core::status::Event::Close,
            &docket_core::status::today(),
        );
        ticket.close_reason = Some(reason);
        Ok(ticket)
    })
    .map(drop)
}

#[cfg(test)]
impl Shell {
    pub(crate) fn composer_editor(&self) -> Option<Entity<Editor>> {
        self.results.composer.as_ref()?.editor.clone()
    }
    pub(crate) const fn results_scroll(&self) -> &gpui::ScrollHandle {
        &self.results.scroll
    }
    pub(crate) fn results_error(&self) -> Option<&str> {
        self.results.error.as_deref()
    }
    /// Name the coordinator on a receipt without a live Herdr route.
    pub(crate) fn receipt_coordinator(&mut self, address: &str) {
        if let Some(done) = &mut self.results.finished {
            done.coordinator = Some(address.to_owned());
        }
    }
}

#[cfg(test)]
mod tests;
