//! Captured pixels. A frame is an RGB image plus the time it was taken; nothing else about the game reaches the bot.

use crate::Res;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl Rect {
    pub fn new(x: u32, y: u32, w: u32, h: u32) -> Rect {
        Rect { x, y, w, h }
    }

    pub fn center(&self) -> Point {
        Point {
            x: (self.x + self.w / 2) as i32,
            y: (self.y + self.h / 2) as i32,
        }
    }

    /// Smallest rectangle containing both.
    pub fn union(&self, other: &Rect) -> Rect {
        let x0 = self.x.min(other.x);
        let y0 = self.y.min(other.y);
        let x1 = (self.x + self.w).max(other.x + other.w);
        let y1 = (self.y + self.h).max(other.y + other.h);
        Rect::new(x0, y0, x1 - x0, y1 - y0)
    }

    /// Rectangle clipped to a frame of the given size.
    pub fn clip(&self, w: u32, h: u32) -> Rect {
        let x = self.x.min(w);
        let y = self.y.min(h);
        Rect::new(x, y, self.w.min(w - x), self.h.min(h - y))
    }
}

/// A point in frame pixels, measured from the top left of the captured picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Debug)]
pub struct Frame {
    pub w: u32,
    pub h: u32,
    /// Row-major RGB, three bytes a pixel.
    pub rgb: Vec<u8>,
    /// Milliseconds since the run started.
    pub t_ms: u64,
}

impl Frame {
    pub fn new(w: u32, h: u32, rgb: Vec<u8>, t_ms: u64) -> Res<Frame> {
        if rgb.len() != (w as usize) * (h as usize) * 3 {
            return Err(format!("frame {w}x{h} has {} bytes, expected {}", rgb.len(), w * h * 3).into());
        }
        Ok(Frame { w, h, rgb, t_ms })
    }

    pub fn from_png(bytes: &[u8], t_ms: u64) -> Res<Frame> {
        let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)?.to_rgb8();
        let (w, h) = img.dimensions();
        Frame::new(w, h, img.into_raw(), t_ms)
    }

    pub fn to_png(&self) -> Res<Vec<u8>> {
        let mut out = Vec::new();
        let img = image::RgbImage::from_raw(self.w, self.h, self.rgb.clone()).ok_or("bad frame buffer")?;
        img.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)?;
        Ok(out)
    }

    pub fn image(&self) -> Res<image::RgbImage> {
        image::RgbImage::from_raw(self.w, self.h, self.rgb.clone()).ok_or_else(|| "bad frame buffer".into())
    }

    pub fn full(&self) -> Rect {
        Rect::new(0, 0, self.w, self.h)
    }

    pub fn pixel(&self, x: u32, y: u32) -> [u8; 3] {
        let i = ((y * self.w + x) * 3) as usize;
        [self.rgb[i], self.rgb[i + 1], self.rgb[i + 2]]
    }

    /// Luminance 0..=255 for every pixel, row-major.
    pub fn gray(&self, roi: Rect) -> Vec<u8> {
        let roi = roi.clip(self.w, self.h);
        let mut out = Vec::with_capacity((roi.w * roi.h) as usize);
        for y in roi.y..roi.y + roi.h {
            for x in roi.x..roi.x + roi.w {
                let [r, g, b] = self.pixel(x, y);
                out.push(((r as u32 * 299 + g as u32 * 587 + b as u32 * 114) / 1000) as u8);
            }
        }
        out
    }

    pub fn crop(&self, roi: Rect) -> Frame {
        let roi = roi.clip(self.w, self.h);
        let mut rgb = Vec::with_capacity((roi.w * roi.h * 3) as usize);
        for y in roi.y..roi.y + roi.h {
            let start = ((y * self.w + roi.x) * 3) as usize;
            rgb.extend_from_slice(&self.rgb[start..start + (roi.w * 3) as usize]);
        }
        Frame {
            w: roi.w,
            h: roi.h,
            rgb,
            t_ms: self.t_ms,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_round_trip_keeps_pixels() {
        let mut rgb = vec![0u8; 4 * 3 * 3];
        rgb[0..3].copy_from_slice(&[200, 10, 30]);
        let f = Frame::new(4, 3, rgb.clone(), 7).unwrap();
        let back = Frame::from_png(&f.to_png().unwrap(), 9).unwrap();
        assert_eq!((back.w, back.h), (4, 3));
        assert_eq!(back.rgb, rgb);
        assert_eq!(back.t_ms, 9);
    }

    #[test]
    fn wrong_buffer_size_is_rejected() {
        assert!(Frame::new(2, 2, vec![0; 5], 0).is_err());
    }

    #[test]
    fn union_and_clip() {
        let a = Rect::new(1, 1, 4, 4);
        let b = Rect::new(3, 0, 10, 2);
        assert_eq!(a.union(&b), Rect::new(1, 0, 12, 5));
        assert_eq!(Rect::new(8, 8, 10, 10).clip(10, 10), Rect::new(8, 8, 2, 2));
    }
}
