//! Process inspection for builds running the gate script.
use std::{collections::BTreeMap, path::PathBuf};

/// A running gate and the process doing its work.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RunningGate {
    /// Unix epoch seconds when the gate script started.
    pub started_at_secs: i64,
    pub pid: u32,
    pub command: String,
    pub worktree: Option<PathBuf>,
}

/// Inspect local processes under each terminal root PID for running gate scripts.
/// Returns an empty map on non-Linux hosts or if `/proc` cannot be read.
#[must_use]
pub fn inspect(root_pids: &[u32]) -> BTreeMap<u32, RunningGate> {
    #[cfg(target_os = "linux")]
    {
        if !root_pids.is_empty() {
            return linux::inspect(root_pids);
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = root_pids;
    BTreeMap::new()
}

#[cfg(target_os = "linux")]
mod linux {
    use super::RunningGate;
    use std::{
        collections::{BTreeMap, BTreeSet},
        fs,
        path::{Path, PathBuf},
    };

    const MAX_COMMAND_CHARS: usize = 160;

    struct ProcInfo {
        parent_pid: u32,
        start_ticks: u64,
        argv: Vec<String>,
        comm: String,
        cwd: Option<PathBuf>,
    }

    fn parse_btime(stat_text: &str) -> Option<i64> {
        for line in stat_text.lines() {
            let mut fields = line.split_whitespace();
            if fields.next() == Some("btime") {
                return fields.next()?.parse().into_iter().next();
            }
        }
        None
    }

    fn parse_auxv_clktck(bytes: &[u8]) -> Option<u64> {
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
                return u64::try_from(val).into_iter().next();
            }
        }
        None
    }

    fn parse_proc_stat(text: &str) -> Option<(u32, u64)> {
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

    fn parse_cmdline(bytes: &[u8]) -> Vec<String> {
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

    fn is_gate_script(arg: &str) -> bool {
        arg == "scripts/gate.sh" || arg.ends_with("/scripts/gate.sh")
    }

    fn is_gate_command_argv(argv: &[String]) -> bool {
        let Some(first) = argv.first() else {
            return false;
        };
        let program = Path::new(first)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(first);
        is_gate_script(first)
            || (matches!(program, "sh" | "bash" | "zsh" | "dash" | "env")
                && argv.iter().skip(1).any(|arg| is_gate_script(arg)))
    }

    fn format_command(argv: &[String], comm: &str) -> String {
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

    fn start_secs(btime: i64, clk_tck: u64, start_ticks: u64) -> i64 {
        let secs = start_ticks.checked_div(clk_tck.max(1)).unwrap_or(0);
        let offset = i64::try_from(secs).unwrap_or(i64::MAX);
        btime.saturating_add(offset)
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum RepoKind {
        LinkedWorktree,
        MainCheckout,
    }

    fn classify_git_root(dir: &Path) -> Option<(PathBuf, RepoKind)> {
        let mut cur = Some(dir);
        while let Some(path) = cur {
            let git = path.join(".git");
            if let Ok(meta) = fs::symlink_metadata(&git) {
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

    fn resolve_worktree(cwds: &[&Path]) -> Option<PathBuf> {
        let mut main_repo = None;
        for cwd in cwds {
            if let Some((root, kind)) = classify_git_root(cwd) {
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

    struct ProcessTree {
        procs: BTreeMap<u32, ProcInfo>,
        children: BTreeMap<u32, Vec<u32>>,
    }

    impl ProcessTree {
        fn read() -> Option<Self> {
            let Ok(entries) = fs::read_dir("/proc") else {
                return None;
            };
            let mut procs = BTreeMap::new();
            let mut children = BTreeMap::<u32, Vec<u32>>::new();
            for entry in entries.flatten() {
                let name = entry.file_name();
                let Some(name) = name.to_str() else {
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
                procs.insert(
                    pid,
                    ProcInfo {
                        parent_pid,
                        start_ticks,
                        argv,
                        comm,
                        cwd,
                    },
                );
                if parent_pid != 0 && parent_pid != pid {
                    children.entry(parent_pid).or_default().push(pid);
                }
            }
            for kids in children.values_mut() {
                kids.sort_unstable();
            }
            Some(Self { procs, children })
        }

        fn oldest_gate(&self, root: u32, btime: i64, clk_tck: u64) -> Option<(u32, i64)> {
            let mut best = None;
            let mut seen = BTreeSet::new();
            let mut stack = vec![root];
            while let Some(pid) = stack.pop() {
                if !seen.insert(pid) {
                    continue;
                }
                let Some(info) = self.procs.get(&pid) else {
                    continue;
                };
                if is_gate_command_argv(&info.argv) {
                    let started = start_secs(btime, clk_tck, info.start_ticks);
                    if best.is_none_or(|(_, oldest)| started < oldest) {
                        best = Some((pid, started));
                    }
                }
                if let Some(kids) = self.children.get(&pid) {
                    stack.extend(kids.iter().copied());
                }
            }
            best
        }

        fn oldest_leaf(&self, root: u32) -> Option<u32> {
            let mut best: Option<(u64, usize, u32)> = None;
            let mut seen = BTreeSet::new();
            let mut stack = vec![(root, 0_usize)];
            while let Some((pid, depth)) = stack.pop() {
                if !seen.insert(pid) {
                    continue;
                }
                let Some(info) = self.procs.get(&pid) else {
                    continue;
                };
                let live_kids: Vec<u32> = self
                    .children
                    .get(&pid)
                    .into_iter()
                    .flatten()
                    .copied()
                    .filter(|kid| self.procs.contains_key(kid) && !seen.contains(kid))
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

        fn running_gate(&self, root: u32, btime: i64, clk_tck: u64) -> Option<RunningGate> {
            let (gate_pid, started_at_secs) = self.oldest_gate(root, btime, clk_tck)?;
            let pid = self.oldest_leaf(gate_pid)?;
            let leaf = self.procs.get(&pid)?;
            let mut cwds = Vec::new();
            let mut cur = Some(pid);
            let mut seen = BTreeSet::new();
            while let Some(current_pid) = cur {
                if !seen.insert(current_pid) {
                    break;
                }
                let Some(info) = self.procs.get(&current_pid) else {
                    break;
                };
                if let Some(cwd) = info.cwd.as_deref() {
                    cwds.push(cwd);
                }
                if current_pid == gate_pid {
                    break;
                }
                cur = (info.parent_pid != 0).then_some(info.parent_pid);
            }
            Some(RunningGate {
                started_at_secs,
                pid,
                command: format_command(&leaf.argv, &leaf.comm),
                worktree: resolve_worktree(&cwds),
            })
        }
    }

    pub(super) fn inspect(root_pids: &[u32]) -> BTreeMap<u32, RunningGate> {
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
        let Some(tree) = ProcessTree::read() else {
            return BTreeMap::new();
        };
        root_pids
            .iter()
            .filter_map(|&pid| Some((pid, tree.running_gate(pid, btime, clk_tck)?)))
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::{
            io::{BufRead, BufReader, Write as _},
            process::{Command, Stdio},
        };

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
            assert!(is_gate_command_argv(&argv(&["scripts/gate.sh"])));
            assert!(is_gate_command_argv(&argv(&[
                "bash",
                "/repo/scripts/gate.sh"
            ])));
            assert!(!is_gate_command_argv(&argv(&[
                "agy",
                "-i",
                "Run scripts/gate.sh"
            ])));
            assert!(!is_gate_command_argv(&argv(&["cat", "scripts/gate.sh"])));
            assert!(!is_gate_command_argv(&argv(&[
                "python3",
                "scripts/gate_slot.py",
                "--",
                "bash",
                "scripts/gate.sh"
            ])));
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
                parse_cmdline(b"bash\0scripts/gate.sh\0"),
                vec!["bash", "scripts/gate.sh"]
            );
            assert_eq!(parse_cmdline(b"bad\xffarg\0"), vec!["bad\u{FFFD}arg"]);
        }

        #[test]
        fn live_non_gate_flock_is_ignored() {
            let dir = tempfile::tempdir().unwrap();
            let mut lock = Command::new("flock")
                .arg(dir.path().join("unrelated.lock"))
                .args(["sh", "-c", "echo locked; read -r stop"])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap();
            let mut ready = String::new();
            BufReader::new(lock.stdout.take().unwrap())
                .read_line(&mut ready)
                .unwrap();
            let observed = super::super::inspect(&[lock.id()]);
            drop(lock.stdin.take());
            lock.wait().unwrap();

            assert_eq!(ready.trim(), "locked");
            assert!(observed.is_empty(), "unrelated lock reported: {observed:?}");
        }

        #[test]
        fn live_gate_reports_the_leaf_and_linked_worktree() {
            let dir = tempfile::tempdir().unwrap();
            let scripts = dir.path().join("scripts");
            let child_dir = dir.path().join("subdir");
            fs::create_dir(&scripts).unwrap();
            fs::create_dir(&child_dir).unwrap();
            fs::File::create_new(dir.path().join(".git"))
                .unwrap()
                .write_all(b"gitdir: elsewhere\n")
                .unwrap();
            fs::File::create_new(scripts.join("gate.sh"))
                .unwrap()
                .write_all(b"cd subdir\nsh -c 'echo $$; read -r stop'\n")
                .unwrap();

            let mut gate = Command::new("bash")
                .arg("scripts/gate.sh")
                .current_dir(dir.path())
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap();
            let mut ready = String::new();
            BufReader::new(gate.stdout.take().unwrap())
                .read_line(&mut ready)
                .unwrap();
            let result = super::super::inspect(&[gate.id()]);
            drop(gate.stdin.take());
            gate.wait().unwrap();

            let obs = &result[&gate.id()];
            assert_eq!(obs.pid, ready.trim().parse::<u32>().unwrap());
            assert!(obs.command.contains("read -r stop"));
            assert_eq!(obs.worktree.as_deref(), Some(dir.path()));
        }
    }
}
