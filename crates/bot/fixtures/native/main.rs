//! Throwaway harness fixture: a plain X11 window with the same three screens as the web fixture. It proves the
//! bot's desktop backend, not the game. It paints its own framebuffer with fontdue and puts it on the window.
//!
//! Usage: bb-fixture-native [--nocard] [--font PATH]

use fontdue::{Font, FontSettings};
use std::time::{Duration, Instant};
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    AtomEnum, ConnectionExt, CreateGCAux, CreateWindowAux, EventMask, ImageFormat, PropMode, WindowClass,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

const W: u32 = 960;
const H: u32 = 640;
const LETTER: &str = "Brother, the ferryman at Heron Bridge keeps the ledger. Come before the vote.";
const TITLE: &str = "Blood & Birthright (fixture)";

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Title,
    Street,
    Journal,
}

#[derive(Clone, Copy)]
struct Rect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

impl Rect {
    fn hit(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

struct Canvas {
    px: Vec<u32>,
    font: Font,
}

impl Canvas {
    fn fill(&mut self, r: &Rect, rgb: u32) {
        for y in r.y.max(0)..(r.y + r.h).min(H as i32) {
            for x in r.x.max(0)..(r.x + r.w).min(W as i32) {
                self.px[(y as u32 * W + x as u32) as usize] = rgb;
            }
        }
    }

    fn border(&mut self, r: &Rect, rgb: u32, t: i32) {
        self.fill(
            &Rect {
                x: r.x,
                y: r.y,
                w: r.w,
                h: t,
            },
            rgb,
        );
        self.fill(
            &Rect {
                x: r.x,
                y: r.y + r.h - t,
                w: r.w,
                h: t,
            },
            rgb,
        );
        self.fill(
            &Rect {
                x: r.x,
                y: r.y,
                w: t,
                h: r.h,
            },
            rgb,
        );
        self.fill(
            &Rect {
                x: r.x + r.w - t,
                y: r.y,
                w: t,
                h: r.h,
            },
            rgb,
        );
    }

    fn text_width(&self, s: &str, size: f32) -> f32 {
        s.chars().map(|c| self.font.metrics(c, size).advance_width).sum()
    }

    /// Draws text with its baseline at `y`, blending anti-aliased glyphs over what is already there.
    fn text(&mut self, x: f32, y: f32, size: f32, rgb: u32, s: &str) {
        let mut pen = x;
        for c in s.chars() {
            let (m, bitmap) = self.font.rasterize(c, size);
            let gx0 = pen.round() as i32 + m.xmin;
            let gy0 = y.round() as i32 - m.height as i32 - m.ymin;
            for row in 0..m.height {
                for col in 0..m.width {
                    let a = bitmap[row * m.width + col] as u32;
                    if a == 0 {
                        continue;
                    }
                    let px = gx0 + col as i32;
                    let py = gy0 + row as i32;
                    if px < 0 || py < 0 || px >= W as i32 || py >= H as i32 {
                        continue;
                    }
                    let idx = (py as u32 * W + px as u32) as usize;
                    let bg = self.px[idx];
                    let mix = |shift: u32| {
                        let b = (bg >> shift) & 0xff;
                        let f = (rgb >> shift) & 0xff;
                        ((f * a + b * (255 - a)) / 255) << shift
                    };
                    self.px[idx] = mix(16) | mix(8) | mix(0);
                }
            }
            pen += m.advance_width;
        }
    }

    fn centred(&mut self, r: &Rect, size: f32, rgb: u32, s: &str) {
        let w = self.text_width(s, size);
        let x = r.x as f32 + (r.w as f32 - w) / 2.0;
        let y = r.y as f32 + r.h as f32 / 2.0 + size * 0.35;
        self.text(x, y, size, rgb, s);
    }

    fn button(&mut self, r: &Rect, label: &str) {
        self.fill(r, 0x2b3a66);
        self.border(r, 0xd9b45a, 3);
        self.centred(r, 30.0, 0xf4ead0, label);
    }
}

fn wrap(c: &Canvas, text: &str, max_w: f32, size: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split(' ') {
        let test = if line.is_empty() {
            word.to_string()
        } else {
            format!("{line} {word}")
        };
        if c.text_width(&test, size) > max_w && !line.is_empty() {
            lines.push(std::mem::take(&mut line));
            line = word.to_string();
        } else {
            line = test;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let no_card = args.iter().any(|a| a == "--nocard");
    let font_path = args
        .iter()
        .position(|a| a == "--font")
        .and_then(|i| args.get(i + 1).cloned())
        .unwrap_or_else(|| "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf".into());
    let font_bytes =
        std::fs::read(&font_path).unwrap_or_else(|e| panic!("cannot read font {font_path}: {e}"));
    let font = Font::from_bytes(font_bytes, FontSettings::default()).expect("font");

    let (conn, screen_num) = RustConnection::connect(None).expect("X connection");
    let screen = &conn.setup().roots[screen_num];
    let (root, depth) = (screen.root, screen.root_depth);
    let win = conn.generate_id().expect("id");
    let aux = CreateWindowAux::new()
        .background_pixel(screen.black_pixel)
        .event_mask(EventMask::EXPOSURE | EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE);
    conn.create_window(
        depth,
        win,
        root,
        0,
        0,
        W as u16,
        H as u16,
        0,
        WindowClass::INPUT_OUTPUT,
        0,
        &aux,
    )
    .expect("window");
    conn.change_property8(
        PropMode::REPLACE,
        win,
        AtomEnum::WM_NAME,
        AtomEnum::STRING,
        TITLE.as_bytes(),
    )
    .expect("title");
    let gc = conn.generate_id().expect("gc");
    conn.create_gc(gc, win, &CreateGCAux::new()).expect("gc");
    conn.map_window(win).expect("map");
    conn.flush().expect("flush");

    let mut canvas = Canvas {
        px: vec![0; (W * H) as usize],
        font,
    };
    let mut screen_now = Screen::Title;
    let mut taken = false;
    let mut street_since = Instant::now();
    let mut pressed: Option<usize> = None;
    let mut buttons: Vec<(Rect, usize)> = Vec::new();
    let mut dirty = true;
    let mut last_draw = Instant::now();

    let title_btn = Rect {
        x: W as i32 / 2 - 170,
        y: H as i32 * 56 / 100,
        w: 340,
        h: 70,
    };
    let card = Rect {
        x: W as i32 * 36 / 100,
        y: H as i32 * 36 / 100,
        w: W as i32 * 36 / 100,
        h: H as i32 * 32 / 100,
    };
    let journal_btn = Rect {
        x: W as i32 - 250,
        y: H as i32 - 110,
        w: 220,
        h: 64,
    };
    let back_btn = Rect {
        x: 24,
        y: H as i32 - 100,
        w: 200,
        h: 64,
    };

    loop {
        while let Some(ev) = conn.poll_for_event().expect("event") {
            match ev {
                Event::Expose(_) => dirty = true,
                Event::ButtonPress(e) if e.detail == 1 => {
                    pressed = buttons
                        .iter()
                        .find(|(r, _)| r.hit(e.event_x as i32, e.event_y as i32))
                        .map(|(_, a)| *a);
                }
                Event::ButtonRelease(e) if e.detail == 1 => {
                    let now = buttons
                        .iter()
                        .find(|(r, _)| r.hit(e.event_x as i32, e.event_y as i32))
                        .map(|(_, a)| *a);
                    if now.is_some() && now == pressed {
                        let action = now.unwrap_or(0);
                        match action {
                            0 => {
                                screen_now = Screen::Street;
                                street_since = Instant::now();
                                taken = false;
                            }
                            1 => taken = true,
                            2 => screen_now = Screen::Journal,
                            _ => {
                                screen_now = Screen::Street;
                                street_since = Instant::now() - Duration::from_millis(1000);
                            }
                        }
                        dirty = true;
                    }
                    pressed = None;
                }
                _ => {}
            }
        }
        // The card appears a moment after the street opens, unless the fixture was asked to hide it.
        let card_visible = screen_now == Screen::Street
            && !taken
            && !no_card
            && street_since.elapsed() > Duration::from_millis(1500);
        if screen_now == Screen::Street && last_draw.elapsed() > Duration::from_millis(100) {
            dirty = true;
        }
        if dirty {
            buttons.clear();
            draw(
                &mut canvas,
                screen_now,
                taken,
                card_visible,
                &card,
                &title_btn,
                &journal_btn,
                &back_btn,
                &mut buttons,
            );
            put(&conn, win, gc, depth, &canvas.px);
            dirty = false;
            last_draw = Instant::now();
        }
        std::thread::sleep(Duration::from_millis(16));
    }
}

#[allow(clippy::too_many_arguments)]
fn draw(
    c: &mut Canvas,
    screen: Screen,
    taken: bool,
    card_visible: bool,
    card: &Rect,
    title_btn: &Rect,
    journal_btn: &Rect,
    back_btn: &Rect,
    buttons: &mut Vec<(Rect, usize)>,
) {
    match screen {
        Screen::Title => {
            c.fill(
                &Rect {
                    x: 0,
                    y: 0,
                    w: W as i32,
                    h: H as i32,
                },
                0x101a33,
            );
            c.centred(
                &Rect {
                    x: 0,
                    y: H as i32 * 22 / 100,
                    w: W as i32,
                    h: 120,
                },
                84.0,
                0xf0d68a,
                "Blood & Birthright",
            );
            c.button(title_btn, "New Game");
            buttons.push((*title_btn, 0));
        }
        Screen::Street => {
            c.fill(
                &Rect {
                    x: 0,
                    y: 0,
                    w: W as i32,
                    h: H as i32,
                },
                0x3a4a3a,
            );
            c.fill(
                &Rect {
                    x: 0,
                    y: H as i32 * 72 / 100,
                    w: W as i32,
                    h: H as i32,
                },
                0xc9b98a,
            );
            c.text(24.0, 56.0, 34.0, 0xf4ead0, "Crownmarket");
            if taken {
                c.text(
                    24.0,
                    H as f32 * 0.2,
                    26.0,
                    0xf4ead0,
                    "A sealed letter is in your hand.",
                );
            }
            if card_visible {
                c.fill(card, 0x1a1624);
                c.border(card, 0xd9b45a, 3);
                c.text(
                    card.x as f32 + 20.0,
                    card.y as f32 + 48.0,
                    30.0,
                    0xf4ead0,
                    "Lady Ysabel",
                );
                c.text(
                    card.x as f32 + 20.0,
                    card.y as f32 + 100.0,
                    26.0,
                    0xf4ead0,
                    "Take the letter",
                );
                buttons.push((*card, 1));
            }
            c.button(journal_btn, "Journal");
            buttons.push((*journal_btn, 2));
        }
        Screen::Journal => {
            c.fill(
                &Rect {
                    x: 0,
                    y: 0,
                    w: W as i32,
                    h: H as i32,
                },
                0xefe3c2,
            );
            c.text(W as f32 * 0.5 - 60.0, 70.0, 40.0, 0x2b2116, "Journal");
            for (i, line) in wrap(c, LETTER, W as f32 - 120.0, 34.0).iter().enumerate() {
                c.text(60.0, 150.0 + i as f32 * 48.0, 34.0, 0x2b2116, line);
            }
            c.button(back_btn, "Back");
            buttons.push((*back_btn, 3));
        }
    }
}

/// Sends the framebuffer (0x00RRGGBB words) to the window, as little-endian BGRX bytes.
fn put(conn: &RustConnection, win: u32, gc: u32, depth: u8, px: &[u32]) {
    let mut bytes = Vec::with_capacity(px.len() * 4);
    for p in px {
        bytes.extend_from_slice(&p.to_le_bytes());
    }
    conn.put_image(
        ImageFormat::Z_PIXMAP,
        win,
        gc,
        W as u16,
        H as u16,
        0,
        0,
        0,
        depth,
        &bytes,
    )
    .expect("put_image");
    conn.flush().expect("flush");
}
