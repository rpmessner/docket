use super::{Finder, Session, Shell, State, transport};
use docket_core::remote::{HomeRequest, HomeSnapshot, Kind};
use gpui::prelude::*;
use std::{
    collections::BTreeMap,
    sync::Arc,
    time::{Duration, Instant, SystemTime},
};

#[derive(Clone, Default)]
pub(super) struct Reader {
    scopes: BTreeMap<Option<String>, Read>,
}

#[derive(Clone, Default)]
pub(super) struct Read {
    pub(super) saved: Option<(Arc<HomeSnapshot>, SystemTime)>,
    pub(super) failed: bool,
    next: Option<Instant>,
}

impl Read {
    fn finish(&mut self, result: Option<HomeSnapshot>, now: SystemTime) {
        self.failed = result.is_none();
        if let Some(page) = result {
            self.saved = Some((Arc::new(page), now));
        }
    }
}

impl Session {
    pub(super) fn home_visible(&self, split: bool) -> bool {
        let place = &self.prefs.page.tickets;
        place.view == Some(Finder::Home)
            && (place.active().is_some() || split || self.layout == crate::desk::State::Focused)
    }

    pub(super) fn home_supported(&self) -> bool {
        self.data
            .as_ref()
            .is_some_and(|d| d.home_version == Some(1))
    }

    pub(super) fn home_scope_available(&self) -> bool {
        self.prefs.page.project.as_ref().is_none_or(|key| {
            self.data
                .iter()
                .flat_map(|d| &d.projects)
                .any(|p| &p.key == key && p.kind == Kind::Repos)
        })
    }

    pub(super) fn home_read(&self) -> Option<&Read> {
        self.home.scopes.get(&self.prefs.page.project)
    }

    pub(super) fn invalidate_home(&mut self) {
        for read in self.home.scopes.values_mut() {
            read.failed = true;
            read.next = None;
        }
    }

    pub(super) fn refresh_home(&mut self) {
        if let Some(read) = self.home.scopes.get_mut(&self.prefs.page.project) {
            read.next = None;
        }
    }
}

impl Shell {
    pub(super) fn poll_far_home(cx: &Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let Ok(query) = this.update(cx, |shell, _| {
                    let identity = shell.machines.current()?;
                    let route = shell
                        .machines
                        .routes
                        .iter()
                        .find(|m| &m.key == identity && m.state == "connected")?
                        .clone();
                    let split = shell.split_visible();
                    if shell.machines.menu {
                        return None;
                    }
                    let session = shell.machines.session_mut()?;
                    if session.state != State::Connected
                        || !session.home_visible(split)
                        || !session.home_supported()
                        || !session.home_scope_available()
                    {
                        return None;
                    }
                    let store = session.data.as_ref()?.store.clone();
                    let project = session.prefs.page.project.clone();
                    let read = session.home.scopes.entry(project.clone()).or_default();
                    let now = Instant::now();
                    if read.next.is_some_and(|at| at > now) {
                        return None;
                    }
                    read.next = now.checked_add(Duration::from_secs(10));
                    let request = HomeRequest {
                        v: 1,
                        read: "home".into(),
                        project,
                    };
                    Some((route, store, request, session.generation))
                }) else {
                    break;
                };
                let Some((route, store, request, generation)) = query else {
                    continue;
                };
                let key = route.key.clone();
                let expected = store.clone();
                let scope = request.project.clone();
                let result = cx
                    .background_spawn(async move { transport::home(&route, &expected, &request) })
                    .await;
                if this
                    .update(cx, |shell, cx| {
                        if let Some(session) = shell.machines.sessions.get_mut(&key)
                            && session.generation == generation
                            && session.home_supported()
                            && session.data.as_ref().is_some_and(|d| d.store == store)
                            && let Some(read) = session.home.scopes.get_mut(&scope)
                        {
                            read.finish(result, SystemTime::now());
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

    #[test]
    fn repeated_failed_home_reads_keep_the_last_success_and_its_clock() {
        let mut read = Read::default();
        let now = SystemTime::UNIX_EPOCH;
        read.finish(None, now);
        assert!(read.saved.is_none());
        assert!(read.failed);
        read.finish(
            Some(HomeSnapshot {
                scope: "Harbor".into(),
                ..HomeSnapshot::default()
            }),
            now,
        );
        let later = now + Duration::from_secs(60);
        read.finish(None, later);
        read.finish(None, later);
        let (page, at) = read.saved.as_ref().unwrap();
        assert_eq!(page.scope, "Harbor");
        assert_eq!(*at, now);
        read.finish(Some(HomeSnapshot::default()), later);
        assert!(!read.failed);
        assert_eq!(read.saved.unwrap().1, later);
    }
}
