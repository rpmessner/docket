use crate::Shell;

impl Shell {
    pub(super) fn shot(&mut self) -> Result<Vec<u8>, String> {
        let snapshot = Self {
            model: self.model.take(),
            started: self.started,
            repo: self.repo,
            time_view: self.time_view,
            pulls: self.pulls.snapshot(),
            graph: std::mem::take(&mut self.graph),
            selected: self.selected.clone(),
            document: self.document.clone(),
            drawer: std::mem::take(&mut self.drawer),
            inbox: self.inbox.snapshot(),
            viewer: self.viewer.clone(),
            evidence: self.evidence.clone(),
            screen: self.screen,
            live: self.live.clone(),
            builds: self.builds.clone(),
            limits: self.limits,
            limit_error: self.limit_error.clone(),
            scroll: self.scroll.copy(),
            ..Self::empty(None)
        };
        docket_platform::capture(snapshot, self.size, self.scale, |snapshot| {
            self.inbox.restore_exits(&mut snapshot.inbox);
            self.model = snapshot.model.take();
            self.drawer = std::mem::take(&mut snapshot.drawer);
            self.graph = std::mem::take(&mut snapshot.graph);
        })
    }
}
