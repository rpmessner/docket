use std::{ffi::OsStr, io, process::Command, time::Instant};

pub(super) fn client(path: &OsStr, deadline: Instant) -> io::Result<Command> {
    checked_client(
        || {
            let mut hc = Command::new("hc");
            hc.env("PATH", path);
            hc
        },
        deadline,
    )
}

pub(super) fn checked_client(
    command: impl Fn() -> Command,
    deadline: Instant,
) -> io::Result<Command> {
    // Normal hc commands can start a stopped core. Only status is a passive probe.
    #[derive(serde::Deserialize)]
    struct Status {
        #[serde(rename = "pid")]
        _pid: std::num::NonZeroU32,
    }
    let _: Status = super::run(
        command().args(["server", "status", "--json"]),
        deadline,
        None,
    )?;
    Ok(command())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, time::Duration};

    #[test]
    fn dock_client_checks_core_before_reading_labels() {
        let home = tempfile::tempdir().unwrap();
        let bin = home.path().join(".local/bin");
        fs::create_dir_all(&bin).unwrap();
        let path = bin.as_os_str();
        let deadline = Instant::now().checked_add(Duration::from_secs(5)).unwrap();
        assert_eq!(
            client(path, deadline).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        let hc = bin.join("hc");
        let script = r#"#!/bin/sh
cd "${0%/*}" || exit 1
echo "$*" >> calls
case "$*" in
 'server status --json') test -f up || exit 1; echo '{"pid":123}' ;;
 'ls --json') echo '{"terminals":[{"address":"t8","state":"live"}]}' ;;
 *) exit 2 ;;
esac
"#;
        assert!(
            Command::new("/bin/sh")
                .args([
                    "-c",
                    "printf '%s' \"$1\" > \"$2\" && chmod 700 \"$2\"",
                    "fixture",
                    script
                ])
                .arg(&hc)
                .status()
                .unwrap()
                .success()
        );
        assert!(client(path, deadline).is_err());
        fs::File::create(bin.join("up")).unwrap();
        let list: super::super::Listing = super::super::run(
            client(path, deadline).unwrap().args(["ls", "--json"]),
            deadline,
            None,
        )
        .unwrap();
        assert_eq!(list.local_terminals().next().unwrap().address, "t8");
        assert_eq!(
            fs::read_to_string(bin.join("calls")).unwrap(),
            "server status --json\nserver status --json\nls --json\n"
        );
    }
}
