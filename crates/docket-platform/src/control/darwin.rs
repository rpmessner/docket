use std::{
    fs, io,
    os::unix::fs::{DirBuilderExt, MetadataExt},
    path::{Path, PathBuf},
};

fn query(tool: &str, argument: &str) -> io::Result<Vec<u8>> {
    let output = std::process::Command::new(tool).arg(argument).output()?;
    if !output.status.success() || output.stdout.len() <= 1 || !output.stdout.ends_with(b"\n") {
        return Err(io::Error::other(format!(
            "cannot resolve runtime directory: {tool} {argument} failed"
        )));
    }
    let mut bytes = output.stdout;
    bytes.pop();
    Ok(bytes)
}

fn runtime_root(override_dir: Option<PathBuf>) -> io::Result<PathBuf> {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt};
    if let Some(path) = override_dir {
        return Ok(path);
    }
    let bytes = query("/usr/bin/getconf", "DARWIN_USER_TEMP_DIR")?;
    Ok(PathBuf::from(OsString::from_vec(bytes)))
}

pub(super) fn runtime(override_dir: Option<PathBuf>) -> io::Result<PathBuf> {
    let root = runtime_root(override_dir)?;
    let uid = String::from_utf8(query("/usr/bin/id", "-u")?).map_err(io::Error::other)?;
    private_dir(&root, uid.parse().map_err(io::Error::other)?)
}

// Darwin's sockaddr_un.sun_path has 104 bytes including the terminator.
fn private_dir(root: &Path, uid: u32) -> io::Result<PathBuf> {
    use std::path::Component;
    if !root.is_absolute() || root.components().any(|c| c == Component::ParentDir) {
        return Err(io::Error::other(
            "expected absolute runtime directory without ..",
        ));
    }
    let root = root.components().collect::<PathBuf>();
    let dir = root.join("docket");
    if dir.join("4294967295.sock").as_os_str().len() >= 104 {
        return Err(io::Error::other(
            "runtime directory too long for a macOS control socket",
        ));
    }
    // Check from the top down so another user cannot swap a checked child.
    let mut ancestors = root.ancestors().skip(1).collect::<Vec<_>>();
    while let Some(parent) = ancestors.pop() {
        let meta = parent.symlink_metadata()?;
        // Darwin exposes these system aliases to getconf and shell clients.
        if meta.is_symlink()
            && meta.uid() == 0
            && (parent == Path::new("/var") || parent == Path::new("/tmp"))
        {
            continue;
        }
        if !meta.is_dir()
            || (meta.uid() != 0 && meta.uid() != uid)
            || (meta.mode() & 0o022 != 0 && meta.mode() & 0o1000 == 0)
        {
            return Err(io::Error::other(format!(
                "runtime ancestor is not a trusted directory: {}",
                parent.display()
            )));
        }
    }
    let root = root.as_path();
    for path in [root, &dir] {
        match fs::DirBuilder::new().mode(0o700).create(path) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            result => result?,
        }
        let meta = path.symlink_metadata()?;
        if !meta.is_dir() || meta.uid() != uid || meta.mode() & 0o7777 != 0o700 {
            return Err(io::Error::other(format!(
                "{} must be a private directory owned by the current user (0700)",
                path.display()
            )));
        }
    }
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    #[cfg(target_os = "macos")]
    #[test]
    fn darwin_fallback_hosts_a_private_socket_without_a_shell() {
        let root = runtime_root(None).unwrap();
        assert!(root.is_absolute());
        assert_eq!(root.metadata().unwrap().mode() & 0o7777, 0o700);
        // Exercise the actual ancestors and socket length without using a live endpoint.
        let temp = tempfile::Builder::new()
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in(&root)
            .unwrap();
        let path = runtime(Some(temp.path().to_owned()))
            .unwrap()
            .join("4294967295.sock");
        let _listener = std::os::unix::net::UnixListener::bind(path).unwrap();
        assert_eq!(runtime_root(None).unwrap(), root);
    }

    #[test]
    fn refuse_unsafe_paths_before_creating_anything() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let uid = root.metadata().unwrap().uid();
        fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
        let link = root.join("link");
        symlink(&root, &link).unwrap();
        for path in [
            link.clone(),
            link.join("run"),
            root.join("a".repeat(104)),
            root.join("../run"),
        ] {
            assert!(private_dir(&path, uid).is_err(), "{}", path.display());
            assert!(!root.join("run").exists());
        }
    }

    #[test]
    fn only_private_owned_directories_can_host_control() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let uid = root.metadata().unwrap().uid();
        fs::set_permissions(&root, fs::Permissions::from_mode(0o777)).unwrap();
        assert!(private_dir(&root, uid).is_err());
        fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
        assert!(private_dir(&root, uid.wrapping_add(1)).is_err());
        let dir = root.join("docket");
        symlink(&root, &dir).unwrap();
        assert!(private_dir(&root, uid).is_err());
        fs::remove_file(&dir).unwrap();
        assert_eq!(runtime(Some(root.clone())).unwrap(), dir);
        assert!(runtime(Some(PathBuf::from("relative"))).is_err());
        assert_eq!(dir.metadata().unwrap().mode() & 0o7777, 0o700);
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(private_dir(&root, uid).is_err());
    }
}
