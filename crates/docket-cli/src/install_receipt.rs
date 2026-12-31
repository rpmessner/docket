//! Local install revision used by the CLI and window. The checked installer
//! records it after installation; the coordinator can also confirm a relaunch.
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::Path,
};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    version: u8,
    generation: u64,
    source_sha: String,
}

fn full_sha(sha: &str) -> bool {
    sha.len() == 40
        && sha != "0000000000000000000000000000000000000000"
        && sha
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn read(path: &Path) -> io::Result<Option<Receipt>> {
    match path.symlink_metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
        Ok(meta) if !meta.is_file() => {
            return Err(io::Error::other("expected a regular install receipt"));
        }
        Ok(_) => {}
    }
    let bytes = fs::read(path)?;
    let receipt: Receipt = serde_json::from_slice(&bytes).map_err(io::Error::other)?;
    if receipt.version != 1 || receipt.generation == 0 || !full_sha(&receipt.source_sha) {
        return Err(io::Error::other("invalid or unsupported install receipt"));
    }
    Ok(Some(receipt))
}

pub(super) fn check_source_sha(sha: &str) -> io::Result<()> {
    if !full_sha(sha) || Some(sha) != docket_wire::SOURCE_SHA {
        return Err(super::usage(
            "installed CLI does not match the full integration SHA",
        ));
    }
    Ok(())
}

fn publication_lock(dir: &Path) -> io::Result<File> {
    fs::create_dir_all(dir)?;
    // Lock a stable sibling: the receipt inode changes at every publication.
    File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join("install-receipt.lock"))
}

pub(super) fn publish_relaunch(
    dir: &Path,
    sha: &str,
    confirm: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    check_source_sha(sha)?;
    let lock = publication_lock(dir)?;
    lock.try_lock().map_err(io::Error::from)?;
    confirm()?;
    record_verified(dir, &dir.join("install-receipt.json"), sha).map(drop)
}

pub(super) fn record_install(sha: &str) -> io::Result<()> {
    // SHA-256 Git checkouts can install, but the revision protocol uses SHA-1 IDs.
    if !full_sha(sha) {
        return Ok(());
    }
    let result = docket_platform::data_dir().and_then(|dir| {
        let lock = publication_lock(&dir)?;
        lock.lock()?;
        record_verified(&dir, &dir.join("install-receipt.json"), sha).map(drop)
    });
    if let Err(error) = result {
        writeln!(
            io::stderr().lock(),
            "Warning: Docket installed, but could not record its revision: {error}"
        )?;
    }
    Ok(())
}

fn record_verified(dir: &Path, path: &Path, sha: &str) -> io::Result<Receipt> {
    let generation = match read(path)? {
        Some(previous) if previous.source_sha == sha => return Ok(previous),
        Some(previous) => previous
            .generation
            .checked_add(1)
            .ok_or_else(|| io::Error::other("install generation exhausted"))?,
        None => 1,
    };
    let receipt = Receipt {
        version: 1,
        generation,
        source_sha: sha.to_owned(),
    };
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer(&mut temp, &receipt).map_err(io::Error::other)?;
    temp.as_file().sync_all()?;
    temp.persist(path).map_err(|e| e.error)?;
    File::open(dir)?.sync_all()?;
    Ok(receipt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retries_are_idempotent_but_rollback_is_a_new_generation() {
        let dir = tempfile::tempdir().expect("data dir");
        let path = dir.path().join("receipt");
        let first = "a".repeat(40);
        let second = "b".repeat(40);
        for (sha, expected) in [(&first, 1), (&second, 2), (&second, 2), (&first, 3)] {
            record_verified(dir.path(), &path, sha).expect("publish");
            let saved = read(&path).expect("read").expect("receipt");
            assert_eq!(saved.generation, expected);
            assert_eq!(&saved.source_sha, sha);
        }
    }

    #[test]
    fn invalid_receipt_never_restarts_the_counter() {
        let dir = tempfile::tempdir().expect("data dir");
        let path = dir.path().join("receipt");
        for invalid in [
            "{",
            r#"{"version":2,"generation":1,"source_sha":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}"#,
            r#"{"version":1,"generation":0,"source_sha":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}"#,
            r#"{"version":1,"generation":1,"source_sha":"abc"}"#,
        ] {
            File::create(&path)
                .and_then(|mut file| file.write_all(invalid.as_bytes()))
                .expect("fixture");
            assert!(record_verified(dir.path(), &path, &"b".repeat(40)).is_err());
            assert_eq!(fs::read_to_string(&path).expect("unchanged"), invalid);
        }
    }

    #[test]
    fn generation_cannot_wrap() {
        let dir = tempfile::tempdir().expect("data dir");
        let path = dir.path().join("receipt");
        let last = Receipt {
            version: 1,
            generation: u64::MAX,
            source_sha: "a".repeat(40),
        };
        serde_json::to_writer(File::create_new(&path).expect("create"), &last).expect("fixture");
        assert!(record_verified(dir.path(), &path, &"b".repeat(40)).is_err());
        assert_eq!(
            read(&path).expect("read").expect("receipt").generation,
            u64::MAX
        );
    }
}
