//! The contact sheet of a run: the frames it marked as key moments, captioned, four across. It is made from the run
//! folder alone, so it can be made again from a kept run. The drawing is done by ImageMagick.

use crate::Res;
use crate::frame::Frame;
use crate::perceive::{change_score, ocr};
use crate::strategy::date_shown;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

const MOST: usize = 20;
const ACROSS: usize = 4;
/// Frames closer than this (mean luminance difference) show the same thing.
const SAME: f32 = 7.0;

struct Moment {
    file: PathBuf,
    caption: String,
    rank: u64,
    frame: Frame,
}

fn run(cmd: &mut Command) -> Res<()> {
    let status = cmd.status().map_err(|e| format!("ImageMagick: {e}"))?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| format!("ImageMagick failed: {status}").into())
}

/// Drops a title that came out as a stray mark or a key cap: fewer than six letters after the colon.
fn tidy(caption: &str) -> String {
    match caption.split_once(": ") {
        Some((head, title)) if title.chars().filter(|c| c.is_alphabetic()).count() < 6 => head.into(),
        _ => caption.into(),
    }
}

/// Which moments go on the sheet: near-duplicates fall out first, then the lesser ones, spread over the run.
fn choose(mut all: Vec<Moment>) -> Vec<Moment> {
    let mut kept: Vec<Moment> = Vec::new();
    for m in all.drain(..) {
        match kept.iter().position(|k| change_score(&k.frame, &m.frame) < SAME) {
            Some(i) if m.rank < kept[i].rank => kept[i] = m,
            Some(_) => {}
            None => kept.push(m),
        }
    }
    let mut want = kept.len().min(MOST);
    // A full last row reads better, so long as it costs nothing below sixteen frames.
    if want > 16 {
        want -= want % ACROSS;
    }
    while kept.len() > want {
        let worst = kept.iter().map(|m| m.rank).max().unwrap_or(0);
        let ranked: Vec<usize> = (0..kept.len()).filter(|&i| kept[i].rank == worst).collect();
        // The middle one of the least important goes, which thins them evenly.
        kept.remove(ranked[ranked.len() / 2]);
    }
    kept
}

/// Writes `key-moments.jpg` into the run folder and returns its path.
pub fn make(dir: &Path) -> Res<PathBuf> {
    let list =
        std::fs::read_to_string(dir.join("moments.jsonl")).map_err(|_| "this run marked no moments")?;
    std::fs::create_dir_all(dir.join("sheet-tiles"))?;
    let mut all = Vec::new();
    for line in list.lines() {
        let m: Value = serde_json::from_str(line)?;
        // Older runs marked this one before the last words had appeared, so it showed the wrong thing.
        if m["caption"] == "The bridge settled" {
            continue;
        }
        let file = dir.join(m["file"].as_str().ok_or("a moment without a file")?);
        let frame = Frame::from_png(&std::fs::read(&file)?, 0)?;
        // The date is read from the kept picture itself, so a caption never carries another moment's day.
        let words = ocr::read(&frame, None, &dir.join("sheet-tiles"))?;
        let date = date_shown(&words, frame.h).unwrap_or_default();
        let caption = tidy(m["caption"].as_str().unwrap_or(""));
        let caption = if date.is_empty() {
            caption
        } else {
            format!("{date} - {caption}")
        };
        all.push(Moment {
            file,
            caption,
            rank: m["rank"].as_u64().unwrap_or(3),
            frame,
        });
    }
    if all.is_empty() {
        return Err("this run marked no moments".into());
    }
    let kept = choose(all);
    let tiles = dir.join("sheet-tiles");
    std::fs::create_dir_all(&tiles)?;
    let mut paths = Vec::new();
    for (i, m) in kept.iter().enumerate() {
        let tile = tiles.join(format!("{i:02}.png"));
        // '%' starts an escape in a caption.
        let caption = format!("{}. {}", i + 1, m.caption.replace('%', "%%").replace('\\', ""));
        run(Command::new("convert")
            .arg(&m.file)
            .args([
                "-resize",
                "800x450",
                "-background",
                "#0d1822",
                "(",
                "-size",
                "800x62",
            ])
            .args([
                "-background",
                "#0d1822",
                "-fill",
                "#f0e2c0",
                "-font",
                "DejaVu-Serif",
            ])
            .args(["-pointsize", "22", "-gravity", "center"])
            .arg(format!("caption:{caption}"))
            .args([")", "-append"])
            .arg(&tile))?;
        paths.push(tile);
    }
    let out = dir.join("key-moments.jpg");
    run(Command::new("montage")
        .args(&paths)
        .args([
            "-tile",
            "4x",
            "-background",
            "#0d1822",
            "-geometry",
            "+8+8",
            "-quality",
            "88",
        ])
        .arg(&out))?;
    std::fs::remove_dir_all(&tiles)?;
    Ok(out)
}
