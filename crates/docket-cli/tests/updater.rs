#[cfg(test)]
mod tests {
    #[test]
    fn local_rollout() {
        let home = tempfile::tempdir().expect("scratch home");
        let status = std::process::Command::new("python3")
            .args(["-B", "../../scripts/updater_checks.py"])
            .env("HOME", home.path())
            .env("DOCKET_TEST_CLI", env!("CARGO_BIN_EXE_docket"))
            .status()
            .expect("run updater checks");
        assert!(status.success());
    }
}
