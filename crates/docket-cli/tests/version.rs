mod support;
#[cfg(test)]
mod tests {
    use std::process::Command;

    #[test]
    fn version_prints_package_version_and_succeeds() {
        let config = tempfile::tempdir().expect("scratch config");
        let output = Command::new(env!("CARGO_BIN_EXE_docket"))
            .envs(super::support::sandbox(config.path()))
            .arg("--version")
            .output()
            .expect("docket should launch");

        assert!(output.status.success());
        assert_eq!(output.stdout, b"docket 0.1.0\n");
        assert_eq!(output.stderr, b"");
    }
}
