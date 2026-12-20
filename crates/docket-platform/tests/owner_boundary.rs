#![cfg(all(feature = "client", target_os = "linux"))]

#[cfg(test)]
mod tests {
    use docket_platform::owner_boundary::{Reason, Verdict, check};
    use std::{env, io, path::Path, process::Command};

    const CHILD: &str = "DOCKET_OWNER_BOUNDARY_TEST_CHILD";

    #[test]
    fn cues_are_not_authority() -> io::Result<()> {
        if env::var_os(CHILD).is_some() {
            return outside_protected_projects();
        }
        let executable = env::current_exe()?;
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

    fn refusal(cue: &str, child: &mut Command) -> io::Result<()> {
        let outcome = child
            .env(CHILD, "1")
            .args(["--exact", "tests::cues_are_not_authority"])
            .output()?;
        let output = std::str::from_utf8(&outcome.stdout).map_err(io::Error::other)?;
        if !outcome.status.success() || !output.contains("1 passed") {
            return Err(io::Error::other(format!("{cue}: {output}")));
        }
        Ok(())
    }

    fn outside_protected_projects() -> io::Result<()> {
        let fixture = tempfile::tempdir()?;
        let verdict = check(fixture.path(), Path::new("/"));
        if !matches!(
            verdict,
            Verdict::NotProved(Reason::NoPrivateOwnerAccount | Reason::UnprotectedCheckout)
        ) {
            return Err(io::Error::other(format!(
                "expected an unproved deployment, got {verdict:?}"
            )));
        }
        Ok(())
    }
}
