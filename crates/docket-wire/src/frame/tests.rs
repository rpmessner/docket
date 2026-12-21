use super::*;
use crate::{Action, WindowState};
use std::os::unix::net::UnixStream;

#[test]
fn request_decoder_keeps_the_newline_boundary_and_header_limit() {
    let graph = br#"{"send":{"graph":null}}"#;
    for (suffix, expected) in [
        (b"\n".as_slice(), None),
        (b"", Some("unterminated window header")),
    ] {
        let (socket, mut peer) = UnixStream::pair().unwrap();
        for part in graph.chunks(3).chain([suffix]) {
            peer.write_all(part).unwrap();
        }
        drop(peer);
        let result = read_request(&socket.into());
        match result {
            Ok((Request::Send(Action::Graph(None)), ReplyFormat::Inline)) => {
                assert!(expected.is_none());
            }
            Err(error) => assert_eq!(Some(error.to_string().as_str()), expected),
            other => panic!("unexpected result: {other:?}"),
        }
    }
    let (socket, peer) = UnixStream::pair().unwrap();
    drop(peer);
    assert_eq!(
        read_request(&socket.into()).unwrap_err().to_string(),
        "missing window header"
    );

    for (padding, accepted) in [(16_360, true), (16_361, false)] {
        let (socket, mut peer) = UnixStream::pair().unwrap();
        let writer = std::thread::spawn(move || {
            peer.write_all(graph).unwrap();
            peer.write_all(&vec![b' '; padding]).unwrap();
            peer.write_all(b"\n").unwrap();
        });
        let socket = socket.into();
        assert_eq!(read_request(&socket).is_ok(), accepted);
        writer.join().unwrap();
    }
}

#[test]
fn a_valid_json_prefix_does_not_hide_a_truncated_body() {
    let (socket, mut peer) = UnixStream::pair().unwrap();
    let server = std::thread::spawn(move || {
        let socket = peer.try_clone().unwrap().into();
        assert!(matches!(
            read_request(&socket).unwrap(),
            (Request::State, ReplyFormat::Framed)
        ));
        let state = serde_json::to_vec(&WindowState::default()).unwrap();
        writeln!(peer, "{{\"state_body\":{}}}", state.len().saturating_add(1)).unwrap();
        peer.write_all(&state).unwrap();
    });
    let error = exchange(&socket.into(), &Request::State).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
    assert_eq!(error.to_string(), "incomplete window state body");
    server.join().unwrap();
}

#[test]
fn modern_cli_gets_a_version_error_from_a_legacy_window() {
    let (socket, peer) = UnixStream::pair().unwrap();
    let server = std::thread::spawn(move || {
        let peer = peer.into();
        assert!(read::<Request>(&peer).is_err());
        write(&peer, &Reply::Error("invalid window request".into()), &[]).unwrap();
    });
    let error = exchange(&socket.into(), &Request::State).unwrap_err();
    assert!(error.to_string().contains("protocol version mismatch"));
    server.join().unwrap();
}

#[test]
fn legacy_reader_gets_inline_state_or_a_short_version_error() {
    for screen in ["home".into(), "x".repeat(20_000)] {
        let (socket, peer) = UnixStream::pair().unwrap();
        write(&socket.try_clone().unwrap().into(), &Request::State, &[]).unwrap();
        let peer = peer.into();
        let (request, format) = read_request(&peer).unwrap();
        assert!(matches!(request, Request::State));
        write_reply(
            &peer,
            format,
            &Reply::State(Box::new(WindowState {
                screen: screen.clone(),
                ..WindowState::default()
            })),
            &[],
        )
        .unwrap();
        let reply = read::<Reply>(&socket.into()).unwrap().0;
        if screen == "home" {
            assert!(matches!(reply, Reply::State(state) if state.screen == "home"));
        } else {
            assert!(
                matches!(reply, Reply::Error(error) if error.contains("protocol version mismatch"))
            );
        }
    }
}
