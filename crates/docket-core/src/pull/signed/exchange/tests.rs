use super::super::{DeploymentGate, MemoryKeyProvider, TrustStore};
use super::*;
use crate::pull::signed::exchange_wire::{self as wire, Call, Greeting, Hello, Request, VERSION};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

#[test]
fn live_recording_window_announces_its_endpoint() {
    let request = Request {
        v: VERSION,
        store: "recording-store".into(),
        call: Call::Hello(Hello {}),
    };
    let dir = tempfile::tempdir().expect("scratch");
    let mut recorder = Recorder::new(
        &DeploymentGate::verified_for_provider("scratch"),
        Identity {
            name: "recording".into(),
            endpoint_id: "recording-endpoint".into(),
        },
        Arc::new(MemoryKeyProvider::new()),
        TrustStore::new(dir.path().to_path_buf()),
    )
    .expect("live recorder");
    let scope = Scope {
        store: "recording-store".into(),
        tracked: BTreeSet::new(),
    };
    let reply = recorder
        .receive(
            &wire::encode(&request).expect("request"),
            &scope,
            Now::sample(),
        )
        .expect("reply");
    let greeting = wire::unpack::<Greeting>(&request, &reply);
    assert_eq!(
        greeting.expect("greeting").recording_endpoint_id,
        "recording-endpoint"
    );
}

struct Loopback {
    recorder: Mutex<Recorder>,
    scope: Scope,
    now: Mutex<Now>,
    drop_reply: AtomicBool,
}

impl Courier for Loopback {
    fn send(&self, request: &[u8]) -> io::Result<Vec<u8>> {
        let now = *self.now.lock().map_err(poison)?;
        let response = self
            .recorder
            .lock()
            .map_err(poison)?
            .receive(request, &self.scope, now)?;
        if self.drop_reply.swap(false, Ordering::Relaxed) {
            return Err(io::ErrorKind::TimedOut.into());
        }
        Ok(response)
    }
}

struct Scratch {
    _root: tempfile::TempDir,
    app: Approver,
    link: Arc<Loopback>,
    app_trust: TrustStore,
    rec_trust: TrustStore,
    app_keys: Arc<MemoryKeyProvider>,
    rec_keys: Arc<MemoryKeyProvider>,
    now: Now,
}

impl Scratch {
    fn new() -> Self {
        let root = tempfile::tempdir().expect("scratch");
        let now = Now::sample();
        let app_trust = TrustStore::new(root.path().join("app"));
        let rec_trust = TrustStore::new(root.path().join("rec"));
        let app_keys = Arc::new(MemoryKeyProvider::new());
        let rec_keys = Arc::new(MemoryKeyProvider::new());
        let gate = DeploymentGate::verified_for_provider("scratch");
        let scope = Scope {
            store: "recording-store".into(),
            tracked: BTreeSet::from(["project-key".into()]),
        };
        let recorder = Recorder::new(
            &gate,
            identity("my_mac"),
            Arc::<MemoryKeyProvider>::clone(&rec_keys),
            rec_trust.clone(),
        )
        .expect("recorder");
        let link = Arc::new(Loopback {
            recorder: Mutex::new(recorder),
            scope,
            now: Mutex::new(now),
            drop_reply: AtomicBool::new(false),
        });
        let app = Approver::new(
            &gate,
            identity("desktop"),
            Arc::<MemoryKeyProvider>::clone(&app_keys),
            app_trust.clone(),
            link.scope.store.clone(),
            Arc::<Loopback>::clone(&link),
        )
        .expect("approver");
        Self {
            _root: root,
            app,
            link,
            app_trust,
            rec_trust,
            app_keys,
            rec_keys,
            now,
        }
    }

    fn begin(&mut self) -> Comparison {
        self.app
            .begin(vec!["project-key".into()], self.now)
            .expect("begin")
    }

    fn confirm_rec(&self, target: &wire::ProofTarget) -> io::Result<wire::Status> {
        self.link
            .recorder
            .lock()
            .map_err(poison)?
            .confirm_local(target, &self.link.scope, self.now)
    }

    fn assert_empty(&self) {
        assert_eq!(self.app_trust.list().expect("approving pins"), []);
        assert_eq!(self.rec_trust.list().expect("recording pins"), []);
    }
}

fn poison<T>(_: std::sync::PoisonError<T>) -> io::Error {
    io::Error::other("scratch lock poisoned")
}

fn identity(name: &str) -> Identity {
    Identity {
        name: name.into(),
        endpoint_id: format!("endpoint-{name}"),
    }
}

#[test]
fn both_independent_windows_pin_only_after_two_clicks() {
    for recording_first in [false, true] {
        let mut pair = Scratch::new();
        let approving = pair.begin();
        let recording = pair
            .link
            .recorder
            .lock()
            .expect("recorder")
            .incoming(pair.now.monotonic)
            .expect("recording comparison");
        assert_eq!(approving.code, recording.code);
        assert_eq!(
            (&*recording.approving, &*approving.recording),
            ("desktop", "my_mac")
        );
        let target = &approving.target;
        pair.assert_empty();
        let paired = if recording_first {
            assert_eq!(
                pair.confirm_rec(target).expect("recording click").state,
                wire::Stage::Confirmed
            );
            pair.assert_empty();
            assert_eq!(
                pair.app.status(target, pair.now).expect("peer consent"),
                Progress::PeerConfirmed
            );
            pair.app.confirm(target, pair.now)
        } else {
            assert_eq!(
                pair.app.confirm(target, pair.now).expect("approving click"),
                Progress::Comparing
            );
            pair.assert_empty();
            assert_eq!(
                pair.link
                    .recorder
                    .lock()
                    .expect("recording window")
                    .progress_local(target, pair.now.monotonic)
                    .expect("peer consent"),
                Progress::PeerConfirmed
            );
            assert_eq!(
                pair.confirm_rec(target).expect("recording click").state,
                wire::Stage::Committed
            );
            pair.app.status(target, pair.now)
        };
        let Progress::Paired {
            transcript_id,
            epoch,
        } = paired.expect("paired")
        else {
            panic!("not paired")
        };
        let app = pair.app_trust.list().expect("app pin");
        let rec = pair.rec_trust.list().expect("rec pin");
        assert_eq!(app.len(), 1);
        assert_eq!(rec.len(), 1);
        assert_eq!(app[0].transcript_id, target.transcript_id);
        assert_eq!(app[0].approving_key, rec[0].approving_key);
        assert_eq!(app[0].recording_key, rec[0].recording_key);
        assert!(
            unpair_approving(
                &pair.app_trust,
                &*pair.app_keys,
                &*pair.link,
                &transcript_id,
                epoch,
                pair.now
            )
            .expect("verified remote revocation")
        );
        assert!(
            pair.app_keys
                .sign(&app[0].key_handle, "deletion-check", b"scratch")
                .is_err()
        );
        assert!(
            pair.rec_keys
                .sign(&rec[0].key_handle, "deletion-check", b"scratch")
                .is_err()
        );
    }
}

#[test]
fn cancel_after_one_consent_pins_neither_end() {
    for recording_cancels in [false, true] {
        let mut pair = Scratch::new();
        let at = pair.begin().target;
        pair.app.confirm(&at, pair.now).expect("one consent");
        if recording_cancels {
            pair.link
                .recorder
                .lock()
                .expect("recorder")
                .cancel_local(&at)
                .expect("local cancel");
            assert_eq!(
                pair.app.status(&at, pair.now).expect("cancelled"),
                Progress::Cancelled
            );
        } else {
            assert_eq!(
                pair.app.cancel(&at, pair.now).expect("cancelled"),
                Progress::Cancelled
            );
        }
        assert!(pair.confirm_rec(&at).is_err());
        pair.assert_empty();
    }
}

#[test]
fn exact_deadline_refuses_the_second_consent() {
    let mut pair = Scratch::new();
    let at = pair.begin().target;
    pair.app.confirm(&at, pair.now).expect("one consent");
    pair.now.monotonic += WINDOW;
    *pair.link.now.lock().expect("clock") = pair.now;
    assert_eq!(
        pair.confirm_rec(&at).expect_err("expired").kind(),
        io::ErrorKind::TimedOut
    );
    assert_eq!(
        pair.app.status(&at, pair.now).expect("expired"),
        Progress::Expired
    );
    pair.assert_empty();
}

#[test]
fn approving_expiry_cancels_without_waiting_for_recording_clock() {
    let mut pair = Scratch::new();
    let target = pair.begin().target;
    pair.confirm_rec(&target).expect("one consent");
    pair.now.monotonic += WINDOW;
    assert_eq!(
        pair.app.status(&target, pair.now).expect("expired"),
        Progress::Expired
    );
    assert!(pair.confirm_rec(&target).is_err());
    pair.assert_empty();
}

#[test]
fn lost_commit_reply_resolves_by_status_without_replaying_consent() {
    let mut pair = Scratch::new();
    let target = pair.begin().target;
    pair.confirm_rec(&target).expect("first click");
    pair.link.drop_reply.store(true, Ordering::Relaxed);
    assert_eq!(
        pair.app
            .confirm(&target, pair.now)
            .expect_err("lost reply")
            .kind(),
        io::ErrorKind::TimedOut
    );
    assert_eq!(
        pair.app_trust
            .list()
            .expect("no approaching pin before decision reply"),
        []
    );
    assert_eq!(
        pair.rec_trust
            .list()
            .expect("durable decision at recording")
            .len(),
        1
    );
    assert!(matches!(
        pair.app.status(&target, pair.now),
        Ok(Progress::Paired { .. })
    ));
    assert_eq!(
        pair.app_trust
            .list()
            .expect("approving pin after status")
            .len(),
        1
    );
}

#[test]
fn recording_machine_exhausts_states_and_only_pins_after_both_consents() {
    use super::machine::{self, Effect, Event, State};
    let mut visited = 0_usize;
    for row in machine::TABLE {
        for &state in row.from {
            let transition = machine::step(state, row.event);
            assert_eq!(transition, row.result);
            let pins = transition.is_ok_and(|next| next.effects.contains(&Effect::Pin));
            assert_eq!(
                pins,
                matches!(
                    (state, row.event),
                    (State::ApprovingConfirmed, Event::RecordingConsent)
                        | (State::RecordingConfirmed, Event::ApprovingConsent)
                )
            );
            visited = visited.saturating_add(1);
        }
    }
    assert_eq!(visited, 80);
    assert!(machine::mermaid().contains("ApprovingConfirmed"));
    assert!(machine::mermaid().contains("RecordingConfirmed"));
}

#[test]
fn parser_refuses_duplicate_unknown_and_large_fields() {
    for bytes in [
        br#"{"v":1,"v":1,"store":"s","op":"hello","body":{}}"#.as_slice(),
        br#"{"v":1,"store":"s","op":"hello","body":{},"extra":true}"#,
        br#"{"v":1,"store":"s","op":"hello","body":{"unknown":true}}"#,
        br#"{"v":1,"store":"s","op":"hello","op":"hello","body":{}}"#,
        &vec![b' '; wire::LIMIT + 1],
    ] {
        assert!(wire::decode::<Request>(bytes).is_err());
    }
}
