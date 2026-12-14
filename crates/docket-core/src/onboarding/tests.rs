use super::*;

#[test]
fn only_requested_add_can_append() {
    let mut pairs = 0;
    for row in TABLE {
        for from in row.from {
            let result = step(*from, row.event);
            assert_eq!(result, row.result);
            assert_eq!(
                result.is_ok_and(|s| s.effects.contains(&Effect::AppendRepo)),
                (*from, row.event) == (State::Requested, Event::Add)
            );
            pairs += 1;
        }
    }
    assert_eq!(pairs, 16);
}

#[test]
fn reject_malformed_files_and_never_replay_an_added_record() {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("config.toml");
    let path = dir.path().join("requests.json");
    let mut request = Request {
        root: dir.path().join("untrusted"),
        requester: "t1".into(),
        tickets: 0,
        prefix: "old".into(),
        state: State::Requested,
    };
    let replace = |r: &Request| {
        let mut file = tempfile::NamedTempFile::new_in(dir.path()).unwrap();
        serde_json::to_writer(&mut file, &[r]).unwrap();
        file.persist(&path).unwrap();
    };
    let list = || pending(dir.path(), &Config::default());
    fs::File::create_new(&path)
        .unwrap()
        .write_all(b"[{bad")
        .unwrap();
    assert!(list().is_err());
    replace(&request);
    let shown = list().unwrap().pop().unwrap();
    assert!(!shown.root.exists());
    assert!(decide(dir.path(), &config, &shown, true).is_err());
    request.state = State::Added;
    replace(&request);
    assert_eq!(list().unwrap(), Vec::new());
    assert!(decide(dir.path(), &config, &shown, true).is_err());
    request.state = State::Requested;
    for path in ["relative", "/a/../b", "/a\nb", "/fake\u{202e}name"] {
        request.root = path.into();
        replace(&request);
        assert!(list().is_err());
    }
    assert!(!config.exists());
}
