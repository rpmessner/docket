#[cfg(test)]
mod tests {
    use std::process::Command;

    #[test]
    fn version_prints_package_version_and_succeeds() {
        let output = Command::new(env!("CARGO_BIN_EXE_docket"))
            .arg("--version")
            .output()
            .expect("docket should launch");

        assert!(output.status.success());
        assert_eq!(output.stdout, b"docket 0.1.0\n");
        assert!(output.stderr.is_empty());
    }
}
