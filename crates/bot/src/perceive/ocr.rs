//! Text on screen, read by tesseract from a cropped, enlarged copy of the frame.

use crate::Res;
use crate::frame::{Frame, Rect};
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Debug)]
pub struct Word {
    pub text: String,
    /// In frame pixels, not in the enlarged copy.
    pub rect: Rect,
    /// Tesseract confidence, 0..=100.
    pub conf: f32,
}

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Reads the words inside `roi` (the whole frame when `None`). Each boxed control (a button or card border) is also read
/// from its inside on its own, because tesseract does not read a word that sits inside a drawn box. The enlarged images
/// are written under `scratch`.
pub fn read(frame: &Frame, roi: Option<Rect>, scratch: &Path) -> Res<Vec<Word>> {
    let roi = roi.unwrap_or(frame.full()).clip(frame.w, frame.h);
    let (mut words, rings) = read_once(frame, roi, scratch, "11")?;
    for ring in rings {
        let inner = Rect::new(
            ring.x + 5,
            ring.y + 5,
            ring.w.saturating_sub(10),
            ring.h.saturating_sub(10),
        );
        if inner.w >= 20 && inner.h >= 12 {
            let (more, _) = read_once(frame, inner, scratch, "7")?;
            words.extend(more);
        }
    }
    Ok(words)
}

/// One tesseract pass over one region. Also returns the boxes of drawn borders found inside the region, in frame pixels.
fn read_once(frame: &Frame, roi: Rect, scratch: &Path, psm: &str) -> Res<(Vec<Word>, Vec<Rect>)> {
    if roi.w == 0 || roi.h == 0 {
        return Ok((Vec::new(), Vec::new()));
    }
    const UP: u32 = 3;
    const PAD: u32 = 12;
    let crop = frame.crop(roi);
    let (img, rings) = binarize(&crop)?;
    let rings: Vec<Rect> = rings
        .iter()
        .map(|r| Rect::new(r.x + roi.x, r.y + roi.y, r.w, r.h))
        .collect();
    let big = image::imageops::resize(
        &img,
        roi.w * UP,
        roi.h * UP,
        image::imageops::FilterType::Triangle,
    );
    let mut padded = image::RgbImage::from_pixel(
        big.width() + 2 * PAD,
        big.height() + 2 * PAD,
        image::Rgb([255; 3]),
    );
    image::imageops::replace(&mut padded, &big, PAD as i64, PAD as i64);

    std::fs::create_dir_all(scratch)?;
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let input = scratch.join(format!("ocr-{n}.png"));
    padded.save(&input)?;
    let out = Command::new("timeout")
        .args(["30", "tesseract"])
        .arg(&input)
        .args(["stdout", "--psm", psm, "tsv"])
        .env("OMP_THREAD_LIMIT", "1")
        .output();
    if std::env::var_os("BB_OCR_KEEP").is_none() {
        let _ = std::fs::remove_file(&input);
    }
    let out = out?;
    if !out.status.success() {
        return Err(format!(
            "tesseract failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )
        .into());
    }
    Ok((
        parse_tsv(&String::from_utf8_lossy(&out.stdout), roi, UP, PAD),
        rings,
    ))
}

/// Otsu's threshold on a set of luminances: the split that best separates two populations.
pub fn otsu_threshold(gray: &[u8]) -> u8 {
    let mut hist = [0u64; 256];
    for &g in gray {
        hist[g as usize] += 1;
    }
    let total = gray.len() as f64;
    let sum_all: f64 = (0..256).map(|i| i as f64 * hist[i] as f64).sum();
    let (mut sum_b, mut w_b, mut best, mut best_t) = (0.0f64, 0.0f64, -1.0f64, 0u8);
    for (t, &count) in hist.iter().enumerate() {
        w_b += count as f64;
        if w_b == 0.0 {
            continue;
        }
        let w_f = total - w_b;
        if w_f == 0.0 {
            break;
        }
        sum_b += t as f64 * count as f64;
        let (m_b, m_f) = (sum_b / w_b, (sum_all - sum_b) / w_f);
        let between = w_b * w_f * (m_b - m_f) * (m_b - m_f);
        if between > best {
            best = between;
            best_t = t as u8;
        }
    }
    best_t
}

/// Black ink on white paper. The picture is split into blocks, and each block is thresholded with its own Otsu split.
/// In a block that has any text, the text is the minority population, so it is the ink whichever way round it is
/// (cream on a dark card, dark on a beige page). Flat blocks have no ink. Large connected shapes such as button
/// borders and card edges are then removed, because tesseract stops reading a word inside a drawn box. Thin strokes
/// are kept: an opening would erase the regular-weight letters.
pub fn binarize(crop: &Frame) -> Res<(image::RgbImage, Vec<Rect>)> {
    const BLOCK: usize = 48;
    const FLAT: u8 = 40;
    let gray = crop.gray(crop.full());
    let (w, h) = (crop.w as usize, crop.h as usize);
    let mut ink = vec![false; w * h];
    for by in (0..h).step_by(BLOCK) {
        for bx in (0..w).step_by(BLOCK) {
            let (x1, y1) = ((bx + BLOCK).min(w), (by + BLOCK).min(h));
            let mut block = Vec::with_capacity((x1 - bx) * (y1 - by));
            for y in by..y1 {
                block.extend_from_slice(&gray[y * w + bx..y * w + x1]);
            }
            let (lo, hi) = (
                block.iter().min().copied().unwrap_or(0),
                block.iter().max().copied().unwrap_or(0),
            );
            if hi - lo < FLAT {
                continue;
            }
            let t = otsu_threshold(&block);
            let bright = block.iter().filter(|&&g| g > t).count();
            let text_is_bright = bright * 2 < block.len();
            for y in by..y1 {
                for x in bx..x1 {
                    let g = gray[y * w + x];
                    ink[y * w + x] = (g > t) == text_is_bright;
                }
            }
        }
    }
    let (ink, rings) = drop_large_components(&ink, w, h);
    let mut out = image::RgbImage::new(crop.w, crop.h);
    for (i, p) in out.pixels_mut().enumerate() {
        let v = if ink[i] { 0 } else { 255 };
        p.0 = [v, v, v];
    }
    Ok((out, rings))
}

/// Removes connected ink that is a border rather than a letter: a shape whose box spans much of the picture, or a large
/// ring that is almost empty inside. Drawn borders, rules and card edges would otherwise hide the words they enclose.
fn drop_large_components(ink: &[bool], w: usize, h: usize) -> (Vec<bool>, Vec<Rect>) {
    let mut out = ink.to_vec();
    let mut rings = Vec::new();
    let mut seen = vec![false; ink.len()];
    let (max_w, max_h) = (w / 4, h * 35 / 100);
    let mut stack = Vec::new();
    let mut members = Vec::new();
    for start in 0..ink.len() {
        if !ink[start] || seen[start] {
            continue;
        }
        seen[start] = true;
        stack.push(start);
        members.clear();
        let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
        while let Some(i) = stack.pop() {
            members.push(i);
            let (x, y) = (i % w, i / w);
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
            for ny in y.saturating_sub(1)..(y + 2).min(h) {
                for nx in x.saturating_sub(1)..(x + 2).min(w) {
                    let j = ny * w + nx;
                    if ink[j] && !seen[j] {
                        seen[j] = true;
                        stack.push(j);
                    }
                }
            }
        }
        let (bw, bh) = (x1 - x0 + 1, y1 - y0 + 1);
        // A ring or rule: large, and almost empty inside its box. Letters are denser than this.
        let sparse_frame = bw >= 30 && bh >= 30 && members.len() * 100 < bw * bh * 18;
        if bw > max_w || bh > max_h || sparse_frame {
            for &i in &members {
                out[i] = false;
            }
            if bw >= 30 && bh >= 30 {
                rings.push(Rect::new(x0 as u32, y0 as u32, bw as u32, bh as u32));
            }
        }
    }
    (out, rings)
}

/// Parses tesseract's TSV output. Columns: level page block par line word left top width height conf text.
pub fn parse_tsv(tsv: &str, roi: Rect, up: u32, pad: u32) -> Vec<Word> {
    let mut words = Vec::new();
    for line in tsv.lines().skip(1) {
        let cols: Vec<&str> = line.splitn(12, '\t').collect();
        if cols.len() < 12 || cols[0] != "5" {
            continue;
        }
        let text = cols[11].trim();
        let conf: f32 = cols[10].parse().unwrap_or(-1.0);
        if text.is_empty() || conf < 0.0 {
            continue;
        }
        let num = |i: usize| cols[i].parse::<f32>().unwrap_or(0.0);
        let to_frame = |v: f32, off: u32| ((v - pad as f32) / up as f32).max(0.0) as u32 + off;
        let x = to_frame(num(6), roi.x);
        let y = to_frame(num(7), roi.y);
        let w = (num(8) / up as f32).ceil() as u32;
        let h = (num(9) / up as f32).ceil() as u32;
        words.push(Word {
            text: text.to_string(),
            rect: Rect::new(x, y, w.max(1), h.max(1)),
            conf,
        });
    }
    words
}

fn fold(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect()
}

/// Edit distance, for the odd misread letter.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let cost = usize::from(ca != *cb);
            cur.push((prev[j] + cost).min(prev[j + 1] + 1).min(cur[j] + 1));
        }
        prev = cur;
    }
    prev[b.len()]
}

/// A token matches when it is equal, or when it is long enough that one misread letter is plausible.
fn token_matches(seen: &str, want: &str) -> bool {
    if seen == want {
        return true;
    }
    let allowed = if want.chars().count() >= 6 { 1 } else { 0 };
    want.chars().count() >= 4 && distance(seen, want) <= allowed
}

/// Finds the phrase as consecutive words (reading order, case and punctuation ignored). Returns the union of the
/// matched boxes and the lowest confidence among them.
pub fn find_phrase(words: &[Word], phrase: &str) -> Option<(Rect, f32)> {
    let want: Vec<String> = phrase
        .split_whitespace()
        .map(fold)
        .filter(|t| !t.is_empty())
        .collect();
    if want.is_empty() || words.len() < want.len() {
        return None;
    }
    for start in 0..=words.len() - want.len() {
        let window = &words[start..start + want.len()];
        if window
            .iter()
            .zip(&want)
            .all(|(w, t)| token_matches(&fold(&w.text), t))
        {
            let rect = window
                .iter()
                .skip(1)
                .fold(window[0].rect, |r, w| r.union(&w.rect));
            let conf = window.iter().map(|w| w.conf).fold(f32::MAX, f32::min);
            return Some((rect, conf));
        }
    }
    None
}

/// Fraction of the expected words that appear anywhere in the read text. Used to confirm long passages.
pub fn fraction_present(words: &[Word], expected: &str) -> f32 {
    let want: Vec<String> = expected
        .split_whitespace()
        .map(fold)
        .filter(|t| !t.is_empty())
        .collect();
    if want.is_empty() {
        return 0.0;
    }
    let seen: Vec<String> = words.iter().map(|w| fold(&w.text)).collect();
    let hit = want
        .iter()
        .filter(|t| seen.iter().any(|s| token_matches(s, t)))
        .count();
    hit as f32 / want.len() as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(text: &str, x: u32) -> Word {
        Word {
            text: text.into(),
            rect: Rect::new(x, 10, 20, 8),
            conf: 90.0,
        }
    }

    #[test]
    fn parses_tsv_word_rows_and_maps_back_to_frame() {
        let tsv = "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n\
                   1\t1\t0\t0\t0\t0\t0\t0\t300\t300\t-1\t\n\
                   5\t1\t1\t1\t1\t1\t30\t36\t60\t30\t95.2\tNew\n\
                   5\t1\t1\t1\t1\t2\t100\t36\t90\t30\t-1\tnoise\n";
        let words = parse_tsv(tsv, Rect::new(100, 50, 200, 100), 3, 12);
        assert_eq!(words.len(), 1);
        assert_eq!(words[0].text, "New");
        // (30 - 12) / 3 = 6 and (36 - 12) / 3 = 8, offset by the crop origin.
        assert_eq!((words[0].rect.x, words[0].rect.y), (106, 58));
    }

    #[test]
    fn phrase_matches_case_insensitively_with_one_misread() {
        let words = vec![w("Take", 0), w("the", 30), w("letter.", 60)];
        assert!(find_phrase(&words, "take the letter").is_some());
        let misread = vec![w("Take", 0), w("the", 30), w("Ietter", 60)];
        assert!(find_phrase(&misread, "take the letter").is_some());
        let short_misread = vec![w("Tabe", 0), w("the", 30), w("letter", 60)];
        assert!(find_phrase(&short_misread, "take the letter").is_none());
        assert!(find_phrase(&words, "journal").is_none());
    }

    #[test]
    fn fraction_counts_expected_words() {
        let words = vec![w("Heron", 0), w("Bridge", 30)];
        let f = fraction_present(&words, "the ferryman at Heron Bridge");
        assert!((f - 0.4).abs() < 1e-6, "{f}");
    }

    #[test]
    fn edit_distance_basics() {
        assert_eq!(distance("kitten", "sitting"), 3);
        assert_eq!(distance("same", "same"), 0);
    }
}
