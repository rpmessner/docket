mod support;
#[cfg(test)]
mod tests {
    use std::{fs, io::Write, process::Command};

    #[test]
    fn command_line_contracts() {
        let config = tempfile::tempdir().expect("scratch config");
        // Resolve the gate's Python 3.11+ on the caller's PATH, not Apple's
        // /usr/bin/python3. Commands.setUp restricts PATH before running docket.
        let output = Command::new("python3")
            .envs(
                super::support::sandbox(config.path())
                    .into_iter()
                    .filter(|(key, _)| *key != "PATH"),
            )
            .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/commands.py"))
            .arg(env!("CARGO_BIN_EXE_docket"))
            .output()
            .expect("Python 3.11+ (also required by the gate)");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8(output.stderr).expect("UTF-8")
        );
    }

    #[test]
    fn show_reads_a_ticket_from_the_current_checkout_without_config() {
        let repo = std::env::temp_dir().join(format!("docket-read-{}", std::process::id()));
        fs::create_dir_all(repo.join("tickets")).expect("fixture directory");
        assert!(
            Command::new("git")
                .args(["init", "--quiet"])
                .arg(&repo)
                .status()
                .expect("git")
                .success()
        );
        let mut file = fs::File::create(repo.join("tickets/test-1.md")).expect("fixture file");
        file.write_all(b"---\nid: test-1\ntitle: \"Read me\"\ntype: task\nstatus: open\npriority: 2\nparent: null\nblocked_by: []\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: 2026-12-12\nclosed: null\nclose_reason: null\n---\n\nHello.\n").expect("fixture write");
        let output = Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(&repo)
            .envs(super::support::sandbox(&repo))
            .args(["show", "test-1", "--json"])
            .output()
            .expect("docket");
        fs::remove_dir_all(&repo).expect("fixture cleanup");
        assert!(output.status.success(), "{output:?}");
        assert_eq!(
            String::from_utf8(output.stdout).expect("UTF-8"),
            "{\"blocked_by\":[],\"body\":\"Hello.\\n\",\"close_reason\":null,\"previous_wait\":null,\"closed\":null,\"created\":\"2026-12-12\",\"discovered_from\":null,\"id\":\"test-1\",\"labels\":[],\"parent\":null,\"priority\":2,\"related\":[],\"status\":\"open\",\"supersedes\":[],\"title\":\"Read me\",\"type\":\"task\",\"proposal_complete\":false,\"visual\":null,\"visual_quote\":null}\n"
        );
    }
}
