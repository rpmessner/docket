#![cfg(all(feature = "client", target_os = "linux"))]

#[cfg(test)]
mod tests {
    use docket_platform::owner_boundary::{Reason, Verdict, check};
    use std::{path::Path, process::Command};

    #[test]
    fn cues_are_not_authority() -> Result<(), Box<dyn std::error::Error>> {
        let executable = std::env::current_exe()?;
        for (name, value) in [
            ("HC_LABELS", "owner=true"),
            ("HC_TERMINAL_ID", "owner"),
            ("SSH_CONNECTION", "192.0.2.1 1234 192.0.2.2 22"),
            ("DOCKET_OWNER", "1"),
            ("DOCKET_AGENT_HOOKS", "passed"),
        ] {
            refusal(name, Command::new(&executable).env_clear().env(name, value))?;
        }
        refusal(
            "owner process name",
            Command::new("/usr/bin/bash")
                .env_clear()
                .args(["-c", "exec -a herdr-core \"$0\" \"$@\""])
                .arg(&executable),
        )?;
        refusal(
            "owner argument",
            Command::new("/usr/bin/bash")
                .env_clear()
                .args(["-c", "exec \"$0\" \"$@\" -- --owner"])
                .arg(&executable),
        )
    }

    fn refusal(cue: &str, child: &mut Command) -> Result<(), Box<dyn std::error::Error>> {
        let outcome = child
            .args(["--exact", "tests::outside_protected_projects", "--ignored"])
            .output()?;
        let output = std::str::from_utf8(&outcome.stdout)?;
        if !outcome.status.success() || !output.contains("1 passed") {
            return Err(std::io::Error::other(format!("{cue}: {output}")).into());
        }
        Ok(())
    }

    #[test]
    #[ignore = "child process for cues_are_not_authority"]
    fn outside_protected_projects() -> std::io::Result<()> {
        let fixture = tempfile::tempdir()?;
        let verdict = check(fixture.path(), Path::new("/"));
        if !matches!(
            verdict,
            Verdict::NotProved(Reason::NoPrivateOwnerAccount | Reason::UnprotectedCheckout)
        ) {
            return Err(std::io::Error::other(format!(
                "expected an unproved deployment, got {verdict:?}"
            )));
        }
        Ok(())
    }
}
