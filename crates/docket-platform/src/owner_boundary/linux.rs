use super::Reason;
use nix::sys::socket::{getsockopt, sockopt::PeerCredentials};
use rustix::{
    net::{self, AddressFamily, SocketAddrUnix, SocketFlags, SocketType},
    process, termios,
};
use std::{
    env,
    fs::{self, Metadata},
    io::{self, BufRead, BufReader, Read, Write},
    os::unix::{
        fs::{FileTypeExt, MetadataExt},
        net::UnixStream,
    },
    path::{Component, Path, PathBuf},
    time::Duration,
};

const HOME: &str = "/var/lib/docket-phone/owner";
const BIN: &str = "/opt/docket-phone/bin";

pub(super) fn verify(checkout: &Path, common_dir: &Path) -> Result<(), Reason> {
    let home = Path::new(HOME);
    let uid = process::getuid().as_raw();
    if uid == 0 || process::geteuid().as_raw() != uid {
        return Err(Reason::NoPrivateOwnerAccount);
    }
    let parent = home.parent().ok_or(Reason::NoPrivateOwnerAccount)?;
    directories_from_root(parent, 0).ok_or(Reason::NoPrivateOwnerAccount)?;
    let home_meta = fs::symlink_metadata(home).map_err(|_error| Reason::NoPrivateOwnerAccount)?;
    if !home_meta.is_dir() || home_meta.uid() != uid || home_meta.mode() & 0o7777 != 0o700 {
        return Err(Reason::NoPrivateOwnerAccount);
    }

    let projects = home.join("projects");
    for path in [checkout, common_dir] {
        if !path
            .strip_prefix(&projects)
            .is_ok_and(|rel| !rel.as_os_str().is_empty())
        {
            return Err(Reason::UnprotectedCheckout);
        }
        directories_below(home, path, uid).ok_or(Reason::UnprotectedCheckout)?;
    }

    protected_directory(&common_dir.join("docket"), uid).ok_or(Reason::UnprotectedCheckout)?;

    let bin = Path::new(BIN);
    directories_from_root(bin, 0).ok_or(Reason::UntrustedInstallation)?;
    let docket = installed(&bin.join("docket")).ok_or(Reason::UntrustedInstallation)?;
    let herdr = installed(&bin.join("herdr-core")).ok_or(Reason::UntrustedInstallation)?;
    if !fs::read_link("/proc/self")
        .is_ok_and(|pid| pid == Path::new(&process::getpid().as_raw_pid().to_string()))
        || !same_inode_at(&docket, Path::new("/proc/self/exe"))
    {
        return Err(Reason::UntrustedInstallation);
    }

    let parent = process::getppid().ok_or(Reason::NotOwnerTerminal)?;
    if !same_user_program(parent, uid, &herdr)
        || !termios::tcgetpgrp(io::stdin()).is_ok_and(|group| group == process::getpgrp())
    {
        return Err(Reason::NotOwnerTerminal);
    }

    let socket = home.join("run/herdr-core/phone.sock");
    let socket_dir = socket.parent().ok_or(Reason::OwnerCoreUnavailable)?;
    directories_below(home, socket_dir, uid).ok_or(Reason::OwnerCoreUnavailable)?;
    let endpoint = fs::symlink_metadata(&socket).map_err(|_error| Reason::OwnerCoreUnavailable)?;
    if !endpoint.file_type().is_socket() || endpoint.uid() != uid {
        return Err(Reason::OwnerCoreUnavailable);
    }
    let stream = net::socket_with(
        AddressFamily::UNIX,
        SocketType::STREAM,
        SocketFlags::CLOEXEC | SocketFlags::NONBLOCK,
        None,
    )
    .map_err(|_error| Reason::OwnerCoreUnavailable)?;
    let address = SocketAddrUnix::new(&socket).map_err(|_error| Reason::OwnerCoreUnavailable)?;
    net::connect(&stream, &address).map_err(|_error| Reason::OwnerCoreUnavailable)?;
    let peer =
        getsockopt(&stream, PeerCredentials).map_err(|_error| Reason::OwnerCoreUnavailable)?;
    // Linux can report PID 0 when the peer is outside our PID namespace.
    let peer_pid = process::Pid::from_raw(peer.pid()).ok_or(Reason::OwnerCoreUnavailable)?;
    if peer.uid() != uid || !same_user_program(peer_pid, uid, &herdr) {
        return Err(Reason::OwnerCoreUnavailable);
    }
    if !registered_here(UnixStream::from(stream)).is_ok_and(|registered| registered) {
        return Err(Reason::NotOwnerTerminal);
    }
    Ok(())
}

#[derive(serde::Serialize)]
struct GetTerminal<'a> {
    jsonrpc: &'static str,
    id: u8,
    method: &'static str,
    params: TerminalSelector<'a>,
}

#[derive(serde::Serialize)]
struct TerminalSelector<'a> {
    terminal: &'a str,
}

#[derive(serde::Deserialize)]
struct TerminalReply {
    id: u8,
    result: TerminalFacts,
}

#[derive(serde::Deserialize)]
struct TerminalFacts {
    state: String,
    pid: i32,
}

// The environment supplies only a local lookup key. The verified core must
// identify the calling process as the live terminal's root program.
fn registered_here(mut stream: UnixStream) -> io::Result<bool> {
    let Ok(terminal) = env::var("HC_TERMINAL_ID") else {
        return Ok(false);
    };
    if !terminal.starts_with('t')
        || terminal.len() > 32
        || !terminal.bytes().all(|byte| byte.is_ascii_alphanumeric())
    {
        return Ok(false);
    }
    let timeout = Some(Duration::from_millis(250));
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(timeout)?;
    stream.set_write_timeout(timeout)?;
    serde_json::to_writer(
        &mut stream,
        &GetTerminal {
            jsonrpc: "2.0",
            id: 1,
            method: "terminal.get",
            params: TerminalSelector {
                terminal: &terminal,
            },
        },
    )?;
    stream.write_all(b"\n")?;
    let mut reply = Vec::new();
    BufReader::new(stream)
        .take(64 * 1024)
        .read_until(b'\n', &mut reply)?;
    let response: TerminalReply = serde_json::from_slice(&reply)?;
    Ok(reply.ends_with(b"\n")
        && response.id == 1
        && response.result.state == "live"
        && response.result.pid == process::getpid().as_raw_pid())
}

fn installed(path: &Path) -> Option<Metadata> {
    let Ok(entry) = fs::symlink_metadata(path) else {
        return None;
    };
    (entry.is_file() && entry.uid() == 0 && entry.mode() & 0o7022 == 0).then_some(entry)
}

fn same_user_program(pid: process::Pid, uid: u32, expected: &Metadata) -> bool {
    let proc_dir = Path::new("/proc").join(pid.as_raw_pid().to_string());
    fs::symlink_metadata(&proc_dir).is_ok_and(|entry| entry.uid() == uid)
        && same_inode_at(expected, &proc_dir.join("exe"))
}

fn same_inode_at(expected: &Metadata, path: &Path) -> bool {
    fs::metadata(path)
        .is_ok_and(|actual| actual.dev() == expected.dev() && actual.ino() == expected.ino())
}

fn directories_from_root(path: &Path, uid: u32) -> Option<()> {
    let root = Path::new("/");
    protected_directory(root, uid)?;
    directories_below(root, path, uid)
}

fn directories_below(root: &Path, path: &Path, uid: u32) -> Option<()> {
    let Ok(relative) = path.strip_prefix(root) else {
        return None;
    };
    let mut current = PathBuf::from(root);
    for component in relative.components() {
        let Component::Normal(name) = component else {
            return None;
        };
        current.push(name);
        protected_directory(&current, uid)?;
    }
    Some(())
}

fn protected_directory(path: &Path, uid: u32) -> Option<()> {
    fs::symlink_metadata(path)
        .is_ok_and(|entry| entry.is_dir() && entry.uid() == uid && entry.mode() & 0o0022 == 0)
        .then_some(())
}
