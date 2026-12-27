//! Linux `/proc` inspection for builds blocked on a gate lock or running a gate command.
use std::{collections::BTreeMap, path::PathBuf};

/// Why a live build terminal has an active gate observation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GateKind {
    /// A descendant `flock` (or `gate.lock` waiter) is blocked waiting for a lock.
    BlockedOnLock,
    /// A descendant gate command (or `flock` lock holder) is currently running.
    RunningGate,
}

/// Process holding the gate lock (or the active stuck gate process).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GateHolder {
    pub pid: u32,
    pub command: String,
    pub worktree: Option<PathBuf>,
}

/// Active gate wait or gate command observed under a build terminal's root PID.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GateActivity {
    pub kind: GateKind,
    /// Unix epoch seconds when the wait (for `BlockedOnLock`) or gate run started.
    pub started_at_secs: i64,
    pub holder: GateHolder,
}

/// Inspect local processes under each terminal root PID for blocked gate locks or
/// running gate commands. Returns an empty map on non-Linux hosts or if `/proc`
/// cannot be read.
#[must_use]
pub fn inspect(root_pids: &[u32]) -> BTreeMap<u32, GateActivity> {
    if root_pids.is_empty() {
        return BTreeMap::new();
    }
    #[cfg(target_os = "linux")]
    {
        linux::inspect(root_pids)
    }
    #[cfg(not(target_os = "linux"))]
    {
        BTreeMap::new()
    }
}

#[cfg(any(target_os = "linux", test))]
mod model {
    use super::{GateActivity, GateHolder, GateKind};
    use std::{
        collections::{BTreeMap, BTreeSet},
        path::{Path, PathBuf},
    };

    const MAX_COMMAND_CHARS: usize = 160;

    #[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
    pub(super) struct LockId {
        pub(super) major: u32,
        pub(super) minor: u32,
        pub(super) ino: u64,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub(super) struct LockEntry {
        pub(super) lock: LockId,
        pub(super) pid: u32,
        pub(super) waiting: bool,
    }

    #[derive(Clone, Debug)]
    pub(super) struct ProcInfo {
        pub(super) pid: u32,
        pub(super) parent_pid: u32,
        pub(super) start_ticks: u64,
        pub(super) argv: Vec<String>,
        pub(super) comm: String,
        pub(super) cwd: Option<PathBuf>,
        pub(super) gate_lock_fds: BTreeSet<LockId>,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub(super) enum RepoKind {
        LinkedWorktree,
        MainCheckout,
    }

    pub(super) fn parse_btime(stat_text: &str) -> Option<i64> {
        for line in stat_text.lines() {
            let mut fields = line.split_whitespace();
            if fields.next() == Some("btime") {
                let Ok(value) = fields.next()?.parse() else {
                    return None;
                };
                return Some(value);
            }
        }
        None
    }

    pub(super) fn parse_auxv_clktck(bytes: &[u8]) -> Option<u64> {
        const AT_CLKTCK: usize = 17;
        let word = size_of::<usize>();
        let pair = word.checked_mul(2)?;
        for chunk in bytes.chunks_exact(pair) {
            let Ok(key_bytes) = <[u8; size_of::<usize>()]>::try_from(chunk.get(..word)?) else {
                return None;
            };
            let Ok(val_bytes) = <[u8; size_of::<usize>()]>::try_from(chunk.get(word..pair)?) else {
                return None;
            };
            let key = usize::from_ne_bytes(key_bytes);
            let val = usize::from_ne_bytes(val_bytes);
            if key == 0 {
                break;
            }
            if key == AT_CLKTCK && val > 0 {
                let Ok(ticks) = u64::try_from(val) else {
                    return None;
                };
                return Some(ticks);
            }
        }
        None
    }

    pub(super) fn parse_proc_stat(text: &str) -> Option<(u32, u64)> {
        let rparen = text.rfind(')')?;
        let after = text.get(rparen.checked_add(1)?..)?;
        let mut fields = after.split_whitespace();
        let _state = fields.next()?;
        let Ok(parent_pid) = fields.next()?.parse() else {
            return None;
        };
        // Field 22 (starttime) is index 19 after `)`. We already consumed indices 0 and 1.
        let Ok(start_ticks) = fields.nth(17)?.parse() else {
            return None;
        };
        Some((parent_pid, start_ticks))
    }

    pub(super) fn parse_proc_locks(text: &str) -> Vec<LockEntry> {
        let mut entries = Vec::new();
        for line in text.lines() {
            let mut fields = line.split_whitespace();
            let Some(_ordinal) = fields.next() else {
                continue;
            };
            let Some(next) = fields.next() else {
                continue;
            };
            let (waiting, class) = if next == "->" {
                let Some(class) = fields.next() else {
                    continue;
                };
                (true, class)
            } else {
                (false, next)
            };
            if class != "FLOCK" {
                continue;
            }
            let Some(_mode) = fields.next() else {
                continue;
            };
            let Some(_access) = fields.next() else {
                continue;
            };
            let Ok(pid) = fields.next().unwrap_or_default().parse::<u32>() else {
                continue;
            };
            let Some(dev_ino) = fields.next() else {
                continue;
            };
            let Some(lock) = parse_dev_ino(dev_ino) else {
                continue;
            };
            entries.push(LockEntry { lock, pid, waiting });
        }
        entries
    }

    /// Locks that `/proc/<pid>/fdinfo/<fd>` lists for one open file (`lock:` lines).
    ///
    /// These carry the same `major:minor:inode` the kernel prints in `/proc/locks`. A `stat` of the
    /// fd can disagree with it (a btrfs subvolume reports an anonymous device number there), so the
    /// fd scan matches on these ids as well.
    pub(super) fn parse_fdinfo_locks(text: &str) -> BTreeSet<LockId> {
        text.lines()
            .filter_map(|line| line.strip_prefix("lock:"))
            .flat_map(parse_proc_locks)
            .map(|entry| entry.lock)
            .collect()
    }

    /// Live processes (other than `exclude_pids`) with an open fd on one of the `missing` locks.
    /// `fd_locks` returns every lock id a process's open fds refer to.
    pub(super) fn find_orphan_fd_holders(
        missing: &BTreeSet<LockId>,
        exclude_pids: &BTreeSet<u32>,
        procs: &BTreeMap<u32, ProcInfo>,
        fd_locks: &dyn Fn(u32) -> BTreeSet<LockId>,
    ) -> BTreeMap<LockId, Vec<u32>> {
        let mut out = BTreeMap::<LockId, Vec<u32>>::new();
        if missing.is_empty() {
            return out;
        }
        for &pid in procs.keys() {
            if exclude_pids.contains(&pid) {
                continue;
            }
            for id in fd_locks(pid) {
                if missing.contains(&id) {
                    out.entry(id).or_default().push(pid);
                }
            }
        }
        out
    }

    fn parse_dev_ino(token: &str) -> Option<LockId> {
        let mut parts = token.split(':');
        let Ok(major) = u32::from_str_radix(parts.next()?, 16) else {
            return None;
        };
        let Ok(minor) = u32::from_str_radix(parts.next()?, 16) else {
            return None;
        };
        let Ok(ino) = parts.next()?.parse() else {
            return None;
        };
        if parts.next().is_some() {
            return None;
        }
        Some(LockId { major, minor, ino })
    }

    pub(super) fn parse_cmdline(bytes: &[u8]) -> Vec<String> {
        bytes
            .split(|&b| b == 0)
            .filter(|part| !part.is_empty())
            .map(|part| {
                let mut text = String::new();
                for chunk in part.utf8_chunks() {
                    text.push_str(chunk.valid());
                    if !chunk.invalid().is_empty() {
                        text.push('\u{FFFD}');
                    }
                }
                text
            })
            .collect()
    }

    fn program_name(arg: &str) -> &str {
        Path::new(arg)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(arg)
    }

    pub(super) fn is_flock_argv(argv: &[String]) -> bool {
        argv.first().is_some_and(|arg| program_name(arg) == "flock")
    }

    fn is_shell_name(name: &str) -> bool {
        matches!(name, "sh" | "bash" | "zsh" | "dash" | "env")
    }

    fn is_python_name(name: &str) -> bool {
        name == "python"
            || name == "python3"
            || name
                .strip_prefix("python3.")
                .is_some_and(|tail| !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit()))
    }

    fn is_gate_script(arg: &str) -> bool {
        arg == "scripts/gate.sh" || arg.ends_with("/scripts/gate.sh")
    }

    fn is_closeout_script(arg: &str) -> bool {
        arg == "closeout.py" || arg.ends_with("/closeout.py")
    }

    pub(super) fn is_gate_command_argv(argv: &[String]) -> bool {
        let Some(first) = argv.first() else {
            return false;
        };
        let prog = program_name(first);
        if is_gate_script(first) {
            return true;
        }
        if is_shell_name(prog) && argv.iter().skip(1).any(|arg| is_gate_script(arg)) {
            return true;
        }
        if is_closeout_script(first) && argv.get(1).is_some_and(|arg| arg == "gate") {
            return true;
        }
        if is_python_name(prog) {
            for pair in argv.windows(2) {
                if let [script, sub] = pair
                    && is_closeout_script(script)
                    && sub == "gate"
                {
                    return true;
                }
            }
        }
        false
    }

    pub(super) fn format_command(argv: &[String], comm: &str) -> String {
        let raw = if argv.is_empty() {
            comm.trim().to_owned()
        } else {
            let mut out = String::new();
            for arg in argv {
                for word in arg.split_whitespace() {
                    if !out.is_empty() {
                        out.push(' ');
                    }
                    out.push_str(word);
                }
            }
            if out.is_empty() {
                comm.trim().to_owned()
            } else {
                out
            }
        };
        let mut clean = String::new();
        let mut count = 0_usize;
        for ch in raw.chars() {
            let mapped = if ch.is_control() { ' ' } else { ch };
            if count >= MAX_COMMAND_CHARS {
                clean.push_str("...");
                break;
            }
            clean.push(mapped);
            count = count.saturating_add(1);
        }
        clean
    }

    pub(super) fn start_secs(btime: i64, clk_tck: u64, start_ticks: u64) -> i64 {
        let secs = start_ticks.checked_div(clk_tck.max(1)).unwrap_or(0);
        let offset = i64::try_from(secs).unwrap_or(i64::MAX);
        btime.saturating_add(offset)
    }

    #[cfg(target_os = "linux")]
    pub(super) fn classify_git_root(dir: &Path) -> Option<(PathBuf, RepoKind)> {
        let mut cur = Some(dir);
        while let Some(path) = cur {
            let git = path.join(".git");
            if let Ok(meta) = std::fs::symlink_metadata(&git) {
                if meta.is_file() {
                    return Some((path.to_path_buf(), RepoKind::LinkedWorktree));
                }
                if meta.is_dir() {
                    return Some((path.to_path_buf(), RepoKind::MainCheckout));
                }
            }
            cur = path.parent();
        }
        None
    }

    pub(super) fn resolve_worktree(
        cwds: &[&Path],
        classify: &dyn Fn(&Path) -> Option<(PathBuf, RepoKind)>,
    ) -> Option<PathBuf> {
        let mut main_repo = None;
        for cwd in cwds {
            if let Some((root, kind)) = classify(cwd) {
                match kind {
                    RepoKind::LinkedWorktree => return Some(root),
                    RepoKind::MainCheckout => {
                        if main_repo.is_none() {
                            main_repo = Some(root);
                        }
                    }
                }
            }
        }
        main_repo.or_else(|| cwds.first().map(|p| (*p).to_path_buf()))
    }

    fn children_map(procs: &BTreeMap<u32, ProcInfo>) -> BTreeMap<u32, Vec<u32>> {
        let mut map = BTreeMap::<u32, Vec<u32>>::new();
        for proc in procs.values() {
            if proc.parent_pid != 0 && proc.parent_pid != proc.pid {
                map.entry(proc.parent_pid).or_default().push(proc.pid);
            }
        }
        map
    }

    fn collect_subtree(
        root: u32,
        procs: &BTreeMap<u32, ProcInfo>,
        children: &BTreeMap<u32, Vec<u32>>,
    ) -> Vec<u32> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        let mut stack = vec![root];
        while let Some(pid) = stack.pop() {
            if !seen.insert(pid) || !procs.contains_key(&pid) {
                continue;
            }
            out.push(pid);
            if let Some(kids) = children.get(&pid) {
                stack.extend(kids.iter().copied());
            }
        }
        out
    }

    fn oldest_leaf(
        root: u32,
        procs: &BTreeMap<u32, ProcInfo>,
        children: &BTreeMap<u32, Vec<u32>>,
    ) -> Option<u32> {
        let mut best: Option<(u64, usize, u32)> = None;
        let mut seen = BTreeSet::new();
        let mut stack = vec![(root, 0_usize)];
        while let Some((pid, depth)) = stack.pop() {
            if !seen.insert(pid) {
                continue;
            }
            let Some(info) = procs.get(&pid) else {
                continue;
            };
            let live_kids: Vec<u32> = children
                .get(&pid)
                .into_iter()
                .flatten()
                .copied()
                .filter(|kid| procs.contains_key(kid) && !seen.contains(kid))
                .collect();
            if live_kids.is_empty() {
                let candidate = (info.start_ticks, usize::MAX.saturating_sub(depth), pid);
                if best.is_none_or(|cur| candidate < cur) {
                    best = Some(candidate);
                }
            } else {
                let next_depth = depth.saturating_add(1);
                for kid in live_kids {
                    stack.push((kid, next_depth));
                }
            }
        }
        best.map(|(_, _, pid)| pid)
    }

    fn holder_from_pid(
        holder_pid: u32,
        procs: &BTreeMap<u32, ProcInfo>,
        children: &BTreeMap<u32, Vec<u32>>,
        classify: &dyn Fn(&Path) -> Option<(PathBuf, RepoKind)>,
    ) -> GateHolder {
        let Some(leaf_pid) = oldest_leaf(holder_pid, procs, children) else {
            return GateHolder {
                pid: holder_pid,
                command: String::new(),
                worktree: None,
            };
        };
        let Some(leaf) = procs.get(&leaf_pid) else {
            return GateHolder {
                pid: holder_pid,
                command: String::new(),
                worktree: None,
            };
        };
        // Collect cwds walking from leaf up to holder_pid (inclusive).
        let mut cwds = Vec::new();
        let mut cur = Some(leaf_pid);
        let mut guard = BTreeSet::new();
        while let Some(pid) = cur {
            if !guard.insert(pid) {
                break;
            }
            let Some(info) = procs.get(&pid) else {
                break;
            };
            if let Some(cwd) = info.cwd.as_deref() {
                cwds.push(cwd);
            }
            if pid == holder_pid {
                break;
            }
            cur = (info.parent_pid != 0).then_some(info.parent_pid);
        }
        GateHolder {
            pid: leaf.pid,
            command: format_command(&leaf.argv, &leaf.comm),
            worktree: resolve_worktree(&cwds, classify),
        }
    }

    struct LockIndex {
        holders_by_lock: BTreeMap<LockId, Vec<u32>>,
        waiters_by_pid: BTreeMap<u32, Vec<LockId>>,
        holders_by_pid: BTreeMap<u32, Vec<LockId>>,
    }

    impl LockIndex {
        fn build(locks: &[LockEntry]) -> Self {
            let mut holders_by_lock = BTreeMap::<LockId, Vec<u32>>::new();
            let mut waiters_by_pid = BTreeMap::<u32, Vec<LockId>>::new();
            let mut holders_by_pid = BTreeMap::<u32, Vec<LockId>>::new();
            for entry in locks {
                if entry.waiting {
                    waiters_by_pid
                        .entry(entry.pid)
                        .or_default()
                        .push(entry.lock);
                } else {
                    holders_by_lock
                        .entry(entry.lock)
                        .or_default()
                        .push(entry.pid);
                    holders_by_pid
                        .entry(entry.pid)
                        .or_default()
                        .push(entry.lock);
                }
            }
            Self {
                holders_by_lock,
                waiters_by_pid,
                holders_by_pid,
            }
        }
    }

    struct Context<'a> {
        btime: i64,
        clk_tck: u64,
        procs: &'a BTreeMap<u32, ProcInfo>,
        children: BTreeMap<u32, Vec<u32>>,
        locks: LockIndex,
        orphan_fd_holders: &'a BTreeMap<LockId, Vec<u32>>,
        classify: &'a dyn Fn(&Path) -> Option<(PathBuf, RepoKind)>,
    }

    impl Context<'_> {
        fn resolve_lock_holder(&self, lock: LockId) -> GateHolder {
            let holder_pids = self
                .locks
                .holders_by_lock
                .get(&lock)
                .map_or(&[][..], Vec::as_slice);
            let live_holder = holder_pids
                .iter()
                .copied()
                .find(|hp| self.procs.contains_key(hp))
                .or_else(|| {
                    self.orphan_fd_holders
                        .get(&lock)
                        .and_then(|pids| pids.iter().copied().find(|p| self.procs.contains_key(p)))
                });
            if let Some(hp) = live_holder {
                holder_from_pid(hp, self.procs, &self.children, self.classify)
            } else if let Some(&raw_pid) = holder_pids.first() {
                GateHolder {
                    pid: raw_pid,
                    command: String::new(),
                    worktree: None,
                }
            } else {
                GateHolder {
                    pid: 0,
                    command: String::new(),
                    worktree: None,
                }
            }
        }

        fn analyze_subtree(&self, root_pid: u32) -> Option<GateActivity> {
            let subtree = collect_subtree(root_pid, self.procs, &self.children);
            if subtree.is_empty() {
                return None;
            }
            let mut best: Option<GateActivity> = None;
            let mut consider = |candidate: GateActivity| {
                let replace = match &best {
                    None => true,
                    Some(cur) => {
                        candidate.started_at_secs < cur.started_at_secs
                            || (candidate.started_at_secs == cur.started_at_secs
                                && candidate.kind == GateKind::BlockedOnLock
                                && cur.kind != GateKind::BlockedOnLock)
                    }
                };
                if replace {
                    best = Some(candidate);
                }
            };

            let mut flock_pids = BTreeSet::new();
            for &pid in &subtree {
                let Some(info) = self.procs.get(&pid) else {
                    continue;
                };
                if let Some(waiting_locks) = self.locks.waiters_by_pid.get(&pid) {
                    let is_flock = is_flock_argv(&info.argv);
                    for &lock in waiting_locks {
                        if is_flock || info.gate_lock_fds.contains(&lock) {
                            flock_pids.insert(pid);
                            consider(GateActivity {
                                kind: GateKind::BlockedOnLock,
                                started_at_secs: start_secs(
                                    self.btime,
                                    self.clk_tck,
                                    info.start_ticks,
                                ),
                                holder: self.resolve_lock_holder(lock),
                            });
                        }
                    }
                }
                if let Some(held_locks) = self.locks.holders_by_pid.get(&pid) {
                    let is_flock = is_flock_argv(&info.argv);
                    if is_flock
                        || held_locks
                            .iter()
                            .any(|lock| info.gate_lock_fds.contains(lock))
                    {
                        flock_pids.insert(pid);
                        // When `flock` acquires the lock it forks its direct child immediately,
                        // so the child's start time measures actual run time rather than queue wait.
                        let start_ticks = if is_flock {
                            self.children
                                .get(&pid)
                                .into_iter()
                                .flatten()
                                .filter_map(|kid| self.procs.get(kid).map(|k| k.start_ticks))
                                .min()
                                .unwrap_or(info.start_ticks)
                        } else {
                            info.start_ticks
                        };
                        consider(GateActivity {
                            kind: GateKind::RunningGate,
                            started_at_secs: start_secs(self.btime, self.clk_tck, start_ticks),
                            holder: holder_from_pid(pid, self.procs, &self.children, self.classify),
                        });
                    }
                }
            }

            for &pid in &subtree {
                let Some(info) = self.procs.get(&pid) else {
                    continue;
                };
                if is_gate_command_argv(&info.argv)
                    && !has_ancestor_in(pid, root_pid, self.procs, &flock_pids)
                {
                    consider(GateActivity {
                        kind: GateKind::RunningGate,
                        started_at_secs: start_secs(self.btime, self.clk_tck, info.start_ticks),
                        holder: holder_from_pid(pid, self.procs, &self.children, self.classify),
                    });
                }
            }
            best
        }
    }

    pub(super) fn analyze(
        root_pids: &[u32],
        btime: i64,
        clk_tck: u64,
        procs: &BTreeMap<u32, ProcInfo>,
        locks: &[LockEntry],
        orphan_fd_holders: &BTreeMap<LockId, Vec<u32>>,
        classify: &dyn Fn(&Path) -> Option<(PathBuf, RepoKind)>,
    ) -> BTreeMap<u32, GateActivity> {
        let ctx = Context {
            btime,
            clk_tck,
            procs,
            children: children_map(procs),
            locks: LockIndex::build(locks),
            orphan_fd_holders,
            classify,
        };
        let mut results = BTreeMap::new();
        for &root_pid in root_pids {
            if let Some(activity) = ctx.analyze_subtree(root_pid) {
                results.insert(root_pid, activity);
            }
        }
        results
    }

    fn has_ancestor_in(
        pid: u32,
        stop: u32,
        procs: &BTreeMap<u32, ProcInfo>,
        targets: &BTreeSet<u32>,
    ) -> bool {
        let mut cur = pid;
        let mut seen = BTreeSet::new();
        while seen.insert(cur) {
            if targets.contains(&cur) {
                return true;
            }
            if cur == stop {
                break;
            }
            let Some(info) = procs.get(&cur) else {
                break;
            };
            if info.parent_pid == 0 {
                break;
            }
            cur = info.parent_pid;
        }
        false
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::{
        GateActivity,
        model::{
            LockEntry, LockId, ProcInfo, analyze, classify_git_root, find_orphan_fd_holders,
            parse_auxv_clktck, parse_btime, parse_cmdline, parse_fdinfo_locks, parse_proc_locks,
            parse_proc_stat,
        },
    };
    use std::{
        collections::{BTreeMap, BTreeSet},
        fs,
        os::linux::fs::MetadataExt,
        path::Path,
    };

    fn dev_major(dev: u64) -> u32 {
        let low = (dev >> 8) & 0xfff;
        let high = (dev >> 32) & !0xfff;
        u32::try_from(low | high).unwrap_or(0)
    }

    fn dev_minor(dev: u64) -> u32 {
        let low = dev & 0xff;
        let high = (dev >> 12) & !0xff;
        u32::try_from(low | high).unwrap_or(0)
    }

    fn lock_id_from_meta(meta: &fs::Metadata) -> LockId {
        LockId {
            major: dev_major(meta.st_dev()),
            minor: dev_minor(meta.st_dev()),
            ino: meta.st_ino(),
        }
    }

    /// Lock ids for one open fd: the file's own `stat` id, plus every lock `fdinfo` lists for it.
    /// `/proc/locks` prints the superblock's device, which `stat` doesn't always report (btrfs).
    fn fd_lock_ids(pid: u32, fd: &std::ffi::OsStr) -> BTreeSet<LockId> {
        let mut out = BTreeSet::new();
        if let Ok(meta) = fs::metadata(Path::new(&format!("/proc/{pid}/fd")).join(fd)) {
            out.insert(lock_id_from_meta(&meta));
        }
        if let Ok(info) = fs::read_to_string(Path::new(&format!("/proc/{pid}/fdinfo")).join(fd)) {
            out.extend(parse_fdinfo_locks(&info));
        }
        out
    }

    fn read_gate_lock_fds(pid: u32) -> BTreeSet<LockId> {
        let mut out = BTreeSet::new();
        let Ok(entries) = fs::read_dir(format!("/proc/{pid}/fd")) else {
            return out;
        };
        for entry in entries.flatten() {
            let Ok(target) = fs::read_link(entry.path()) else {
                continue;
            };
            if target.file_name().and_then(|n| n.to_str()) != Some("gate.lock") {
                continue;
            }
            out.extend(fd_lock_ids(pid, &entry.file_name()));
        }
        out
    }

    fn read_all_fd_lock_ids(pid: u32) -> BTreeSet<LockId> {
        let mut out = BTreeSet::new();
        let Ok(entries) = fs::read_dir(format!("/proc/{pid}/fd")) else {
            return out;
        };
        for entry in entries.flatten() {
            out.extend(fd_lock_ids(pid, &entry.file_name()));
        }
        out
    }

    pub(super) fn inspect(root_pids: &[u32]) -> BTreeMap<u32, GateActivity> {
        let Ok(stat_text) = fs::read_to_string("/proc/stat") else {
            return BTreeMap::new();
        };
        let Some(btime) = parse_btime(&stat_text) else {
            return BTreeMap::new();
        };
        let clk_tck = match fs::read("/proc/self/auxv") {
            Ok(bytes) => parse_auxv_clktck(&bytes).unwrap_or(100),
            Err(_unreadable) => 100,
        };
        let locks = match fs::read_to_string("/proc/locks") {
            Ok(text) => parse_proc_locks(&text),
            Err(_unreadable) => Vec::new(),
        };
        let locked_pids: BTreeSet<u32> = locks.iter().map(|entry| entry.pid).collect();

        let Ok(entries) = fs::read_dir("/proc") else {
            return BTreeMap::new();
        };
        let mut procs = BTreeMap::new();
        for entry in entries.flatten() {
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            let Ok(pid) = name.parse::<u32>() else {
                continue;
            };
            let dir = entry.path();
            let Ok(stat) = fs::read_to_string(dir.join("stat")) else {
                continue;
            };
            let Some((parent_pid, start_ticks)) = parse_proc_stat(&stat) else {
                continue;
            };
            let argv = match fs::read(dir.join("cmdline")) {
                Ok(bytes) => parse_cmdline(&bytes),
                Err(_unreadable) => Vec::new(),
            };
            let comm = fs::read_to_string(dir.join("comm")).unwrap_or(String::new());
            let cwd = fs::read_link(dir.join("cwd")).into_iter().next();
            let gate_lock_fds = if locked_pids.contains(&pid) {
                read_gate_lock_fds(pid)
            } else {
                BTreeSet::new()
            };
            procs.insert(
                pid,
                ProcInfo {
                    pid,
                    parent_pid,
                    start_ticks,
                    argv,
                    comm,
                    cwd,
                    gate_lock_fds,
                },
            );
        }

        // Only scan `/proc/*/fd` across all processes if a waited lock's recorded holder
        // PID already exited (for example an orphaned grandchild keeping the fd open).
        let (missing_locks, waiter_pids) = missing_holder_locks(&locks, &procs);
        let orphan_fd_holders =
            find_orphan_fd_holders(&missing_locks, &waiter_pids, &procs, &read_all_fd_lock_ids);

        analyze(
            root_pids,
            btime,
            clk_tck,
            &procs,
            &locks,
            &orphan_fd_holders,
            &|path: &Path| classify_git_root(path),
        )
    }

    fn missing_holder_locks(
        locks: &[LockEntry],
        procs: &BTreeMap<u32, ProcInfo>,
    ) -> (BTreeSet<LockId>, BTreeSet<u32>) {
        let mut waited = BTreeSet::new();
        let mut waiter_pids = BTreeSet::new();
        let mut live_held = BTreeSet::new();
        for entry in locks {
            if entry.waiting {
                waited.insert(entry.lock);
                waiter_pids.insert(entry.pid);
            } else if procs.contains_key(&entry.pid) {
                live_held.insert(entry.lock);
            }
        }
        let missing = waited.difference(&live_held).copied().collect();
        (missing, waiter_pids)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        GateKind, inspect,
        model::{
            LockEntry, LockId, ProcInfo, RepoKind, analyze, find_orphan_fd_holders, format_command,
            is_gate_command_argv, parse_auxv_clktck, parse_btime, parse_cmdline,
            parse_fdinfo_locks, parse_proc_locks, parse_proc_stat,
        },
    };
    use std::{
        collections::{BTreeMap, BTreeSet},
        path::{Path, PathBuf},
    };

    #[test]
    fn empty_root_pids_returns_empty() {
        assert!(inspect(&[]).is_empty());
    }

    #[test]
    fn parses_proc_locks_holders_and_waiters_and_ignores_non_flock() {
        let text = "\
1: POSIX  ADVISORY  WRITE 100 00:20:111 0 0
226: FLOCK  ADVISORY  WRITE 1447334 00:3a:7923195 0 EOF
226: -> FLOCK  ADVISORY  WRITE 1540732 00:3a:7923195 0 EOF
227: OFDLCK ADVISORY  WRITE -1 00:3a:999 0 EOF
";
        let locks = parse_proc_locks(text);
        let id = LockId {
            major: 0,
            minor: 0x3a,
            ino: 7_923_195,
        };
        assert_eq!(
            locks,
            vec![
                LockEntry {
                    lock: id,
                    pid: 1_447_334,
                    waiting: false,
                },
                LockEntry {
                    lock: id,
                    pid: 1_540_732,
                    waiting: true,
                },
            ]
        );
    }

    #[test]
    fn parses_proc_stat_with_spaces_and_parentheses_in_comm() {
        let stat =
            "1234 (my (weird) proc) S 999 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 42000 18";
        assert_eq!(parse_proc_stat(stat), Some((999, 42_000)));
        assert_eq!(
            parse_btime("cpu 1 2\nbtime 1700000000\n"),
            Some(1_700_000_000)
        );
    }

    #[test]
    fn gate_command_matching_ignores_prompts_and_editors() {
        let argv = |items: &[&str]| items.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert!(is_gate_command_argv(&argv(&["bash", "scripts/gate.sh"])));
        assert!(is_gate_command_argv(&argv(&[
            "python3",
            "/home/u/.agents/skills/dispatch/scripts/closeout.py",
            "gate",
            "docket-8o4",
        ])));
        assert!(!is_gate_command_argv(&argv(&[
            "agy",
            "-i",
            "Run scripts/gate.sh under flock /tmp/gate.lock",
        ])));
        assert!(!is_gate_command_argv(&argv(&["cat", "scripts/gate.sh"])));
        assert!(!is_gate_command_argv(&argv(&[
            "python3",
            "closeout.py",
            "publish",
            "docket-8o4",
        ])));
    }

    #[test]
    fn analyzer_resolves_holder_leaf_worktree_and_ignores_agent_presence_flock() {
        let gate_lock = LockId {
            major: 0,
            minor: 0x3a,
            ino: 7_923_195,
        };
        let presence_lock = LockId {
            major: 0,
            minor: 0x20,
            ino: 20_823_710,
        };
        let proc_row = |pid, parent_pid, start_ticks, argv: &[&str], cwd: &str| {
            (
                pid,
                ProcInfo {
                    pid,
                    parent_pid,
                    start_ticks,
                    argv: argv.iter().map(|s| (*s).to_owned()).collect(),
                    comm: String::new(),
                    cwd: Some(PathBuf::from(cwd)),
                    gate_lock_fds: BTreeSet::new(),
                },
            )
        };
        let procs = BTreeMap::from([
            // Terminal A (root 10): agy holding its own presence lock AND running gate.sh via flock.
            proc_row(10, 1, 100, &["agy", "-i", "build"], "/repo-a"),
            proc_row(
                11,
                10,
                500,
                &["flock", "/tmp/gate.lock", "python3", "closeout.py", "gate"],
                "/repo-main",
            ),
            proc_row(
                12,
                11,
                2_000,
                &["python3", "closeout.py", "gate", "docket-a56"],
                "/repo-main",
            ),
            proc_row(13, 12, 2_100, &["bash", "scripts/gate.sh"], "/repo-a"),
            proc_row(
                14,
                13,
                2_200,
                &["/repo-a/target/debug/deps/docket_window-abc"],
                "/repo-a/crates/docket-window",
            ),
            // Terminal B (root 20): agy holding its own presence lock, blocked on gate.lock.
            proc_row(20, 1, 100, &["agy", "-i", "build"], "/repo-b"),
            proc_row(
                21,
                20,
                2_500,
                &["flock", "/tmp/gate.lock", "python3", "closeout.py", "gate"],
                "/repo-main",
            ),
            // Terminal C (root 30): agy holding only its own presence lock (NOT gate stalled!).
            proc_row(30, 1, 100, &["agy", "-i", "build"], "/repo-c"),
        ]);
        let lock = |lock, pid, waiting| LockEntry { lock, pid, waiting };
        let locks = vec![
            lock(presence_lock, 10, false),
            lock(presence_lock, 20, false),
            lock(presence_lock, 30, false),
            lock(gate_lock, 11, false),
            lock(gate_lock, 21, true),
        ];
        let classify = |path: &Path| {
            if path.starts_with("/repo-a") {
                Some((PathBuf::from("/repo-a"), RepoKind::LinkedWorktree))
            } else if path == Path::new("/repo-main") {
                Some((PathBuf::from("/repo-main"), RepoKind::MainCheckout))
            } else {
                None
            }
        };
        let result = analyze(
            &[10, 20, 30],
            1_000_000,
            100,
            &procs,
            &locks,
            &BTreeMap::new(),
            &classify,
        );
        // Terminal C only holds agy's presence lock -> NOT reported.
        assert!(!result.contains_key(&30));

        // Terminal A's gate run started at child 12's ticks (2000 / 100 = +20s), not flock 11's (+5s).
        let a = &result[&10];
        assert_eq!(a.kind, GateKind::RunningGate);
        assert_eq!(a.started_at_secs, 1_000_020);
        assert_eq!(a.holder.pid, 14);
        assert!(a.holder.command.contains("docket_window-abc"));
        assert_eq!(a.holder.worktree.as_deref(), Some(Path::new("/repo-a")));

        // Terminal B's wait started at flock 21's ticks (2500 / 100 = +25s) and names A's leaf holder.
        let b = &result[&20];
        assert_eq!(b.kind, GateKind::BlockedOnLock);
        assert_eq!(b.started_at_secs, 1_000_025);
        assert_eq!(b.holder.pid, 14);
        assert_eq!(b.holder.worktree.as_deref(), Some(Path::new("/repo-a")));
    }

    #[test]
    fn analyzer_resolves_orphaned_holder_via_fd_fallback() {
        let gate_lock = LockId {
            major: 0,
            minor: 0x3a,
            ino: 888,
        };
        let procs = BTreeMap::from([
            (
                200,
                ProcInfo {
                    pid: 200,
                    parent_pid: 1,
                    start_ticks: 1_000,
                    argv: vec!["docket_window-orphan".into()],
                    comm: String::new(),
                    cwd: Some(PathBuf::from("/repo-orphan")),
                    gate_lock_fds: BTreeSet::new(),
                },
            ),
            (
                300,
                ProcInfo {
                    pid: 300,
                    parent_pid: 1,
                    start_ticks: 1_500,
                    argv: vec!["flock".into(), "/tmp/gate.lock".into(), "true".into()],
                    comm: String::new(),
                    cwd: Some(PathBuf::from("/repo-waiter")),
                    gate_lock_fds: BTreeSet::new(),
                },
            ),
        ]);
        // Recorded holder pid 199 already exited; pid 200 inherited the open fd.
        let locks = vec![
            LockEntry {
                lock: gate_lock,
                pid: 199,
                waiting: false,
            },
            LockEntry {
                lock: gate_lock,
                pid: 300,
                waiting: true,
            },
        ];
        let orphans = BTreeMap::from([(gate_lock, vec![200])]);
        let result = analyze(&[300], 1_000_000, 100, &procs, &locks, &orphans, &|_| None);
        let wait = &result[&300];
        assert_eq!(wait.kind, GateKind::BlockedOnLock);
        assert_eq!(wait.holder.pid, 200);
        assert_eq!(wait.holder.command, "docket_window-orphan");
        assert_eq!(
            wait.holder.worktree.as_deref(),
            Some(Path::new("/repo-orphan"))
        );
    }

    fn fake_proc(pid: u32) -> (u32, ProcInfo) {
        (
            pid,
            ProcInfo {
                pid,
                parent_pid: 1,
                start_ticks: 1_000,
                argv: vec!["sleep".into(), "30".into()],
                comm: "sleep".into(),
                cwd: None,
                gate_lock_fds: BTreeSet::new(),
            },
        )
    }

    #[test]
    fn fdinfo_lock_lines_use_the_proc_locks_device_format() {
        let text = "pos:\t0\nflags:\t0100000\nmnt_id:\t35\nino:\t86946583\n\
                    lock:\t1: FLOCK  ADVISORY  WRITE 3470846 00:20:86946583 0 EOF\n";
        assert_eq!(
            parse_fdinfo_locks(text),
            BTreeSet::from([LockId {
                major: 0,
                minor: 0x20,
                ino: 86_946_583
            }])
        );
        assert!(parse_fdinfo_locks("pos:\t0\nino:\t5\n").is_empty());
    }

    #[test]
    fn orphan_scan_finds_the_live_process_when_the_recorded_holder_is_gone() {
        // Recorded holder 199 exited; live pid 200 keeps the fd; 300 is the waiter.
        let lock = LockId {
            major: 0,
            minor: 0x20,
            ino: 7,
        };
        let procs = BTreeMap::from([fake_proc(200), fake_proc(300)]);
        let fd_locks = |pid: u32| match pid {
            // What fdinfo reports for the inherited fd, and the unrelated id that `stat` gave.
            200 => BTreeSet::from([
                lock,
                LockId {
                    major: 0,
                    minor: 0x34,
                    ino: 7,
                },
            ]),
            300 => BTreeSet::from([lock]),
            _ => BTreeSet::new(),
        };
        let found = find_orphan_fd_holders(
            &BTreeSet::from([lock]),
            &BTreeSet::from([300]),
            &procs,
            &fd_locks,
        );
        assert_eq!(found, BTreeMap::from([(lock, vec![200])]));
        // Nothing missing means no scan at all.
        assert!(
            find_orphan_fd_holders(&BTreeSet::new(), &BTreeSet::new(), &procs, &fd_locks)
                .is_empty()
        );
    }

    #[test]
    fn format_command_truncates_and_sanitizes_control_characters() {
        let long = vec!["cmd".into(), "a".repeat(200)];
        let formatted = format_command(&long, "fallback");
        assert!(formatted.ends_with("..."));
        assert!(formatted.len() <= 163);
        assert_eq!(format_command(&[], "mycomm\n"), "mycomm");
    }

    #[test]
    fn parses_auxv_clktck_and_nul_delimited_cmdline() {
        let mut auxv = Vec::new();
        for (key, val) in [(6_usize, 4096_usize), (17, 250), (0, 0)] {
            auxv.extend_from_slice(&key.to_ne_bytes());
            auxv.extend_from_slice(&val.to_ne_bytes());
        }
        assert_eq!(parse_auxv_clktck(&auxv), Some(250));
        assert_eq!(parse_auxv_clktck(&[]), None);
        assert_eq!(
            parse_cmdline(b"flock\0/tmp/gate.lock\0sleep\x005\0"),
            vec!["flock", "/tmp/gate.lock", "sleep", "5"]
        );
        assert_eq!(parse_cmdline(b"bad\xffarg\0"), vec!["bad\u{FFFD}arg"]);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn live_flock_waiter_and_holder_report_holder_pid_command_and_worktree() {
        use std::{fs, process::Command, thread, time::Duration};

        let dir = tempfile::tempdir().unwrap();
        let lock = dir.path().join("gate.lock");
        let holder_wt = dir.path().join("holder-wt");
        let waiter_wt = dir.path().join("waiter-wt");
        fs::create_dir(&holder_wt).unwrap();
        fs::create_dir(&waiter_wt).unwrap();

        let mut holder = Command::new("flock")
            .arg(&lock)
            .args(["sleep", "5"])
            .current_dir(&holder_wt)
            .spawn()
            .unwrap();
        thread::sleep(Duration::from_millis(150));

        let mut waiter = Command::new("flock")
            .arg(&lock)
            .args(["true"])
            .current_dir(&waiter_wt)
            .spawn()
            .unwrap();
        thread::sleep(Duration::from_millis(150));

        let result = inspect(&[holder.id(), waiter.id()]);

        drop(waiter.kill());
        drop(holder.kill());
        drop(waiter.wait());
        drop(holder.wait());
        if let Some(hold) = result.get(&holder.id()) {
            drop(
                Command::new("kill")
                    .arg(hold.holder.pid.to_string())
                    .status(),
            );
        }

        let wait = result
            .get(&waiter.id())
            .expect("waiter should report blocked on lock");
        assert_eq!(wait.kind, GateKind::BlockedOnLock);
        assert!(
            wait.holder.command.contains("sleep 5"),
            "unexpected holder command: {}",
            wait.holder.command
        );
        assert_eq!(wait.holder.worktree.as_deref(), Some(holder_wt.as_path()));

        let hold = result
            .get(&holder.id())
            .expect("holder should report running gate");
        assert_eq!(hold.kind, GateKind::RunningGate);
        assert_eq!(hold.holder.pid, wait.holder.pid);
        assert!(hold.holder.command.contains("sleep 5"));
        assert_eq!(hold.holder.worktree.as_deref(), Some(holder_wt.as_path()));
    }

    /// A scratch dir on `/var/tmp` when it exists: the publish gate runs there, and on btrfs a
    /// file's `stat` device differs from the one `/proc/locks` prints.
    #[cfg(target_os = "linux")]
    fn scratch_dir() -> tempfile::TempDir {
        tempfile::tempdir_in("/var/tmp")
            .or_else(|_unavailable| tempfile::tempdir())
            .unwrap()
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn live_gate_script_without_lock_file_reports_running_gate() {
        use std::{
            fs,
            io::Write,
            process::Command,
            thread,
            time::{Duration, Instant},
        };

        let dir = scratch_dir();
        let scripts = dir.path().join("scripts");
        fs::create_dir(&scripts).unwrap();
        let gate = scripts.join("gate.sh");
        let sleep_pid_file = dir.path().join("sleep.pid");
        // The script records the pid of the sleep it is running, so the test can wait for it.
        writeln!(
            fs::File::create(&gate).unwrap(),
            "#!/bin/sh\nsleep 30 &\necho $! > '{}'\nwait\n",
            sleep_pid_file.display()
        )
        .unwrap();

        let mut child = Command::new("bash")
            .arg("scripts/gate.sh")
            .current_dir(dir.path())
            .spawn()
            .unwrap();

        let polling_since = Instant::now();
        let mut sleep_pid = None;
        let result = loop {
            if sleep_pid.is_none()
                && let Ok(text) = fs::read_to_string(&sleep_pid_file)
                && let Ok(pid) = text.trim().parse::<u32>()
            {
                sleep_pid = Some(pid);
            }
            let seen = inspect(&[child.id()]);
            let holder_is_sleep = sleep_pid.is_some_and(|pid| {
                seen.get(&child.id())
                    .is_some_and(|obs| obs.holder.pid == pid)
            });
            if holder_is_sleep || polling_since.elapsed() >= Duration::from_secs(20) {
                break seen;
            }
            thread::sleep(Duration::from_millis(10));
        };
        let report = format!(
            "inspect for gate.sh {} returned {:?}; sleep pid {sleep_pid:?}",
            child.id(),
            result.get(&child.id()),
        );

        drop(child.kill());
        drop(child.wait());
        if let Some(pid) = sleep_pid {
            drop(Command::new("kill").arg(pid.to_string()).status());
        }

        let obs = result.get(&child.id()).unwrap_or_else(|| {
            panic!("gate.sh without flock should report running gate: {report}")
        });
        assert_eq!(obs.kind, GateKind::RunningGate, "{report}");
        assert_eq!(Some(obs.holder.pid), sleep_pid, "{report}");
        assert!(obs.holder.command.contains("sleep 30"), "{report}");
        assert_eq!(obs.holder.worktree.as_deref(), Some(dir.path()), "{report}");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn live_orphaned_holder_is_resolved_via_proc_fd() {
        use std::{
            fs,
            io::{BufRead, BufReader},
            process::{Command, Stdio},
            thread,
            time::{Duration, Instant},
        };

        let dir = scratch_dir();
        let lock = dir.path().join("gate.lock");
        let holder_wt = dir.path().join("orphan-wt");
        fs::create_dir(&holder_wt).unwrap();

        // The orphan prints its own pid, so the test can assert on identity, not command text.
        let mut starter = Command::new("flock")
            .arg(&lock)
            .args(["sh", "-c", "sleep 30 & echo $!"])
            .current_dir(&holder_wt)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        // The sleep inherits the pipe, so read one line instead of waiting for EOF.
        let mut line = String::new();
        BufReader::new(starter.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        let sleep_pid: u32 = line.trim().parse().unwrap();
        assert!(starter.wait().unwrap().success());

        let mut waiter = Command::new("flock")
            .arg(&lock)
            .args(["true"])
            .current_dir(dir.path())
            .spawn()
            .unwrap();

        // Wait until the waiter is blocked on the lock held by the sleep, not a fixed time.
        let polling_since = Instant::now();
        let result = loop {
            let seen = inspect(&[waiter.id()]);
            // The holder may still show as the `sh` that is forking the sleep.
            let holder_is_sleep = seen
                .get(&waiter.id())
                .is_some_and(|wait| wait.holder.pid == sleep_pid);
            if holder_is_sleep || polling_since.elapsed() >= Duration::from_secs(20) {
                break seen;
            }
            thread::sleep(Duration::from_millis(10));
        };
        let proc_comm = |pid: u32| {
            fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_else(|_| "<gone>".into())
        };
        let report = format!(
            "inspect for waiter {} returned {:?}; sleep pid {sleep_pid} comm {:?}; \
             holder comm {:?}",
            waiter.id(),
            result.get(&waiter.id()),
            proc_comm(sleep_pid).trim(),
            result
                .get(&waiter.id())
                .map(|wait| proc_comm(wait.holder.pid).trim().to_owned()),
        );

        drop(waiter.kill());
        drop(waiter.wait());
        // Kill the orphan by the pid it reported, whether or not `inspect` found it.
        drop(Command::new("kill").arg(sleep_pid.to_string()).status());

        let wait = result
            .get(&waiter.id())
            .unwrap_or_else(|| panic!("waiter should find orphaned holder: {report}"));
        assert_eq!(wait.kind, GateKind::BlockedOnLock, "{report}");
        assert_eq!(wait.holder.pid, sleep_pid, "{report}");
        assert!(wait.holder.command.contains("sleep 30"), "{report}");
        assert_eq!(
            wait.holder.worktree.as_deref(),
            Some(holder_wt.as_path()),
            "{report}"
        );
    }
}
