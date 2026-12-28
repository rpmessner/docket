#![cfg(test)]

mod executable;
mod fixtures;
mod support;

#[path = "connect/session.rs"]
mod session;

use docket_wire::connect::{FromDocket, FromForeman};
use serde::{Serialize, de::DeserializeOwned};
use std::process::Command;

#[test]
fn schema_is_available_without_a_checkout() {
    let home = tempfile::tempdir().expect("scratch home");
    let output = Command::new(env!("CARGO_BIN_EXE_docket"))
        .current_dir(home.path())
        .envs(support::sandbox(home.path()))
        .args(["connect", "--schema"])
        .output()
        .expect("schema command");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stderr, b"");
    assert_eq!(
        String::from_utf8(output.stdout).expect("UTF-8 schema"),
        include_str!("fixtures/connect.schema.json"),
        "regenerate connect.schema.json with docket connect --schema"
    );
}

#[test]
fn recorded_conversations_round_trip() {
    for line in include_str!("fixtures/connect.conversations").lines() {
        let Some((sender, json)) = line.split_once(' ') else {
            continue;
        };
        match sender {
            "#" => {}
            "docket" => assert_eq!(round_trip::<FromDocket>(json), json),
            "foreman" => assert_eq!(round_trip::<FromForeman>(json), json),
            _ => panic!("unknown sender: {sender}"),
        }
    }
}

fn round_trip<T: DeserializeOwned + Serialize>(json: &str) -> String {
    let frame: T = serde_json::from_str(json).expect("frame");
    serde_json::to_string(&frame).expect("serialized frame")
}
