mod support;
#[cfg(test)]
mod tests {
    use super::support;
    use docket_core::remote::{Config, Overview};
    use std::{
        fs::{self, File},
        io::Write,
        process::{Command, Stdio},
    };

    #[test]
    fn overview_is_headless_and_read_only() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let checkout = root.join("sample project");
        assert!(
            Command::new("git")
                .arg("init")
                .arg(&checkout)
                .status()
                .unwrap()
                .success()
        );
        fs::create_dir(root.join("docket")).unwrap();
        let docket = || {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_docket"));
            cmd.env_clear()
                .envs(support::sandbox(root))
                .env("HOME", root)
                .current_dir(&checkout);
            cmd
        };
        assert!(
            docket()
                .args(["init", "--prefix", "app"])
                .status()
                .unwrap()
                .success()
        );
        let ticket = checkout.join("tickets/app-1.md");
        let bytes=b"---\nid: app-1\ntitle: Review this\ntype: task\nstatus: open\npriority: 2\nparent: null\nblocked_by: []\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: 2026-12-14\nclosed: null\nclose_reason: null\n---\n";
        File::create_new(&ticket).unwrap().write_all(bytes).unwrap();
        let snapshot = |request: &[u8]| {
            let mut child = docket()
                .current_dir(root)
                .args(["remote", "snapshot", "--json"])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap();
            child.stdin.take().unwrap().write_all(request).unwrap();
            let output = child.wait_with_output().unwrap();
            assert!(output.status.success());
            output.stdout
        };
        assert_eq!(
            snapshot(br#"{"v":2}"#),
            br#"{"error":"unsupported","supported":[1]}"#
        );
        let read = || {
            serde_json::from_slice::<Overview>(&snapshot(
                br#"{"v":1,"read":"overview","lookup":[]}"#,
            ))
            .unwrap()
        };
        assert_eq!(read().config, Config::Missing);
        let config = root.join("docket/config.toml");
        writeln!(File::create_new(&config).unwrap(), "repos = [{checkout:?}]").unwrap();
        let reply = read();
        assert_eq!(reply.v, 1);
        assert_eq!(reply.config, Config::Ok);
        let project = reply.projects.first().unwrap();
        assert_eq!(project.name, "sample project");
        assert_eq!(project.sections.questions.rows, Some(vec![]));
        assert_eq!(
            project
                .sections
                .go
                .rows
                .as_ref()
                .unwrap()
                .first()
                .unwrap()
                .title,
            "Review this"
        );
        assert!(project.sections.pulls.error.is_some());
        assert_eq!(fs::read(ticket).unwrap(), bytes);
        assert!(
            !docket()
                .args(["remote", "act", "--json"])
                .output()
                .unwrap()
                .status
                .success()
        );
    }
}
