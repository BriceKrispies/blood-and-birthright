//! What the bot can tell from pixels: text (OCR), icons (template matching), colours and frame changes.

pub mod ocr;

use crate::frame::{Frame, Rect};
use image::imageops::FilterType;

/// A place where a template was found, with its normalised cross-correlation (1.0 is identical).
#[derive(Clone, Copy, Debug)]
pub struct TemplateHit {
    pub rect: Rect,
    pub score: f32,
}

/// Searches `roi` for `tpl` at each of `scales` by normalised cross-correlation on luminance. `step` skips
/// positions to bound the cost; the caller chooses a region small enough to run every tick.
pub fn match_template(
    frame: &Frame,
    roi: Rect,
    tpl: &Frame,
    scales: &[f32],
    step: u32,
) -> Option<TemplateHit> {
    let roi = roi.clip(frame.w, frame.h);
    let scene = frame.gray(roi);
    let (sw, sh) = (roi.w as usize, roi.h as usize);
    let mut best: Option<TemplateHit> = None;
    let step = step.max(1) as usize;
    for &scale in scales {
        let tw = ((tpl.w as f32) * scale).round().max(2.0) as u32;
        let th = ((tpl.h as f32) * scale).round().max(2.0) as u32;
        if tw as usize > sw || th as usize > sh {
            continue;
        }
        let small = image::imageops::resize(&tpl.image().ok()?, tw, th, FilterType::Triangle);
        let t: Vec<f32> = small.pixels().map(|p| luma(p.0)).collect();
        let n = t.len() as f32;
        let t_mean = t.iter().sum::<f32>() / n;
        let t_centered: Vec<f32> = t.iter().map(|v| v - t_mean).collect();
        let t_norm = t_centered.iter().map(|v| v * v).sum::<f32>().sqrt();
        if t_norm < 1e-3 {
            continue;
        }
        for y in (0..=sh - th as usize).step_by(step) {
            for x in (0..=sw - tw as usize).step_by(step) {
                let mut sum = 0.0f32;
                let mut sq = 0.0f32;
                for ty in 0..th as usize {
                    let row = (y + ty) * sw + x;
                    for tx in 0..tw as usize {
                        let v = scene[row + tx] as f32;
                        sum += v;
                        sq += v * v;
                    }
                }
                let mean = sum / n;
                let var = (sq - n * mean * mean).max(0.0).sqrt();
                if var < 1e-3 {
                    continue;
                }
                let mut dot = 0.0f32;
                for ty in 0..th as usize {
                    let row = (y + ty) * sw + x;
                    for tx in 0..tw as usize {
                        dot += (scene[row + tx] as f32 - mean) * t_centered[ty * tw as usize + tx];
                    }
                }
                let score = dot / (var * t_norm);
                if best.is_none_or(|b| score > b.score) {
                    best = Some(TemplateHit {
                        rect: Rect::new(roi.x + x as u32, roi.y + y as u32, tw, th),
                        score,
                    });
                }
            }
        }
    }
    best
}

fn luma(p: [u8; 3]) -> f32 {
    (p[0] as f32 * 299.0 + p[1] as f32 * 587.0 + p[2] as f32 * 114.0) / 1000.0
}

/// Mean colour of a region.
pub fn mean_color(frame: &Frame, roi: Rect) -> [u8; 3] {
    let roi = roi.clip(frame.w, frame.h);
    let mut acc = [0u64; 3];
    let mut n = 0u64;
    for y in roi.y..roi.y + roi.h {
        for x in roi.x..roi.x + roi.w {
            let p = frame.pixel(x, y);
            for c in 0..3 {
                acc[c] += p[c] as u64;
            }
            n += 1;
        }
    }
    if n == 0 {
        return [0; 3];
    }
    [(acc[0] / n) as u8, (acc[1] / n) as u8, (acc[2] / n) as u8]
}

/// Bounding box and count of pixels within `tol` of a colour, when there are at least `min_pixels` of them.
pub fn find_color(
    frame: &Frame,
    roi: Rect,
    target: [u8; 3],
    tol: u8,
    min_pixels: u32,
) -> Option<(Rect, u32)> {
    let roi = roi.clip(frame.w, frame.h);
    let (mut x0, mut y0, mut x1, mut y1, mut count) = (u32::MAX, u32::MAX, 0u32, 0u32, 0u32);
    for y in roi.y..roi.y + roi.h {
        for x in roi.x..roi.x + roi.w {
            let p = frame.pixel(x, y);
            let close = (0..3).all(|c| p[c].abs_diff(target[c]) <= tol);
            if close {
                count += 1;
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
    }
    if count < min_pixels.max(1) {
        return None;
    }
    Some((Rect::new(x0, y0, x1 - x0 + 1, y1 - y0 + 1), count))
}

/// Mean absolute luminance difference between two frames of the same size, sampled on a grid. 0 means identical.
pub fn change_score(a: &Frame, b: &Frame) -> f32 {
    if a.w != b.w || a.h != b.h {
        return f32::MAX;
    }
    let mut total = 0.0f32;
    let mut n = 0u32;
    let stride = 4;
    for y in (0..a.h).step_by(stride) {
        for x in (0..a.w).step_by(stride) {
            total += (luma(a.pixel(x, y)) - luma(b.pixel(x, y))).abs();
            n += 1;
        }
    }
    if n == 0 { 0.0 } else { total / n as f32 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene_with_patch(at: (u32, u32), patch: &Frame) -> Frame {
        let (w, h) = (80u32, 60u32);
        let mut rgb = vec![30u8; (w * h * 3) as usize];
        for y in 0..patch.h {
            for x in 0..patch.w {
                let dst = (((at.1 + y) * w + at.0 + x) * 3) as usize;
                let src = patch.pixel(x, y);
                rgb[dst..dst + 3].copy_from_slice(&src);
            }
        }
        Frame::new(w, h, rgb, 0).unwrap()
    }

    fn patch() -> Frame {
        let mut rgb = Vec::new();
        for y in 0..10u32 {
            for x in 0..12u32 {
                let v = if (x / 3 + y / 3) % 2 == 0 { 230 } else { 90 };
                rgb.extend_from_slice(&[v, 200 - v / 2, v / 3]);
            }
        }
        Frame::new(12, 10, rgb, 0).unwrap()
    }

    #[test]
    fn template_is_found_where_it_was_drawn() {
        let p = patch();
        let scene = scene_with_patch((37, 21), &p);
        let hit = match_template(&scene, scene.full(), &p, &[1.0], 1).unwrap();
        assert_eq!((hit.rect.x, hit.rect.y), (37, 21));
        assert!(hit.score > 0.99, "{}", hit.score);
    }

    #[test]
    fn colour_search_returns_its_box() {
        let f = Frame::new(4, 4, [[0u8, 0, 0]; 16].concat(), 0).unwrap();
        let mut f = f;
        let i = ((2 * 4 + 1) * 3) as usize;
        f.rgb[i..i + 3].copy_from_slice(&[255, 0, 0]);
        let (r, n) = find_color(&f, f.full(), [250, 5, 5], 10, 1).unwrap();
        assert_eq!((r, n), (Rect::new(1, 2, 1, 1), 1));
        assert!(find_color(&f, f.full(), [250, 5, 5], 10, 2).is_none());
        assert_eq!(mean_color(&f, f.full())[0], (255 / 16) as u8);
    }

    #[test]
    fn change_score_is_zero_for_identical_frames() {
        let p = patch();
        assert_eq!(change_score(&p, &p), 0.0);
        let mut q = p.clone();
        q.rgb.iter_mut().for_each(|v| *v = v.saturating_add(60));
        assert!(change_score(&p, &q) > 10.0);
    }
}
