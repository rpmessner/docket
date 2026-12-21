#![cfg(test)]

#[path = "../../../test-support/executable.rs"]
mod shared;

pub(super) fn install(path: &std::path::Path, script: &str, mode: u32) {
    if path.ends_with("hc") {
        let body = script.strip_prefix("#!/bin/sh\n").expect("hc shell script");
        shared::install_hc(path, body, mode);
    } else {
        shared::install(path, script, mode);
    }
}
