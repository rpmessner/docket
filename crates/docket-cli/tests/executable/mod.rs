#![cfg(test)]

#[path = "../../../test-support/executable.rs"]
mod shared;

pub(super) fn install(path: &std::path::Path, script: &str, mode: u32) {
    if path.ends_with("hc") {
        // macOS probes the core before sending any of the recorded operations.
        let body = script.strip_prefix("#!/bin/sh\n").expect("hc shell script");
        let client = format!(
            "if [ \"$*\" = 'server status --json' ]; then echo '{{\"pid\":123}}'; exit 0; fi\n{body}"
        );
        shared::install_hc(path, &client, mode);
    } else {
        shared::install(path, script, mode);
    }
}
