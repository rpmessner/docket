use super::{Finder, Shell, State, transport};
use docket_core::remote::TriagePage;
use gpui::prelude::*;
use std::time::{Duration, Instant, SystemTime};

#[derive(Clone, Default)]
pub(super) struct Reader {
    saved: Option<(TriagePage, SystemTime)>,
    partial: Option<TriagePage>,
    pub(super) failed: bool,
    pub(super) selection: Option<(String, String)>,
    pub(super) next: Option<Instant>,
}

impl Reader {
    pub(super) fn page(&self) -> Option<&TriagePage> {
        self.saved
            .as_ref()
            .map(|(page, _)| page)
            .or(self.partial.as_ref())
    }

    pub(super) fn last_read(&self) -> Option<SystemTime> {
        self.saved.as_ref().map(|(_, at)| *at)
    }

    pub(super) fn missing_projects(&self) -> &[String] {
        self.partial
            .as_ref()
            .map_or(&[], |p| p.unreadable.as_slice())
    }

    pub(super) fn finish(&mut self, page: Option<TriagePage>, now: SystemTime) {
        self.failed = page.is_none();
        if let Some(page) = page {
            if page.unreadable.is_empty() {
                self.saved = Some((page, now));
                self.partial = None;
            } else {
                self.partial = Some(page);
            }
        }
    }
}

impl Shell {
    pub(super) fn poll_far_triage(cx: &Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let Ok(query) = this.update(cx, |shell, _| {
                    let identity = shell.machines.current()?.clone();
                    let route = shell
                        .machines
                        .routes
                        .iter()
                        .find(|m| m.key == identity && m.state == "connected")?
                        .clone();
                    let split = shell.split_visible();
                    let session = shell.machines.session_mut()?;
                    let data = session.data.as_ref()?;
                    let place = &session.prefs.page.tickets;
                    let visible = place.active() == Some(Finder::Triage)
                        || split && place.view == Some(Finder::Triage);
                    let now = Instant::now();
                    if session.state != State::Connected
                        || data.triage_version != Some(1)
                        || !visible
                        || session.triage.next.is_some_and(|at| at > now)
                    {
                        return None;
                    }
                    session.triage.next = now.checked_add(Duration::from_secs(10));
                    Some((route, data.store.clone(), session.generation))
                }) else {
                    break;
                };
                let Some((route, store, generation)) = query else {
                    continue;
                };
                let key = route.key.clone();
                let requested = store.clone();
                let page = cx
                    .background_spawn(async move { transport::triage(&route, &requested) })
                    .await;
                if this
                    .update(cx, |shell, cx| {
                        if let Some(session) = shell.machines.sessions.get_mut(&key)
                            && session.generation == generation
                            && session
                                .data
                                .as_ref()
                                .is_some_and(|d| d.store == store && d.triage_version == Some(1))
                        {
                            session.triage.finish(page, SystemTime::now());
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(partial: bool) -> TriagePage {
        TriagePage {
            day: jiff::civil::Date::ZERO,
            first: vec![],
            in_turn: vec![],
            paused: vec![],
            unreadable: if partial {
                vec!["Harbor".into()]
            } else {
                vec![]
            },
        }
    }

    #[test]
    fn only_complete_triage_reads_replace_the_saved_page_and_its_age() {
        let mut reader = Reader::default();
        let now = SystemTime::UNIX_EPOCH;
        let later = now + Duration::from_secs(30);
        assert!(reader.page().is_none());
        reader.finish(Some(page(true)), now);
        assert!(reader.page().is_some());
        assert_eq!(reader.missing_projects(), ["Harbor"]);
        assert_eq!(reader.last_read(), None);
        reader.finish(Some(page(false)), now);
        reader.finish(Some(page(true)), later);
        reader.finish(None, later);
        assert_eq!(reader.page().unwrap().unreadable, Vec::<String>::new());
        assert_eq!(reader.last_read(), Some(now));
        assert!(reader.failed);
        reader.finish(Some(page(false)), later);
        assert!(!reader.failed);
        let none: &[String] = &[];
        assert_eq!(reader.missing_projects(), none);
        assert_eq!(reader.last_read(), Some(later));
    }
}
