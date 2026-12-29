#[cfg(test)]
mod tests {
    #[cfg(unix)]
    #[test]
    fn phone_inbox_in_a_pty() {
        let output = std::process::Command::new("python3")
            .args([
                "-B",
                concat!(env!("CARGO_MANIFEST_DIR"), "/tests/inbox_pty.py"),
                env!("CARGO_BIN_EXE_docket"),
            ])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            std::str::from_utf8(&output.stderr)
                .unwrap_or("PTY verifier returned non-UTF-8 diagnostics")
        );
    }
}
