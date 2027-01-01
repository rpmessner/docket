use crate::{Shell, editor::Editor, journal::Journal, navigation::Event as NavEvent, theme::Theme};
use gpui::{AppContext, Context};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
};

const FILE: &str = "relaunch-session.json";
const LIMIT: u64 = 1024 * 1024;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct RelaunchSession {
    pub(crate) version: u8,
    pub(crate) all_projects: bool,
    pub(crate) repo: Option<PathBuf>,
    pub(crate) screen: Option<String>,
    #[serde(default)]
    pub(crate) decision: Option<String>,
    pub(crate) ticket: Option<String>,
    pub(crate) question: Option<String>,
    pub(crate) local_drafts: BTreeMap<PathBuf, BTreeMap<String, String>>,
}

impl RelaunchSession {
    pub(crate) fn save(&self, journal: Option<&Journal>) -> io::Result<()> {
        let Some(journal) = journal else {
            if !self.local_drafts.is_empty() {
                return Err(io::Error::other(
                    "cannot preserve drafts without state directory",
                ));
            }
            return Ok(());
        };
        let path = journal.0.join(FILE);
        save_private(&path, self)
    }

    pub(crate) fn clear(journal: Option<&Journal>) {
        if let Some(journal) = journal {
            drop(fs::remove_file(journal.0.join(FILE)));
        }
    }

    #[must_use]
    pub(crate) fn take(journal: Option<&Journal>) -> Option<Self> {
        let journal = journal?;
        let path = journal.0.join(FILE);
        let Ok(meta) = path.symlink_metadata() else {
            return None;
        };
        if !meta.is_file() {
            return None;
        }
        let Ok(file) = docket_platform::journal_options().read(true).open(&path) else {
            return None;
        };
        let parsed = match serde_json::from_reader::<_, Self>(file.take(LIMIT)) {
            Ok(session) if session.version == 1 => Some(session),
            Ok(_) | Err(_) => None,
        };
        drop(fs::remove_file(&path));
        parsed
    }
}

fn nav_event(screen: &str) -> Option<NavEvent> {
    match screen {
        "Board" | "Dashboard" | "Home" | "Reading" | "Document" | "Timeline"
        | "TimelineReading" | "TimelineDocument" | "Triage" | "TriageReading"
        | "TriageDocument" | "Backlog" | "BacklogReading" | "BacklogDocument" => {
            Some(NavEvent::Home)
        }
        "Graph" | "GraphReading" | "GraphDocument" => Some(NavEvent::ShowGraph),
        "Questions" | "Evidence" | "Inbox" | "Answered" | "Results" | "Go" | "GoReading" => {
            Some(NavEvent::ShowQuestions)
        }
        "Steps" => Some(NavEvent::ShowSteps),
        "Pulls" | "PullReading" => Some(NavEvent::ShowPulls),
        "List" | "ListReading" | "ListDocument" => Some(NavEvent::ShowList),
        _ => None,
    }
}

fn collect_drafts(
    inbox: &crate::questions::Inbox,
    cx: &Context<Shell>,
) -> BTreeMap<String, String> {
    inbox
        .editors
        .iter()
        .filter_map(|(id, editor)| {
            let text = editor.read(cx).text.clone();
            (!text.is_empty()).then(|| (id.clone(), text))
        })
        .collect()
}

impl Shell {
    #[must_use]
    pub(crate) fn capture_relaunch_session(&self, cx: &Context<Self>) -> RelaunchSession {
        let mut local_drafts: BTreeMap<PathBuf, BTreeMap<String, String>> = BTreeMap::new();
        for (root, inbox) in &self.inboxes {
            let drafts = collect_drafts(inbox, cx);
            if !drafts.is_empty() {
                local_drafts.insert(root.clone(), drafts);
            }
        }
        if let Some(root) = self.inbox_root().map(Path::to_owned) {
            let drafts = collect_drafts(&self.inbox, cx);
            if !drafts.is_empty() {
                local_drafts.insert(root, drafts);
            }
        }
        let repo = self
            .model
            .as_ref()
            .and_then(|m| m.repos.get(self.repo))
            .map(|r| r.root.clone());
        let screen = Some(format!("{:?}", self.current()));
        let decision = Some(format!("{:?}", self.desk.decision));
        let question = self
            .desk
            .engaged
            .clone()
            .or_else(|| self.desk.question.clone());
        RelaunchSession {
            version: 1,
            all_projects: self.all_projects(),
            repo,
            screen,
            decision,
            ticket: self.selected.clone(),
            question,
            local_drafts,
        }
    }

    pub(crate) fn save_relaunch_session(&mut self, cx: &Context<Self>) -> io::Result<()> {
        if self.inbox.has_pending_write() || self.steps.has_pending_write() {
            return Err(io::Error::other("a draft write is still in progress"));
        }
        let session = self.capture_relaunch_session(cx);
        session.save(self.journal.as_ref())
    }

    pub(crate) fn restore_relaunch_session(&mut self, cx: &mut Context<Self>) {
        let Some(session) = self.pending_session.take() else {
            return;
        };
        let t = self.model.as_ref().map_or_else(Theme::default, |m| m.theme);
        if let Some(root) = &session.repo
            && let Some(index) = self
                .model
                .as_ref()
                .and_then(|m| m.repos.iter().position(|r| r.root == *root))
            && index != self.repo
        {
            self.change_repo(index);
        }
        if session.all_projects && !self.all_projects() {
            drop(self.show_all());
        } else if !session.all_projects && self.all_projects() {
            self.leave_all();
        }
        if let Some(decision) = session.decision.as_deref().and_then(nav_event) {
            self.navigate(decision, cx);
        }
        if let Some(screen) = session.screen.as_deref().and_then(nav_event) {
            self.navigate(screen, cx);
        }
        if let Some(ticket) = session.ticket {
            self.selected = Some(ticket);
        }
        if let Some(question) = session.question {
            self.desk.question = Some(question);
        }
        let active_root = self.inbox_root().map(Path::to_owned);
        for (root, drafts) in session.local_drafts {
            let inbox = if active_root.as_ref() == Some(&root) {
                &mut self.inbox
            } else {
                self.inboxes.entry(root).or_default()
            };
            for (id, text) in drafts {
                let editor = cx.new(|cx| {
                    let mut ed = Editor::draft(t, text, cx);
                    ed.focus = ed.focus.tab_stop(true);
                    ed
                });
                inbox.editors.insert(id, editor);
            }
        }
    }
}

/// Replace one private file without exposing partial JSON.
/// # Errors
/// Propagates serialization, publication and durability errors.
fn save_private(path: &Path, value: &impl Serialize) -> io::Result<()> {
    let dir = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer(&mut file, value)?;
    file.as_file().sync_all()?;
    file.persist(path).map_err(|e| e.error)?;
    fs::File::open(dir)?.sync_all()
}
