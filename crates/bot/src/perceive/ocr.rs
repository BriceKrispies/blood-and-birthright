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
    /// Words with the same number were read from one line on screen.
    pub line: u32,
}

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Reads the words inside `roi` (the whole frame when `None`).
///
/// Tesseract's own page layout skips words that sit inside drawn boxes, so the bot finds the lines of text itself
/// (letter-sized strokes that differ from their surroundings, set side by side), cuts each line out tightly, turns it
/// into dark ink on white paper whichever way round it was drawn, and hands tesseract one sheet with a line per row.
/// Borders and card edges are left behind because they are not letter-shaped.
pub fn read(frame: &Frame, roi: Option<Rect>, scratch: &Path) -> Res<Vec<Word>> {
    let roi = roi.unwrap_or(frame.full()).clip(frame.w, frame.h);
    if roi.w < 4 || roi.h < 4 {
        return Ok(Vec::new());
    }
    let crop = frame.crop(roi);
    let gray = crop.gray(crop.full());
    let lines = find_lines(&gray, roi.w as usize, roi.h as usize);
    // The sheets are read side by side.
    let results: Vec<Result<Vec<Word>, String>> = std::thread::scope(|scope| {
        let sheets: Vec<_> = lines
            .chunks(SHEET_ROWS)
            .map(|chunk| {
                let gray = &gray;
                scope.spawn(move || read_sheet(gray, roi, chunk, scratch).map_err(|e| e.to_string()))
            })
            .collect();
        sheets
            .into_iter()
            .map(|h| {
                h.join()
                    .unwrap_or_else(|_| Err("reading a sheet panicked".into()))
            })
            .collect()
    });
    let mut words = Vec::new();
    for r in results {
        words.extend(r?);
    }
    Ok(dedupe(words))
}

/// The most text lines put on one sheet.
const SHEET_ROWS: usize = 90;
/// Height in pixels a line is enlarged or shrunk to before tesseract reads it.
const ROW_H: f32 = 44.0;
const MARGIN: u32 = 24;

/// A line of text candidates inside the region, in region pixels. `light` is true for light letters on a dark ground.
#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub rect: Rect,
    pub light: bool,
    pub parts: u32,
    /// The line without its first shape, when that stands apart: it may be an icon or a key cap, which spoils the
    /// reading of the word beside it.
    pub rest: Option<Rect>,
}

/// Mean of a square window round every pixel, from a summed-area table.
fn local_mean(gray: &[u8], w: usize, h: usize, r: usize) -> Vec<u8> {
    let mut sum = vec![0u32; (w + 1) * (h + 1)];
    for y in 0..h {
        let mut row = 0u32;
        for x in 0..w {
            row += gray[y * w + x] as u32;
            sum[(y + 1) * (w + 1) + x + 1] = sum[y * (w + 1) + x + 1] + row;
        }
    }
    let mut out = vec![0u8; w * h];
    for y in 0..h {
        let (y0, y1) = (y.saturating_sub(r), (y + r + 1).min(h));
        for x in 0..w {
            let (x0, x1) = (x.saturating_sub(r), (x + r + 1).min(w));
            let s = sum[y1 * (w + 1) + x1] + sum[y0 * (w + 1) + x0]
                - sum[y0 * (w + 1) + x1]
                - sum[y1 * (w + 1) + x0];
            out[y * w + x] = (s / ((y1 - y0) * (x1 - x0)) as u32) as u8;
        }
    }
    out
}

/// Boxes of the connected shapes in a mask that could be a letter or a few touching letters.
fn letter_shapes(mask: &[bool], w: usize, h: usize) -> Vec<Rect> {
    let mut seen = vec![false; mask.len()];
    let mut stack = Vec::new();
    let mut out = Vec::new();
    for start in 0..mask.len() {
        if !mask[start] || seen[start] {
            continue;
        }
        seen[start] = true;
        stack.push(start);
        let (mut x0, mut y0, mut x1, mut y1, mut n) = (usize::MAX, usize::MAX, 0, 0, 0usize);
        while let Some(i) = stack.pop() {
            n += 1;
            let (x, y) = (i % w, i / w);
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
            for ny in y.saturating_sub(1)..(y + 2).min(h) {
                for nx in x.saturating_sub(1)..(x + 2).min(w) {
                    let j = ny * w + nx;
                    if mask[j] && !seen[j] {
                        seen[j] = true;
                        stack.push(j);
                    }
                }
            }
        }
        let (bw, bh) = (x1 - x0 + 1, y1 - y0 + 1);
        if (5..=72).contains(&bh) && bw <= (bh * 6).max(24) && n >= 5 {
            out.push((Rect::new(x0 as u32, y0 as u32, bw as u32, bh as u32), n));
        }
    }
    drop_frames(out)
}

/// A button border or a key cap's outline is a thinly drawn shape with other shapes inside it. Letters are not.
fn drop_frames(shapes: Vec<(Rect, usize)>) -> Vec<Rect> {
    shapes
        .iter()
        .filter(|(a, n)| {
            let thin = *n * 100 < (a.w * a.h) as usize * 40;
            let holds = a.h >= 14
                && thin
                && shapes.iter().any(|(b, _)| {
                    b.x > a.x
                        && b.y > a.y
                        && b.x + b.w < a.x + a.w
                        && b.y + b.h < a.y + a.h
                        && b.h * 100 >= a.h * 25
                });
            let hollow = a.w >= 30 && a.h >= 24 && *n * 100 < (a.w * a.h) as usize * 16;
            !holds && !hollow
        })
        .map(|(a, _)| *a)
        .collect()
}

/// Joins shapes of like height that stand side by side into lines.
fn join_lines(mut shapes: Vec<Rect>, light: bool) -> Vec<Line> {
    shapes.sort_by_key(|r| (r.x, r.y));
    let mut lines: Vec<Line> = Vec::new();
    // The shape last added to each line: a new one is measured against its neighbour, not the whole line.
    let mut ends: Vec<Rect> = Vec::new();
    for s in shapes {
        let mut best: Option<(usize, i64)> = None;
        for (i, l) in lines.iter().enumerate() {
            let a = ends[i];
            let gap = s.x as i64 - (l.rect.x + l.rect.w) as i64;
            let overlap = (a.y + a.h).min(s.y + s.h) as i64 - a.y.max(s.y) as i64;
            let (hi, lo) = (a.h.max(s.h), a.h.min(s.h));
            let like = hi * 10 <= lo * 24 && overlap * 2 >= lo as i64;
            if like
                && gap <= (lo as i64 * 8 / 10).max(5)
                && gap > -(hi as i64)
                && best.is_none_or(|b| gap < b.1)
            {
                best = Some((i, gap));
            }
        }
        match best {
            Some((i, gap)) => {
                if lines[i].rest.is_none() && lines[i].parts <= 4 && gap >= 6 {
                    lines[i].rest = Some(s);
                } else if let Some(rest) = lines[i].rest {
                    lines[i].rest = Some(rest.union(&s));
                }
                lines[i].rect = lines[i].rect.union(&s);
                lines[i].parts += 1;
                ends[i] = s;
            }
            None => {
                lines.push(Line {
                    rect: s,
                    light,
                    parts: 1,
                    rest: None,
                });
                ends.push(s);
            }
        }
    }
    lines.retain(|l| {
        let r = l.rect;
        (8..=80).contains(&r.h) && r.w >= 8 && (l.parts >= 3 || (r.w * 10 >= r.h * 12 && r.h >= 9))
    });
    lines
}

/// Every candidate line of text in a grey picture, top to bottom.
pub fn find_lines(gray: &[u8], w: usize, h: usize) -> Vec<Line> {
    const STEP: i16 = 24;
    let mean = local_mean(gray, w, h, 9);
    let mut lines = Vec::new();
    for light in [true, false] {
        let mask: Vec<bool> = gray
            .iter()
            .zip(&mean)
            .map(|(&g, &m)| {
                let d = g as i16 - m as i16;
                if light { d > STEP } else { d < -STEP }
            })
            .collect();
        for line in join_lines(letter_shapes(&mask, w, h), light) {
            if let Some(rest) = line.rest
                && rest.h >= 8
                && rest.w * 10 >= rest.h * 12
            {
                lines.push(Line {
                    rect: rest,
                    rest: None,
                    ..line
                });
            }
            lines.push(line);
        }
    }
    lines.sort_by_key(|l| (l.rect.y + l.rect.h / 2, l.rect.x));
    lines
}

/// The line cut out, enlarged, as dark ink on white.
fn row_image(gray: &[u8], w: u32, h: u32, line: &Line) -> (image::GrayImage, f32, Rect) {
    let pad = (line.rect.h / 5).clamp(2, 6);
    let r = Rect::new(
        line.rect.x.saturating_sub(pad),
        line.rect.y.saturating_sub(pad),
        line.rect.w + 2 * pad,
        line.rect.h + 2 * pad,
    )
    .clip(w, h);
    let mut px = Vec::with_capacity((r.w * r.h) as usize);
    for y in r.y..r.y + r.h {
        for x in r.x..r.x + r.w {
            let g = gray[(y * w + x) as usize];
            px.push(if line.light { 255 - g } else { g });
        }
    }
    let mut sorted = px.clone();
    sorted.sort_unstable();
    // Paper is the common shade, ink the darkest few pixels.
    let ink = sorted[sorted.len() / 25] as f32;
    let paper = (sorted[sorted.len() * 7 / 10] as f32).max(ink + 30.0);
    let (lo, hi) = (ink + (paper - ink) * 0.15, paper - (paper - ink) * 0.2);
    for p in &mut px {
        *p = (((*p as f32 - lo) / (hi - lo).max(1.0)).clamp(0.0, 1.0) * 255.0) as u8;
    }
    let img = image::GrayImage::from_raw(r.w, r.h, px).unwrap_or_else(|| image::GrayImage::new(r.w, r.h));
    let scale = (ROW_H / r.h as f32).clamp(0.8, 4.0);
    let big = image::imageops::resize(
        &img,
        ((r.w as f32 * scale) as u32).max(1),
        ((r.h as f32 * scale) as u32).max(1),
        image::imageops::FilterType::CatmullRom,
    );
    (big, scale, r)
}

/// One tesseract pass over a sheet of lines.
fn read_sheet(gray: &[u8], roi: Rect, lines: &[Line], scratch: &Path) -> Res<Vec<Word>> {
    if lines.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<_> = lines.iter().map(|l| row_image(gray, roi.w, roi.h, l)).collect();
    let width = rows.iter().map(|r| r.0.width()).max().unwrap_or(1) + 2 * MARGIN;
    let height = rows.iter().map(|r| r.0.height() + MARGIN).sum::<u32>() + MARGIN;
    let mut sheet = image::GrayImage::from_pixel(width, height, image::Luma([255]));
    let mut tops = Vec::with_capacity(rows.len());
    let mut y = MARGIN;
    for (img, _, _) in &rows {
        image::imageops::replace(&mut sheet, img, MARGIN as i64, y as i64);
        tops.push(y);
        y += img.height() + MARGIN;
    }
    std::fs::create_dir_all(scratch)?;
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let input = scratch.join(format!("ocr-{}-{n}.pgm", std::process::id()));
    let mut bytes = format!("P5\n{width} {height}\n255\n").into_bytes();
    bytes.extend_from_slice(sheet.as_raw());
    std::fs::write(&input, bytes)?;
    let out = Command::new("timeout")
        .args(["60", "tesseract"])
        .arg(&input)
        .args(["stdout", "--psm", "6", "tsv"])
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
    let sheet_words = parse_tsv(
        &String::from_utf8_lossy(&out.stdout),
        Rect::new(0, 0, width, height),
        1,
        0,
    );
    let mut words = Vec::new();
    for word in sheet_words {
        let mid = word.rect.y + word.rect.h / 2;
        let Some(row) = tops.iter().rposition(|&t| t <= mid + MARGIN / 2) else {
            continue;
        };
        let (_, scale, r) = &rows[row];
        let back = |v: u32| (v as f32 / scale) as u32;
        let x = roi.x + r.x + back(word.rect.x.saturating_sub(MARGIN));
        let rect = Rect::new(x, roi.y + r.y, back(word.rect.w).max(1), r.h.max(1));
        words.push(Word {
            rect,
            line: row as u32,
            ..word
        });
    }
    words.sort_by_key(|w| (w.line, w.rect.x));
    // Line numbers must stay distinct between sheets.
    let base = n as u32 * 1000;
    for w in &mut words {
        w.line += base;
    }
    Ok(words)
}

/// Both polarities see the edges of the same letters. Where two readings cover the same spot the surer line is kept.
fn dedupe(words: Vec<Word>) -> Vec<Word> {
    let score = |line: u32| -> f32 {
        words
            .iter()
            .filter(|w| w.line == line && w.conf > 40.0)
            .map(|w| w.conf * w.text.chars().filter(|c| c.is_alphanumeric()).count() as f32)
            .sum()
    };
    let mut ids: Vec<u32> = words.iter().map(|w| w.line).collect();
    ids.dedup();
    let mut ranked: Vec<(u32, f32)> = ids.iter().map(|&l| (l, score(l))).collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut kept: Vec<Word> = Vec::new();
    for (line, _) in ranked {
        let fresh: Vec<Word> = words
            .iter()
            .filter(|w| w.line == line)
            .filter(|w| !kept.iter().any(|k| k.line != line && overlaps(&k.rect, &w.rect)))
            .cloned()
            .collect();
        kept.extend(fresh);
    }
    kept.sort_by_key(|w| (w.rect.y + w.rect.h / 2, w.line, w.rect.x));
    kept
}

fn overlaps(a: &Rect, b: &Rect) -> bool {
    let w = (a.x + a.w).min(b.x + b.w).saturating_sub(a.x.max(b.x));
    let h = (a.y + a.h).min(b.y + b.h).saturating_sub(a.y.max(b.y));
    (w * h) * 2 > (a.w * a.h).min(b.w * b.h)
}

/// The words joined back into the lines they were read from.
pub fn text_lines(words: &[Word]) -> Vec<Word> {
    let mut lines: Vec<Word> = Vec::new();
    for w in words {
        match lines.iter_mut().find(|l| l.line == w.line) {
            Some(l) => {
                l.text.push(' ');
                l.text.push_str(&w.text);
                l.rect = l.rect.union(&w.rect);
                l.conf = l.conf.min(w.conf);
            }
            None => lines.push(w.clone()),
        }
    }
    lines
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
            line: 0,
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

/// Finds the phrase as consecutive words of one line (case and punctuation ignored), also when tesseract has run
/// two words together or split one. Returns the union of the matched boxes and the lowest confidence among them.
pub fn find_phrase(words: &[Word], phrase: &str) -> Option<(Rect, f32)> {
    let want: Vec<String> = phrase
        .split_whitespace()
        .map(fold)
        .filter(|t| !t.is_empty())
        .collect();
    if want.is_empty() {
        return None;
    }
    let joined: String = want.concat();
    for start in 0..words.len() {
        let line = words[start].line;
        let mut read = String::new();
        for (n, w) in words[start..].iter().enumerate() {
            if w.line != line {
                break;
            }
            read.push_str(&fold(&w.text));
            let each = n + 1 == want.len()
                && words[start..=start + n]
                    .iter()
                    .zip(&want)
                    .all(|(w, t)| token_matches(&fold(&w.text), t));
            // Stray marks of punctuation add nothing to `read`, so the first word must itself carry letters.
            if each || (read == joined && !fold(&words[start].text).is_empty()) {
                let window = &words[start..=start + n];
                let rect = window
                    .iter()
                    .skip(1)
                    .fold(window[0].rect, |r, w| r.union(&w.rect));
                let conf = window.iter().map(|w| w.conf).fold(f32::MAX, f32::min);
                return Some((rect, conf));
            }
            if read.len() > joined.len() {
                break;
            }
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
            line: 0,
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
    fn phrase_stays_on_one_line_and_allows_run_together_words() {
        let mut close = w("Close", 500);
        let mut journal = w("Journal", 300);
        journal.line = 1;
        assert!(find_phrase(&[close.clone(), journal.clone()], "close journal").is_none());
        close.line = 1;
        journal.line = 1;
        assert!(find_phrase(&[close, journal], "close journal").is_some());
        assert!(find_phrase(&[w("Yes,", 0), w("goon", 40)], "Yes, go on").is_some());
    }

    #[test]
    fn fraction_counts_expected_words() {
        let words = vec![w("Heron", 0), w("Bridge", 30)];
        let f = fraction_present(&words, "the ferryman at Heron Bridge");
        assert!((f - 0.4).abs() < 1e-6, "{f}");
    }

    #[test]
    fn a_line_inside_a_drawn_box_is_found_without_the_box() {
        let (w, h) = (200usize, 80usize);
        let mut gray = vec![30u8; w * h];
        let mut fill = |x0: usize, y0: usize, bw: usize, bh: usize| {
            for y in y0..y0 + bh {
                for x in x0..x0 + bw {
                    gray[y * w + x] = 220;
                }
            }
        };
        // A two pixel border, and four upright strokes side by side inside it.
        fill(20, 15, 160, 2);
        fill(20, 63, 160, 2);
        fill(20, 15, 2, 50);
        fill(178, 15, 2, 50);
        for i in 0..4 {
            fill(70 + i * 10, 32, 5, 14);
        }
        let lines = find_lines(&gray, w, h);
        // The strokes make one line of light ink, and nothing found is as large as the border.
        assert!(
            lines
                .iter()
                .any(|l| l.light && l.rect == Rect::new(70, 32, 35, 14)),
            "{lines:?}"
        );
        assert!(lines.iter().all(|l| l.rect.w < 100), "{lines:?}");
    }

    #[test]
    fn edit_distance_basics() {
        assert_eq!(distance("kitten", "sitting"), 3);
        assert_eq!(distance("same", "same"), 0);
    }
}
