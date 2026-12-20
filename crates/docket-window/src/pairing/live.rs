//! Owned window backend. The separate courier socket cannot send window input.
use docket_core::{
    Repository, coordinator,
    pull::signed::{
        DeploymentGate, Direction, KeyProvider, TrustStore, UnavailableKeyProvider,
        exchange::{self, Approver, Comparison, Courier, Identity, Now, Progress, Recorder, Scope},
        exchange_wire::{LIMIT, ProofTarget, Refusal, Stage},
    },
    remote::Book,
};
use docket_platform::{control, expand_home};
use gpui::{AppContext, Context};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

#[derive(Clone)]
pub(crate) struct Route {
    pub(crate) projects: BTreeMap<String, String>,
    pub(crate) store: String,
    pub(crate) courier: Arc<dyn Courier>,
}

pub(crate) struct Live {
    gate: DeploymentGate,
    identity: Identity,
    provider: Arc<dyn KeyProvider>,
    trust: TrustStore,
    recorder: Mutex<Recorder>,
    outgoing: Mutex<Option<Approver>>,
}

impl Live {
    pub(crate) fn start(
        gate: &DeploymentGate,
        cx: &Context<crate::Shell>,
    ) -> io::Result<Arc<Self>> {
        if !gate.is_enabled() {
            return Err(Refusal::Unavailable.error());
        }
        let trust = TrustStore::default_location()?;
        let identity = configured_identity(&trust)?;
        let provider: Arc<dyn KeyProvider> = Arc::new(UnavailableKeyProvider);
        let recorder = Recorder::new(gate, identity.clone(), Arc::clone(&provider), trust.clone())?;
        let live = Arc::new(Self {
            gate: gate.clone(),
            identity,
            provider,
            trust,
            recorder: Mutex::new(recorder),
            outgoing: Mutex::new(None),
        });
        Self::listen(&live, cx)?;
        Ok(live)
    }

    fn listen(live: &Arc<Self>, cx: &Context<crate::Shell>) -> io::Result<()> {
        let endpoint = Arc::new(control::Endpoint::bind_pairing()?);
        endpoint.unlink_on_quit(cx);
        let accept = Arc::clone(live);
        cx.spawn(async move |this, cx| {
            while let Ok(stream) = endpoint.accept().await {
                let live = Arc::clone(&accept);
                cx.background_spawn(async move {
                    let (stream, reply) = stream.receive(|connection| {
                        let request = control::read_pairing(connection, LIMIT)?;
                        live.recorder.lock().map_err(poison)?.receive(
                            &request,
                            &scope()?,
                            Now::sample(),
                        )
                    });
                    if let Ok(reply) = reply {
                        drop(control::write_pairing(&stream, &reply, LIMIT));
                    }
                })
                .await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        })
        .detach();
        let reap = Arc::clone(live);
        cx.spawn(async move |_, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let reap = Arc::clone(&reap);
                cx.background_spawn(async move {
                    if let Ok(mut recorder) = reap.recorder.lock() {
                        let scope = scope().unwrap_or_else(|_| Scope {
                            store: String::new(),
                            tracked: BTreeSet::new(),
                        });
                        recorder.reap(&scope, Now::sample());
                    }
                })
                .await;
            }
        })
        .detach();
        Ok(())
    }

    pub(crate) fn begin(&self, route: Route, labels: &[String]) -> io::Result<Comparison> {
        let mut outgoing = self.outgoing.lock().map_err(poison)?;
        if outgoing.is_some() {
            return Err(Refusal::Busy.error());
        }
        let projects = labels
            .iter()
            .map(|name| {
                route
                    .projects
                    .get(name)
                    .cloned()
                    .ok_or_else(|| Refusal::ScopeChanged.error())
            })
            .collect::<io::Result<Vec<_>>>()?;
        let mut approver = Approver::new(
            &self.gate,
            self.identity.clone(),
            Arc::clone(&self.provider),
            self.trust.clone(),
            route.store,
            route.courier,
        )?;
        let comparison = approver.begin(projects, Now::sample())?;
        *outgoing = Some(approver);
        Ok(comparison)
    }

    pub(crate) fn incoming(&self) -> Option<Comparison> {
        let Ok(recorder) = self.recorder.try_lock() else {
            return None;
        };
        recorder.incoming(Instant::now())
    }

    pub(crate) fn confirm(&self, role: Direction, target: &ProofTarget) -> io::Result<Progress> {
        match role {
            Direction::Approving => self.app(|approver| approver.confirm(target, Now::sample())),
            Direction::Recording => {
                let scope = scope()?;
                let mut recorder = self.recorder.lock().map_err(poison)?;
                let status = recorder.confirm_local(target, &scope, Now::sample())?;
                if status.state == Stage::Committed {
                    return self
                        .pinned(role, target)?
                        .ok_or_else(|| Refusal::Inactive.error());
                }
                Ok(Progress::Comparing)
            }
        }
    }

    pub(crate) fn cancel(&self, role: Direction, target: &ProofTarget) -> io::Result<Progress> {
        match role {
            Direction::Approving => self.app(|approver| approver.cancel(target, Now::sample())),
            Direction::Recording => {
                let mut recorder = self.recorder.lock().map_err(poison)?;
                if let Some(pinned) = self.pinned(role, target)? {
                    return Ok(pinned);
                }
                recorder.cancel_local(target)?;
                Ok(Progress::Cancelled)
            }
        }
    }

    pub(crate) fn status(&self, role: Direction, target: &ProofTarget) -> io::Result<Progress> {
        match role {
            Direction::Approving => self.app(|approver| approver.status(target, Now::sample())),
            Direction::Recording => {
                let recorder = self.recorder.lock().map_err(poison)?;
                if let Some(paired) = self.pinned(role, target)? {
                    return Ok(paired);
                }
                if recorder
                    .incoming(Instant::now())
                    .is_some_and(|item| &item.target == target)
                {
                    return Ok(Progress::Comparing);
                }
                Ok(Progress::Cancelled)
            }
        }
    }

    fn pinned(&self, role: Direction, target: &ProofTarget) -> io::Result<Option<Progress>> {
        Ok(self
            .trust
            .list()?
            .into_iter()
            .find(|r| {
                r.local_role == role && r.is_active() && r.transcript_id == target.transcript_id
            })
            .map(|pair| Progress::Paired {
                transcript_id: pair.transcript_id,
                epoch: pair.epoch,
            }))
    }

    fn app(&self, run: impl FnOnce(&mut Approver) -> io::Result<Progress>) -> io::Result<Progress> {
        let mut outgoing = self.outgoing.lock().map_err(poison)?;
        let result = run(outgoing.as_mut().ok_or_else(|| Refusal::Inactive.error())?);
        if matches!(
            result,
            Ok(Progress::Paired { .. }
                | Progress::Cancelled
                | Progress::Expired
                | Progress::Unresolved)
        ) {
            *outgoing = None;
        }
        result
    }

    pub(crate) fn unpair(
        &self,
        role: Direction,
        route: Option<&Route>,
        transcript: &str,
        epoch: u64,
    ) -> io::Result<bool> {
        match role {
            Direction::Approving => {
                let offline: &dyn Courier = &Offline;
                let courier = route.map_or(offline, |route| &*route.courier);
                exchange::unpair_approving(
                    &self.trust,
                    &*self.provider,
                    courier,
                    transcript,
                    epoch,
                    Now::sample(),
                )
            }
            Direction::Recording => {
                self.recorder.lock().map_err(poison)?.revoke_local(
                    transcript,
                    epoch,
                    Now::sample(),
                )?;
                Ok(true)
            }
        }
    }
}

impl super::Peer for Live {
    fn begin(&self, _: &[String]) -> io::Result<String> {
        Err(Refusal::Inactive.error())
    }
    fn confirm(&self) -> io::Result<()> {
        Err(Refusal::Inactive.error())
    }
    fn revoke(&self, _: &str, _: u64) -> io::Result<()> {
        Err(Refusal::Inactive.error())
    }
    fn incoming(&self) -> Option<super::Incoming> {
        let offer = Live::incoming(self)?;
        Some(super::Incoming {
            approving: offer.approving,
            projects: offer.projects,
            code: offer.code,
        })
    }
    fn live(&self) -> bool {
        true
    }
    fn open_exchange(&self, route: Route, projects: &[String]) -> io::Result<Comparison> {
        self.begin(route, projects)
    }
    fn comparison(&self) -> Option<Comparison> {
        Live::incoming(self)
    }
    fn advance_exchange(
        &self,
        action: super::ExchangeAction,
        role: Direction,
        at: &ProofTarget,
    ) -> io::Result<Progress> {
        match action {
            super::ExchangeAction::Confirm => self.confirm(role, at),
            super::ExchangeAction::Status => self.status(role, at),
            super::ExchangeAction::Cancel => self.cancel(role, at),
        }
    }
    fn unpair_live(
        &self,
        role: Direction,
        route: Option<&Route>,
        transcript: &str,
        epoch: u64,
    ) -> io::Result<bool> {
        self.unpair(role, route, transcript, epoch)
    }
}

struct Offline;
impl Courier for Offline {
    fn send(&self, _: &[u8]) -> io::Result<Vec<u8>> {
        Err(io::ErrorKind::NotConnected.into())
    }
}

fn poison<T>(_: std::sync::PoisonError<T>) -> io::Error {
    Refusal::Unavailable.error()
}

fn configured_identity(trust: &TrustStore) -> io::Result<Identity> {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct DeploymentIdentity {
        name: String,
        endpoint_id: String,
    }
    use std::io::Read as _;
    let mut bytes = Vec::new();
    fs::File::open(trust.root().join("identity.json"))?
        .take(1025)
        .read_to_end(&mut bytes)?;
    if bytes.len() > 1024 {
        return Err(Refusal::Invalid.error());
    }
    let identity: DeploymentIdentity = serde_json::from_slice(&bytes)?;
    Ok(Identity {
        name: identity.name,
        endpoint_id: identity.endpoint_id,
    })
}

fn scope() -> io::Result<Scope> {
    let store =
        Book::open(&docket_platform::data_dir()?.join(docket_core::store_paths::REMOTE))?.store;
    let config = coordinator::Config::read()?;
    let roots: Vec<_> = config.repos.into_iter().map(expand_home).collect();
    let tracked = roots
        .iter()
        .filter_map(|root| {
            if Repository::load_with(root, Some(&roots)).is_err() {
                return None;
            }
            Some(root.to_str()?.to_owned())
        })
        .collect();
    Ok(Scope { store, tracked })
}
