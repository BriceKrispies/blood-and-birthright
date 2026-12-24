//! Child processes the bot starts. Each runs in its own process group, so clean-up and memory accounting touch
//! only what this bot launched.
//!
//! `Drop` does not run when the bot is killed, so each child also has a watchdog: a shell that holds one end of a
//! pipe from the bot. The pipe closes however the bot ends, and the watchdog then stops the child's process group
//! and anything else still carrying the child's environment tag (Chromium's crash handlers leave the group).

use crate::Res;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

/// Marks a child, and whatever it starts, as belonging to one `Group`.
const TAG: &str = "BB_BOT_CHILD";

/// Waits for the pipe to close, then ends the group `$1` and every process whose environment holds `$2`.
const WATCHDOG: &str = r#"
read -r _
if kill -0 -- "-$1" 2>/dev/null; then
    sleep 1
    kill -TERM -- "-$1" 2>/dev/null
    sleep 3
    kill -KILL -- "-$1" 2>/dev/null
fi
for f in /proc/[0-9]*/environ; do
    if grep -qzxF -- "$2" "$f" 2>/dev/null; then
        p=${f%/environ}
        kill -KILL "${p#/proc/}" 2>/dev/null
    fi
done
"#;

pub struct Group {
    pub child: Child,
    watchdog: Child,
}

impl Group {
    /// Starts `cmd` as the leader of a new process group.
    pub fn spawn(name: &str, mut cmd: Command) -> Res<Group> {
        use std::os::unix::process::CommandExt;
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let tag = format!("{}.{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        cmd.env(TAG, &tag).process_group(0);
        let mut child = cmd.spawn().map_err(|e| format!("could not start {name}: {e}"))?;
        // The watchdog has a group of its own, so whatever ends the bot's group leaves it to do its work.
        let watchdog = Command::new("bash")
            .args(["-c", WATCHDOG, "bb-bot-watchdog", &child.id().to_string()])
            .arg(format!("{TAG}={tag}"))
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn();
        match watchdog {
            Ok(watchdog) => Ok(Group { child, watchdog }),
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                Err(format!("could not guard {name}: {e}").into())
            }
        }
    }

    pub fn pgid(&self) -> u32 {
        self.child.id()
    }

    /// Terminates the whole group, politely first.
    pub fn stop(&mut self) {
        let pgid = self.pgid();
        signal_group("-TERM", pgid);
        let until = Instant::now() + Duration::from_millis(1500);
        while Instant::now() < until {
            if matches!(self.child.try_wait(), Ok(Some(_))) && !group_alive(pgid) {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        signal_group("-KILL", pgid);
        let _ = self.child.wait();
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        self.stop();
        // Closing the pipe lets the watchdog sweep up anything that left the group, and end.
        drop(self.watchdog.stdin.take());
        let _ = self.watchdog.wait();
    }
}

fn signal_group(signal: &str, pgid: u32) {
    let _ = Command::new("kill")
        .args([signal, "--", &format!("-{pgid}")])
        .stderr(Stdio::null())
        .status();
}

/// True while any process has this process-group id.
pub fn group_alive(pgid: u32) -> bool {
    pids_in_group(pgid).map(|p| !p.is_empty()).unwrap_or(false)
}

/// Process ids whose process group is `pgid`, read from /proc.
pub fn pids_in_group(pgid: u32) -> Res<Vec<u32>> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir("/proc")?.flatten() {
        let Some(pid) = entry.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else {
            continue;
        };
        let Ok(stat) = std::fs::read_to_string(entry.path().join("stat")) else {
            continue;
        };
        // The command name may contain spaces, so split after its closing parenthesis.
        let Some(after) = stat.rfind(')').map(|i| &stat[i + 2..]) else {
            continue;
        };
        let fields: Vec<&str> = after.split_whitespace().collect();
        // Fields after the name: state ppid pgrp ...
        if fields.get(2).and_then(|f| f.parse::<u32>().ok()) == Some(pgid) {
            out.push(pid);
        }
    }
    Ok(out)
}

/// Resident memory, in kilobytes, of every process in the given groups.
pub fn resident_kb(pgids: &[u32]) -> Res<u64> {
    let mut total = 0;
    for &g in pgids {
        for pid in pids_in_group(g)? {
            if let Ok(status) = std::fs::read_to_string(format!("/proc/{pid}/status")) {
                for line in status.lines() {
                    if let Some(rest) = line.strip_prefix("VmRSS:") {
                        total += rest
                            .trim()
                            .trim_end_matches("kB")
                            .trim()
                            .parse::<u64>()
                            .unwrap_or(0);
                    }
                }
            }
        }
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tagged(pgid: u32) -> usize {
        let environ = std::fs::read(format!("/proc/{pgid}/environ")).unwrap_or_default();
        let Some(tag) = environ.split(|b| *b == 0).find(|v| v.starts_with(TAG.as_bytes())) else {
            return 0;
        };
        std::fs::read_dir("/proc")
            .unwrap()
            .flatten()
            .filter_map(|e| std::fs::read(e.path().join("environ")).ok())
            .filter(|env| env.split(|b| *b == 0).any(|v| v == tag))
            .count()
    }

    #[test]
    fn closing_the_bots_end_of_the_pipe_ends_the_child_and_its_escapees() {
        let mut cmd = Command::new("sh");
        cmd.args(["-c", "setsid sleep 60 & sleep 60"]);
        let mut g = Group::spawn("sleeper", cmd).unwrap();
        let pgid = g.pgid();
        let until = Instant::now() + Duration::from_secs(10);
        while tagged(pgid) < 3 && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(50));
        }
        assert_eq!(tagged(pgid), 3, "the shell and both sleeps are running");
        // All the operating system does for a killed bot is close its end of the pipe.
        drop(g.watchdog.stdin.take());
        g.watchdog.wait().unwrap();
        let _ = g.child.wait();
        let until = Instant::now() + Duration::from_secs(10);
        while group_alive(pgid) && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(!group_alive(pgid));
    }
}
