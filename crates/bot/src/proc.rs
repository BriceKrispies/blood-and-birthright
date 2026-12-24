//! Child processes the bot starts. Each runs in its own process group, so clean-up and memory accounting touch
//! only what this bot launched.

use crate::Res;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

pub struct Group {
    pub child: Child,
}

impl Group {
    /// Starts `cmd` as the leader of a new process group.
    pub fn spawn(name: &str, mut cmd: Command) -> Res<Group> {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
        let child = cmd.spawn().map_err(|e| format!("could not start {name}: {e}"))?;
        Ok(Group { child })
    }

    pub fn pgid(&self) -> u32 {
        self.child.id()
    }

    /// Terminates the whole group, politely first.
    pub fn stop(&mut self) {
        let pgid = self.pgid();
        let _ = Command::new("kill")
            .args(["-TERM", "--", &format!("-{pgid}")])
            .status();
        let until = Instant::now() + Duration::from_millis(1500);
        while Instant::now() < until {
            if matches!(self.child.try_wait(), Ok(Some(_))) && !group_alive(pgid) {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = Command::new("kill")
            .args(["-KILL", "--", &format!("-{pgid}")])
            .status();
        let _ = self.child.wait();
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        self.stop();
    }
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
