//! Only the pure forge module and its window reader know the host protocol.
#[cfg(test)]
mod tests {
    use std::{fs, io, path::Path};

    fn scan(dir: &Path, violations: &mut Vec<String>) -> io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            if path.ends_with("docket-core/src/forge.rs")
                || path.ends_with("docket-window/src/pulls/forge.rs")
                || path.ends_with("docket-window/src/pulls/forge")
                || path.ends_with("tests.rs")
                || path.ends_with("input_tests.rs")
                || path.ends_with("input_tests")
            {
                continue;
            }
            if path.is_dir() {
                scan(&path, violations)?;
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                let source = fs::read_to_string(&path)?;
                let mut tests = false;
                let mut previous = "";
                for (i, line) in source.lines().enumerate() {
                    if previous == "#[cfg(test)]" && line == "mod tests {" {
                        tests = true;
                    }
                    previous = line;
                    if tests {
                        tests = line != "}";
                        continue;
                    }
                    let text = line.trim_start();
                    if text.starts_with("//")
                        || (path.ends_with("docket-cli/src/catalog.rs")
                            && text.starts_with("\"question new --pull "))
                    {
                        continue;
                    }
                    if [
                        "github.com",
                        "githubusercontent.com",
                        "/pull/",
                        "/pulls",
                        "\"gh\"",
                        "\"gh pr ",
                        "\"gh api ",
                    ]
                    .iter()
                    .any(|needle| text.contains(needle))
                    {
                        violations.push(format!("{}:{}", path.display(), i.saturating_add(1)));
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn host_protocol_stays_in_forge() -> io::Result<()> {
        let mut violations = Vec::new();
        for entry in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))? {
            let src = entry?.path().join("src");
            if src.is_dir() {
                scan(&src, &mut violations)?;
            }
        }
        if !violations.is_empty() {
            return Err(io::Error::other(format!(
                "move host details into forge: {violations:?}"
            )));
        }
        Ok(())
    }
}
