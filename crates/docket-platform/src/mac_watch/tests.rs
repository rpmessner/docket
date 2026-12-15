//! Exercise the installed platform boundary with the same operations on both hosts.
use crate::Watch;
use std::{
    fs,
    future::poll_fn,
    io::{self, Write},
    path::Path,
    task::Poll,
    time::{Duration, Instant},
};

const SOURCES: [&str; 4] = [
    "repo/tickets",
    "config/docket",
    "data/docket",
    "repo/.git/docket/go",
];

fn write(path: &Path, bytes: &[u8]) {
    fs::File::create(path)
        .expect("fixture")
        .write_all(bytes)
        .expect("write");
}

fn armed(root: &Path) -> Watch {
    let watch = Watch::new().expect("create watch set");
    for source in SOURCES {
        watch.directory(&root.join(source)).expect("arm source");
    }
    watch
}

fn wait(watch: &Watch, timeout: Duration) -> bool {
    async_io::block_on(async {
        let mut changed = std::pin::pin!(watch.changed());
        let mut deadline = std::pin::pin!(async_io::Timer::after(timeout));
        poll_fn(|cx| {
            if let Poll::Ready(result) = changed.as_mut().poll(cx) {
                result.expect("stream failure");
                Poll::Ready(true)
            } else {
                deadline.as_mut().poll(cx).map(|_| false)
            }
        })
        .await
    })
}

#[test]
fn edits_during_read_rename_removal_and_recreation_rearm_each_source() {
    let tmp = tempfile::tempdir().expect("fixture");
    let root = tmp.path();
    for source in SOURCES {
        fs::create_dir_all(root.join(source)).expect("source");
    }
    for source in SOURCES {
        let dir = root.join(source);
        let file = dir.join("record");
        let stage = root.join("staged");
        write(&stage, b"replacement");
        write(&file, b"before");
        let watch = armed(root);
        let old = fs::read(&file).expect("snapshot");
        let start = Instant::now();
        write(&file, b"during");
        assert_eq!(old, b"before");
        assert!(wait(&watch, Duration::from_secs(1)), "edit: {source}");
        // Include the window's batching interval and rearm before rereading.
        async_io::block_on(async_io::Timer::after(Duration::from_millis(40)));
        let replacement = armed(root);
        assert_eq!(fs::read(&file).expect("reread"), b"during");
        let elapsed = start.elapsed();
        writeln!(
            io::stdout().lock(),
            "M6 {source} edit through reread: {elapsed:?}"
        )
        .expect("metric");
        assert!(elapsed < Duration::from_secs(1));
        fs::rename(stage, &file).expect("atomic replace");
        assert!(
            wait(&replacement, Duration::from_secs(1)),
            "rename: {source}"
        );
        let deletion = armed(root);
        assert_eq!(fs::read(&file).expect("replaced"), b"replacement");
        fs::remove_file(file).expect("delete");
        assert!(wait(&deletion, Duration::from_secs(1)), "delete: {source}");
        let removal = armed(root);
        fs::rename(&dir, root.join(format!("old-{}", source.replace('/', "-"))))
            .expect("move root");
        assert!(
            wait(&removal, Duration::from_secs(1)),
            "move root: {source}"
        );
        let missing = armed(root);
        fs::create_dir(&dir).expect("recreate");
        assert!(wait(&missing, Duration::from_secs(1)), "recreate: {source}");
        let recreated = armed(root);
        write(&dir.join("new"), b"new");
        assert!(wait(&recreated, Duration::from_secs(1)), "create: {source}");
    }
}

#[cfg(target_os = "macos")]
fn usage() -> (Duration, u64) {
    let output = std::process::Command::new("/bin/ps")
        .args(["-o", "time=,rss=", "-p", &std::process::id().to_string()])
        .env("LC_ALL", "C")
        .output()
        .expect("ps");
    assert!(output.status.success());
    let line = String::from_utf8(output.stdout).expect("ps output");
    let mut fields = line.split_whitespace();
    let time = fields.next().expect("CPU time");
    let (minutes, seconds) = time.split_once(':').expect("Darwin mm:ss.ss");
    let cpu = Duration::from_secs(minutes.parse::<u64>().expect("minutes").saturating_mul(60))
        .saturating_add(Duration::from_secs_f64(seconds.parse().expect("seconds")));
    (cpu, fields.next().expect("RSS").parse().expect("KiB"))
}

#[cfg(target_os = "macos")]
#[test]
fn idle_cost() {
    // Isolate CPU accounting from the other platform tests.
    if std::env::var_os("DOCKET_M6_SAMPLE").is_none() {
        let status = std::process::Command::new(std::env::current_exe().expect("test binary"))
            .args(["--exact", "mac_watch::tests::idle_cost"])
            .env("DOCKET_M6_SAMPLE", "1")
            .status()
            .expect("isolated test");
        assert!(status.success());
        return;
    }
    let tmp = tempfile::tempdir().expect("fixture");
    for source in SOURCES {
        fs::create_dir_all(tmp.path().join(source)).expect("source");
    }
    let watch = armed(tmp.path());
    let (before, initial) = usage();
    let start = Instant::now();
    // FSEvents can still deliver setup events after registration. Count
    // native wakes for the whole sample; signal_tests gates idle behaviour.
    let mut wakes = 0_u64;
    while let Some(remaining) = Duration::from_secs(60).checked_sub(start.elapsed()) {
        if !wait(&watch, remaining) {
            break;
        }
        wakes = wakes.saturating_add(1);
    }
    let elapsed = start.elapsed();
    let (after, resident) = usage();
    let cpu = after.saturating_sub(before);
    writeln!(
        io::stdout().lock(),
        "M6 idle {elapsed:?}: {wakes} wakes, CPU {cpu:?}, RSS {initial} -> {resident} KiB"
    )
    .expect("metric");
}
