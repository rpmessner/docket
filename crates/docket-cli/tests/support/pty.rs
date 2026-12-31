use rustix::{
    event::{PollFd, PollFlags, Timespec, poll},
    fs::{Mode, OFlags, open},
    io::{Errno, FdFlags, fcntl_setfd},
    pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt},
    termios::{Winsize, tcsetwinsize},
};
use std::{
    fs::File,
    io::Read,
    time::{Duration, Instant},
};

pub(super) fn open_pair(cols: u16, rows: u16) -> (File, File) {
    #[cfg(target_os = "linux")]
    let flags = OpenptFlags::CLOEXEC;
    #[cfg(not(target_os = "linux"))]
    let flags = OpenptFlags::empty();
    let master = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY | flags).expect("open PTY");
    fcntl_setfd(&master, FdFlags::CLOEXEC).expect("close PTY on exec");
    grantpt(&master).expect("grant PTY");
    unlockpt(&master).expect("unlock PTY");
    let name = ptsname(&master, Vec::new()).expect("PTY name");
    let slave = open(
        name.as_c_str(),
        OFlags::RDWR | OFlags::NOCTTY | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .expect("open PTY slave");
    let master = File::from(master);
    resize(&master, cols, rows);
    (master, File::from(slave))
}

pub(super) fn resize(master: &File, cols: u16, rows: u16) {
    tcsetwinsize(
        master,
        Winsize {
            ws_row: rows,
            ws_col: cols,
            ws_xpixel: 0,
            ws_ypixel: 0,
        },
    )
    .expect("resize PTY");
}

// None means the deadline passed or the slave closed. Retry interrupted polls
// against the same deadline, including on macOS where poll uses milliseconds.
pub(super) fn read(master: &mut File, wait: Duration) -> Option<Vec<u8>> {
    let since = Instant::now();
    loop {
        let timeout =
            Timespec::try_from(wait.saturating_sub(since.elapsed())).expect("poll timeout");
        match poll(&mut [PollFd::new(master, PollFlags::IN)], Some(&timeout)) {
            Ok(0) => return None,
            Ok(_) => {
                let mut bytes = vec![0; 8192];
                match master.read(&mut bytes) {
                    Ok(0) => return None,
                    Ok(count) => {
                        bytes.truncate(count);
                        return Some(bytes);
                    }
                    Err(error) if error.raw_os_error() == Some(Errno::IO.raw_os_error()) => {
                        return None;
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => (),
                    Err(error) => panic!("read PTY: {error}"),
                }
            }
            Err(Errno::INTR) => (),
            Err(error) => panic!("poll PTY: {error}"),
        }
    }
}
