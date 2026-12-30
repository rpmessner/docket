use serde::Serialize;
use sha2::{Digest as _, Sha256};
use std::fmt::Write as _;
use std::io;

pub(crate) fn json(value: &impl Serialize) -> io::Result<String> {
    Ok(sha256_hex(&serde_json::to_vec(value)?))
}

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        let _ignored = write!(out, "{b:02x}");
    }
    out
}
