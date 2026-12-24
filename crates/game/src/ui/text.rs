//! Text: Alegreya from embedded bytes, shaped and kerned by cosmic-text, rasterised into a glyph atlas.
//!
//! Layout runs in device pixels so glyphs are rasterised at the size they are shown; positions are
//! converted back to dp for the draw list.
use super::draw::{Color, DrawList, Rect};
use cosmic_text::{
    Attrs, Buffer, CacheKey, Family, FeatureTag, FontFeatures, FontSystem, Metrics, Shaping, Style,
    SwashCache, Weight, fontdb,
};
use glam::Vec2;
use std::collections::HashMap;

const FONT_FAMILY: &str = "Alegreya";

/// The glyph atlas. An RGBA8 texture whose texels are white with the glyph coverage in alpha, so the
/// vertex colour tints it. Texel (0,0)..(2,2) is solid white and serves every untextured shape.
pub struct Atlas {
    pub size: u32,
    pub pixels: Vec<u8>,
    /// Set when pixels changed since the renderer last uploaded them.
    pub dirty: bool,
    /// A glyph found no room. The interface then starts the atlas afresh and draws the frame again.
    pub full: bool,
    cx: u32,
    cy: u32,
    row: u32,
    slots: HashMap<CacheKey, Option<Slot>>,
}

#[derive(Clone, Copy, Debug)]
struct Slot {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    left: i32,
    top: i32,
}

impl Atlas {
    pub fn new(size: u32) -> Self {
        let mut a = Atlas {
            size,
            pixels: vec![0; (size * size * 4) as usize],
            dirty: true,
            full: false,
            cx: 0,
            cy: 0,
            row: 0,
            slots: HashMap::new(),
        };
        for y in 0..2 {
            for x in 0..2 {
                let i = ((y * size + x) * 4) as usize;
                a.pixels[i..i + 4].copy_from_slice(&[255, 255, 255, 255]);
            }
        }
        a.cx = 3;
        a.row = 2;
        a
    }

    /// Puts a picture in, straight-alpha RGBA, and gives the corner it lies at. None when there is no room.
    pub fn insert(&mut self, pixels: &[u8], w: u32, h: u32) -> Option<(u32, u32)> {
        let (x, y) = self.pack(w, h)?;
        for (row, line) in pixels.chunks_exact(w as usize * 4).enumerate() {
            let at = ((y as usize + row) * self.size as usize + x as usize) * 4;
            self.pixels[at..at + line.len()].copy_from_slice(line);
        }
        self.dirty = true;
        Some((x, y))
    }

    /// Centre of the white texel, in normalised texture coordinates.
    pub fn white_uv(&self) -> [f32; 2] {
        let s = self.size as f32;
        [1.0 / s, 1.0 / s]
    }

    fn pack(&mut self, w: u32, h: u32) -> Option<(u32, u32)> {
        if self.cx + w + 1 > self.size {
            self.cx = 0;
            self.cy += self.row + 1;
            self.row = 0;
        }
        if self.cy + h + 1 > self.size {
            self.full = true;
            return None;
        }
        let at = (self.cx, self.cy);
        self.cx += w + 1;
        self.row = self.row.max(h);
        Some(at)
    }

    fn slot(&mut self, key: CacheKey, img: Option<cosmic_text::SwashImage>) -> Option<Slot> {
        if let Some(s) = self.slots.get(&key) {
            return *s;
        }
        let slot = img.and_then(|img| {
            let (w, h) = (img.placement.width, img.placement.height);
            if w == 0 || h == 0 {
                return None;
            }
            let (x, y) = self.pack(w, h)?;
            let per = match img.content {
                cosmic_text::SwashContent::Mask => 1,
                _ => 4,
            };
            for row in 0..h {
                for col in 0..w {
                    let src = ((row * w + col) * per) as usize;
                    let a = if per == 1 {
                        img.data[src]
                    } else {
                        img.data[src + 3]
                    };
                    let dst = (((y + row) * self.size + x + col) * 4) as usize;
                    self.pixels[dst..dst + 4].copy_from_slice(&[255, 255, 255, a]);
                }
            }
            self.dirty = true;
            Some(Slot {
                x,
                y,
                w,
                h,
                left: img.placement.left,
                top: img.placement.top,
            })
        });
        self.slots.insert(key, slot);
        slot
    }

    pub fn glyph_count(&self) -> usize {
        self.slots.len()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Regular,
    Italic,
    Medium,
    Bold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// Size is in dp, already scaled by the player's text setting.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStyle {
    pub size: f32,
    pub face: Face,
    pub color: Color,
    pub align: Align,
}

impl TextStyle {
    pub fn new(size: f32, face: Face, color: Color) -> Self {
        TextStyle {
            size,
            face,
            color,
            align: Align::Left,
        }
    }
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }
}

struct LaidLine {
    width: f32,
    glyphs: Vec<(CacheKey, f32, f32)>,
}

/// A paragraph shaped for a given width, in device pixels.
pub struct Laid {
    lines: Vec<LaidLine>,
    pub width: f32,
    pub height: f32,
    px_per_dp: f32,
}

pub struct TextSystem {
    fonts: FontSystem,
    swash: SwashCache,
    pub atlas: Atlas,
    px_per_dp: f32,
}

static REG: &[u8] = include_bytes!("../../../../assets/fonts/Alegreya_400Regular.ttf");
static ITA: &[u8] = include_bytes!("../../../../assets/fonts/Alegreya_400Regular_Italic.ttf");
static MED: &[u8] = include_bytes!("../../../../assets/fonts/Alegreya_500Medium.ttf");
static BOLD: &[u8] = include_bytes!("../../../../assets/fonts/Alegreya_700Bold.ttf");

impl Default for TextSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl TextSystem {
    pub fn new() -> Self {
        let mut db = fontdb::Database::new();
        for data in [REG, ITA, MED, BOLD] {
            db.load_font_data(data.to_vec());
        }
        TextSystem {
            fonts: FontSystem::new_with_locale_and_db("en-GB".into(), db),
            swash: SwashCache::new(),
            atlas: Atlas::new(2048),
            px_per_dp: 1.0,
        }
    }

    pub fn set_px_per_dp(&mut self, v: f32) {
        self.px_per_dp = v.max(0.1);
    }

    fn attrs(face: Face, column: bool) -> Attrs<'static> {
        // Figures of one height, so that a nought is not read as a letter; in a column, of one width too.
        let mut figures = FontFeatures::new();
        figures.enable(FeatureTag::new(b"lnum"));
        if column {
            figures.enable(FeatureTag::new(b"tnum"));
        }
        let a = Attrs::new()
            .family(Family::Name(FONT_FAMILY))
            .font_features(figures);
        match face {
            Face::Regular => a,
            Face::Italic => a.style(Style::Italic),
            Face::Medium => a.weight(Weight(500)),
            Face::Bold => a.weight(Weight::BOLD),
        }
    }

    /// Shapes `text` at `style`, wrapped to `max_w` dp when given.
    pub fn layout(&mut self, text: &str, style: &TextStyle, max_w: Option<f32>) -> Laid {
        let ppdp = self.px_per_dp;
        let size_px = (style.size * ppdp).max(1.0);
        let line_px = (size_px * 1.28).ceil();
        let mut buf = Buffer::new(&mut self.fonts, Metrics::new(size_px, line_px));
        let width_px = max_w.map(|w| (w * ppdp).max(1.0));
        buf.set_size(width_px, None);
        // What is set against the right edge is set in a column.
        let attrs = Self::attrs(style.face, style.align == Align::Right);
        buf.set_text(text, &attrs, Shaping::Advanced, None);
        buf.shape_until_scroll(&mut self.fonts, false);
        let mut lines = Vec::new();
        let mut width: f32 = 0.0;
        for run in buf.layout_runs() {
            let mut glyphs = Vec::with_capacity(run.glyphs.len());
            let mut line_w: f32 = 0.0;
            for g in run.glyphs {
                let pg = g.physical((0.0, 0.0), 1.0);
                glyphs.push((pg.cache_key, pg.x as f32, run.line_y + pg.y as f32));
                line_w = line_w.max(g.x + g.w);
            }
            width = width.max(line_w);
            lines.push(LaidLine {
                width: line_w,
                glyphs,
            });
        }
        let height = (lines.len() as f32) * line_px;
        Laid {
            lines,
            width: width / ppdp,
            height: height / ppdp,
            px_per_dp: ppdp,
        }
    }

    /// Size in dp of `text` at `style` wrapped to `max_w`.
    pub fn measure(&mut self, text: &str, style: &TextStyle, max_w: Option<f32>) -> Vec2 {
        let l = self.layout(text, style, max_w);
        Vec2::new(l.width, l.height)
    }

    /// Draws shaped text with its top-left corner at `pos` (dp). `block_w` is the width that
    /// alignment is measured against (dp); pass `None` to use the paragraph's own width.
    /// Returns the drawn size in dp.
    pub fn draw(
        &mut self,
        list: &mut DrawList,
        pos: Vec2,
        laid: &Laid,
        style: &TextStyle,
        block_w: Option<f32>,
    ) -> Vec2 {
        let ppdp = laid.px_per_dp;
        let block = block_w.unwrap_or(laid.width) * ppdp;
        for line in &laid.lines {
            // Line widths and the block are both in device pixels.
            let x_off = match style.align {
                Align::Left => 0.0,
                Align::Center => (block - line.width).max(0.0) * 0.5,
                Align::Right => (block - line.width).max(0.0),
            };
            for &(key, gx, gy) in &line.glyphs {
                let slot = match self.atlas.slots.get(&key) {
                    Some(s) => *s,
                    None => {
                        let img = self.swash.get_image(&mut self.fonts, key).clone();
                        self.atlas.slot(key, img)
                    }
                };
                let Some(s) = slot else { continue };
                // gy is the baseline in paragraph pixels; the bitmap hangs `top` above it.
                let x = x_off + gx + s.left as f32;
                let y = gy - s.top as f32;
                let r = Rect::new(
                    pos.x + x / ppdp,
                    pos.y + y / ppdp,
                    s.w as f32 / ppdp,
                    s.h as f32 / ppdp,
                );
                let size = self.atlas.size as f32;
                let uv = (
                    Vec2::new(s.x as f32 / size, s.y as f32 / size),
                    Vec2::new((s.x + s.w) as f32 / size, (s.y + s.h) as f32 / size),
                );
                list.quad_uv(r, uv, style.color);
            }
        }
        Vec2::new(block / ppdp, laid.height)
    }

    /// Lays out and draws in one step.
    pub fn text(
        &mut self,
        list: &mut DrawList,
        pos: Vec2,
        text: &str,
        style: &TextStyle,
        max_w: Option<f32>,
    ) -> Vec2 {
        let laid = self.layout(text, style, max_w);
        let block = max_w.or(Some(laid.width));
        self.draw(list, pos, &laid, style, block)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tallest and shortest of the ten figures as drawn, and whether all have one width.
    #[test]
    fn a_nought_stands_as_tall_as_the_other_figures_and_columns_line_up() {
        let mut text = TextSystem::new();
        for face in [Face::Regular, Face::Italic, Face::Medium, Face::Bold] {
            let mut st = TextStyle::new(40.0, face, Color::NONE);
            let height = |text: &mut TextSystem, s: &str, st: &TextStyle| {
                let laid = text.layout(s, st, None);
                let mut list = DrawList::new(1.0, [0.0, 0.0]);
                text.draw(&mut list, Vec2::ZERO, &laid, st, None);
                let ys = list.vertices.iter().map(|v| v.pos[1]);
                let top = ys.clone().fold(f32::MAX, f32::min);
                ys.fold(f32::MIN, f32::max) - top
            };
            let (nought, one, o) = (
                height(&mut text, "0", &st),
                height(&mut text, "1", &st),
                height(&mut text, "o", &st),
            );
            assert!(
                (nought - one).abs() <= 2.0 && nought > o + 4.0,
                "{face:?}: {nought} {one} {o}"
            );
            st.align = Align::Right;
            let ones = text.measure("1111", &st, None).x;
            let noughts = text.measure("0000", &st, None).x;
            assert!((ones - noughts).abs() < 0.5, "{face:?}: {ones} {noughts}");
        }
    }
}
