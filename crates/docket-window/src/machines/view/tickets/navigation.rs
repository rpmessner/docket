use super::{Selection, Session, Shell, State};
use crate::machines::transport;
use docket_core::remote::DocumentRequest;
use gpui::{KeyDownEvent, ScrollHandle, prelude::*};

#[derive(Clone)]
pub(in crate::machines) struct Document {
    store: String,
    selection: Selection,
    pub(super) result: Option<Result<String, String>>,
}

impl Document {
    pub(super) fn matches(&self, s: &Session, selected: &Selection) -> bool {
        self.selection == *selected && s.data.as_ref().is_some_and(|d| d.store == self.store)
    }
}

impl Session {
    pub(in crate::machines) fn invalidate_document(&mut self) {
        if self
            .document
            .as_ref()
            .is_some_and(|doc| doc.result.is_none())
        {
            self.document = None;
        }
    }

    pub(in crate::machines::view) fn ticket_failure(&self) -> bool {
        self.showing_tickets()
            && (super::scoped(self).iter().any(|p| {
                p.sections
                    .tickets
                    .as_ref()
                    .is_some_and(|section| section.error.is_some())
            }) || self.document.as_ref().is_some_and(|doc| {
                doc.result.as_ref().is_some_and(Result::is_err)
                    && self
                        .prefs
                        .page
                        .tickets
                        .selection
                        .as_ref()
                        .is_some_and(|sel| doc.matches(self, sel))
            }))
    }

    pub(in crate::machines::view) fn retry_document(&mut self) {
        if self
            .document
            .as_ref()
            .is_some_and(|d| d.result.as_ref().is_some_and(Result::is_err))
        {
            self.document = None;
        }
    }

    fn request(&self) -> Option<DocumentRequest> {
        let page = &self.prefs.page;
        page.tickets.active()?;
        let sel = page.tickets.selection.as_ref()?;
        let (name, version) = sel.document.as_ref()?;
        let data = self.data.as_ref()?;
        let section = data
            .projects
            .iter()
            .find(|p| p.key == sel.project)?
            .sections
            .tickets
            .as_ref()?;
        let row = section.rows.as_ref()?.iter().find(|r| r.id == sel.ticket)?;
        if self.state != State::Connected
            || section.error.is_some()
            || !row
                .documents
                .as_ref()?
                .iter()
                .any(|doc| doc.name == *name && doc.version.as_ref() == Some(version))
        {
            return None;
        }
        Some(DocumentRequest {
            v: 1,
            read: "detail".into(),
            store: data.store.clone(),
            project: sel.project.clone(),
            target: sel.ticket.clone(),
            document: name.clone(),
            version: version.clone(),
        })
    }
}

impl Shell {
    pub(in crate::machines::view) fn enter_machine_page(&mut self, cx: &mut Context<Self>) {
        self.selection.clear();
        let Some(s) = self.machines.session_mut() else {
            return;
        };
        s.filtering = false;
        s.tools = super::super::super::work::Tools::default();
        s.preview = crate::go::Preview::Off;
        s.expanded.clear();
        s.proposal = None;
        s.linked = None;
        s.scroll = ScrollHandle::default();
        s.decision_scroll = ScrollHandle::default();
        s.reader_scroll = ScrollHandle::default();
        let missing = s.needs_tickets();
        s.retry_document();
        self.save_machine();
        if missing {
            self.machines.visit();
            self.discover(cx);
        }
        self.load_document(cx);
    }

    pub(in crate::machines::view) fn ticket_key(
        &mut self,
        e: &KeyDownEvent,
        cx: &mut Context<Self>,
    ) {
        let split = self.split_visible();
        let Some(s) = self
            .machines
            .session_mut()
            .filter(|s| s.showing_tickets() && !s.home_visible(split) && !s.reading_triage())
        else {
            return;
        };
        let key = &e.keystroke;
        if !s.filtering && key.key != "/" {
            return;
        }
        cx.stop_propagation();
        let text = &mut s.prefs.page.tickets.search;
        match key.key.as_str() {
            "/" if !s.filtering => s.filtering = true,
            "enter" | "escape" => s.filtering = false,
            "backspace" => {
                text.pop();
            }
            "space" => text.push(' '),
            _ if !key.modifiers.control && !key.modifiers.alt && !key.modifiers.platform => {
                if let Some(ch) = &key.key_char {
                    text.push_str(ch);
                } else if key.key.chars().count() == 1 {
                    text.push_str(&key.key);
                }
            }
            _ => return,
        }
        s.scroll = ScrollHandle::default();
        cx.notify();
    }

    pub(super) fn clear_ticket_filter(&mut self, cx: &mut Context<Self>) {
        if let Some(s) = self.machines.session_mut() {
            s.prefs.page.tickets.search.clear();
            s.filters = crate::list::Filters::default();
            s.filtering = false;
            s.scroll = ScrollHandle::default();
        }
        cx.notify();
    }

    pub(in crate::machines) fn load_document(&mut self, cx: &mut Context<Self>) {
        let m = &mut self.machines;
        let Some(route) = m
            .routes
            .iter()
            .find(|r| Some(&r.key) == m.current() && r.state == "connected")
            .cloned()
        else {
            return;
        };
        let Some(s) = m.session_mut() else { return };
        let Some(req) = s.request() else { return };
        let Some(selection) = s.prefs.page.tickets.selection.clone() else {
            return;
        };
        if s.document
            .as_ref()
            .is_some_and(|d| d.matches(s, &selection))
        {
            return;
        }
        let generation = s.generation;
        s.document = Some(Document {
            store: req.store.clone(),
            selection: selection.clone(),
            result: None,
        });
        #[cfg(test)]
        if let Some(doc) = &mut s.document {
            doc.result = Some(transport::fixture_document(&req.store));
            return;
        }
        cx.spawn(async move |this, cx| {
            let key = route.key.clone();
            let store = req.store.clone();
            let result = cx
                .background_spawn(async move { transport::document(&route, &req) })
                .await;
            drop(this.update(cx, |shell, cx| {
                if let Some(doc) = shell
                    .machines
                    .sessions
                    .get_mut(&key)
                    .filter(|session| session.generation == generation)
                    .and_then(|session| session.document.as_mut())
                    .filter(|d| d.selection == selection && d.store == store)
                {
                    doc.result = Some(result);
                    cx.notify();
                }
            }));
        })
        .detach();
    }
}
