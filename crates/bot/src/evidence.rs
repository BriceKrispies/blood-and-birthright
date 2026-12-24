//! The run folder: a timestamped trace, decision frames, the video and the outcome. Nothing is deleted on failure.

use crate::Res;
use crate::frame::Frame;
use crate::proc::Group;
use serde_json::{Value, json};
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub struct Evidence {
    pub dir: PathBuf,
    trace: BufWriter<File>,
    video: Option<Group>,
    video_size: Option<(u32, u32)>,
    video_frames: u64,
    decisions: u32,
}

impl Evidence {
    pub fn create(base: &Path, label: &str) -> Res<Evidence> {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs();
        let dir = base.join(format!("{stamp}-{label}"));
        fs::create_dir_all(dir.join("decisions"))?;
        let trace = BufWriter::new(File::create(dir.join("trace.jsonl"))?);
        Ok(Evidence {
            dir,
            trace,
            video: None,
            video_size: None,
            video_frames: 0,
            decisions: 0,
        })
    }

    /// One line of the timestamped trace: observations, inputs, decisions and failures.
    pub fn event(&mut self, kind: &str, data: Value) -> Res<()> {
        let line = json!({"t_ms": crate::clock::now_ms(), "kind": kind, "data": data});
        writeln!(self.trace, "{line}")?;
        self.trace.flush()?;
        Ok(())
    }

    pub fn write_json(&self, name: &str, value: &Value) -> Res<()> {
        fs::write(self.dir.join(name), serde_json::to_string_pretty(value)?)?;
        Ok(())
    }

    /// Appends a frame to the video. The video is real time: each frame is stamped when it arrives.
    pub fn frame(&mut self, f: &Frame) -> Res<()> {
        // yuv420p needs even dimensions, so odd edges are trimmed for the video only.
        let f = &f.crop(crate::frame::Rect::new(0, 0, f.w & !1, f.h & !1));
        if self.video.is_none() {
            let mut cmd = Command::new("ffmpeg");
            cmd.args(["-hide_banner", "-loglevel", "error", "-y", "-threads", "1"])
                .args([
                    "-f",
                    "rawvideo",
                    "-pix_fmt",
                    "rgb24",
                    "-s",
                    &format!("{}x{}", f.w, f.h),
                ])
                .args(["-use_wallclock_as_timestamps", "1", "-i", "-"])
                .args([
                    "-c:v", "libx264", "-preset", "veryfast", "-crf", "26", "-pix_fmt", "yuv420p",
                ])
                .args(["-fps_mode", "vfr"])
                .arg(self.dir.join("video.mp4"))
                .stdin(Stdio::piped())
                .stderr(Stdio::piped());
            let child = Group::spawn("ffmpeg", cmd);
            match child {
                Ok(c) => {
                    self.video = Some(c);
                    self.video_size = Some((f.w, f.h));
                }
                Err(e) => {
                    self.event("video_unavailable", json!({"reason": e.to_string()}))?;
                    return Ok(());
                }
            }
        }
        if self.video_size != Some((f.w, f.h)) {
            return Ok(());
        }
        if let Some(stdin) = self.video.as_mut().and_then(|c| c.child.stdin.as_mut())
            && stdin.write_all(&f.rgb).is_ok()
        {
            self.video_frames += 1;
        }
        Ok(())
    }

    /// Keeps a still of a decision as a PNG in the run folder.
    pub fn decision(&mut self, name: &str, f: &Frame) -> Res<()> {
        self.decisions += 1;
        let path = self
            .dir
            .join("decisions")
            .join(format!("{:03}-{name}.png", self.decisions));
        fs::write(path, f.to_png()?)?;
        Ok(())
    }

    /// Keeps a whole frame as a key moment of the story, with the game's date and a caption. A lower rank matters
    /// more when the contact sheet has to choose.
    pub fn moment(&mut self, caption: &str, rank: u8, date: &str, f: &Frame) -> Res<()> {
        fs::create_dir_all(self.dir.join("moments"))?;
        let n = fs::read_dir(self.dir.join("moments"))?.count() + 1;
        let file = format!("moments/{n:03}.png");
        fs::write(self.dir.join(&file), f.to_png()?)?;
        let line = json!({"file": file, "caption": caption, "rank": rank, "date": date, "t_ms": f.t_ms});
        let mut list = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.dir.join("moments.jsonl"))?;
        writeln!(list, "{line}")?;
        self.event("key_moment", line)
    }

    /// Ends the video cleanly and reports what was written.
    pub fn finish(&mut self) -> Res<Value> {
        self.trace.flush()?;
        if let Some(mut c) = self.video.take() {
            drop(c.child.stdin.take());
            let status = c.child.wait()?;
            if !status.success() {
                let mut err = String::new();
                if let Some(mut e) = c.child.stderr.take() {
                    use std::io::Read;
                    let _ = e.read_to_string(&mut err);
                }
                self.event(
                    "video_error",
                    json!({"status": status.to_string(), "stderr": err.trim()}),
                )?;
            }
        }
        let video = self.dir.join("video.mp4");
        let size = fs::metadata(&video).map(|m| m.len()).unwrap_or(0);
        Ok(
            json!({"video": video.display().to_string(), "video_bytes": size, "video_frames": self.video_frames}),
        )
    }
}
