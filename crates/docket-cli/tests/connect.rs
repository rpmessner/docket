use docket_wire::connect::{FromDocket, FromForeman};
use serde_json::Value;
use std::process::Command;

#[test]
fn schema_is_available_without_a_checkout() -> Result<(), Box<dyn std::error::Error>> {
    let output = Command::new(env!("CARGO_BIN_EXE_docket"))
        .current_dir(tempfile::tempdir()?.path())
        .args(["connect", "--schema"])
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/connect.schema.json"
    );
    assert_eq!(
        output.stdout,
        std::fs::read(fixture)?,
        "regenerate connect.schema.json with docket connect --schema"
    );
    let schema: Value = serde_json::from_slice(&output.stdout)?;
    assert_eq!(schema["properties"]["version"]["const"], 1);
    assert!(schema["$defs"]["FromForeman"]["oneOf"].is_array());
    assert!(schema["$defs"]["FromDocket"]["oneOf"].is_array());
    Ok(())
}

#[test]
fn recorded_conversations_round_trip() -> Result<(), Box<dyn std::error::Error>> {
    let transcript = include_str!("fixtures/connect.conversations");
    for (index, line) in transcript.lines().enumerate() {
        let Some((sender, json)) = line.split_once(' ') else {
            continue;
        };
        if sender == "#" {
            continue;
        }
        let actual = match sender {
            "docket" => serde_json::to_value(serde_json::from_str::<FromDocket>(json)?)?,
            "foreman" => serde_json::to_value(serde_json::from_str::<FromForeman>(json)?)?,
            _ => return Err(format!("unknown sender: {sender}").into()),
        };
        assert_eq!(actual, serde_json::from_str::<Value>(json)?, "line {index}");
    }
    Ok(())
}
