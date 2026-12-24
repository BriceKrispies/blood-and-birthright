//! Round gold-rimmed portraits. Until a likeness rendered from the 3D model is registered for a person,
//! an illustrated bust stands in, with that person's own hair, headwear, dress and years.
use super::draw::{Color, DrawList};
use super::ornament;
use super::theme;
use bb_sim::PersonId;
use bb_sim::ids::person::*;
use glam::Vec2;

#[derive(Clone, Copy, PartialEq)]
enum Hair {
    Tousled,
    Short,
    Long,
    UpDo,
    Braided,
    Curls,
    Bald,
}

#[derive(Clone, Copy, PartialEq)]
enum Head {
    Bare,
    Pearls,
    Veil,
    Net,
    Cap,
    Mitre,
    Coif,
}

#[derive(Clone, Copy, PartialEq)]
enum Beard {
    None,
    Stubble,
    Short,
    Full,
}

#[derive(Clone, Copy, PartialEq)]
enum Dress {
    Doublet,
    Gown,
    Fur,
    Plate,
    Vestment,
    Tunic,
}

#[derive(Clone, Copy)]
struct Look {
    back: u32,
    skin: u32,
    hair: u32,
    cloth: u32,
    trim: u32,
    cap: u32,
    style: Hair,
    head: Head,
    beard: Beard,
    dress: Dress,
}

/// Who is being drawn: what the illustration needs to know.
#[derive(Clone, Copy, Debug)]
pub struct Sitter {
    pub who: PersonId,
    pub age: i32,
    pub woman: bool,
    /// The dead are drawn without colour.
    pub alive: bool,
}

fn look(s: Sitter) -> Look {
    let base = Look {
        back: 0x26313d,
        skin: 0xd9a67e,
        hair: 0x4a2e1c,
        cloth: 0x4b4236,
        trim: 0xb08d4a,
        cap: 0x5a3a28,
        style: Hair::Short,
        head: Head::Bare,
        beard: Beard::None,
        dress: Dress::Tunic,
    };
    match s.who {
        EDRIC => Look {
            back: 0x35475a,
            hair: 0x3a2113,
            cloth: 0x17263f,
            style: Hair::Tousled,
            dress: Dress::Doublet,
            ..base
        },
        YSABEL => Look {
            back: 0x4a3830,
            skin: 0xe6b794,
            hair: 0x5a2a14,
            cloth: 0x7a2024,
            style: Hair::UpDo,
            head: Head::Pearls,
            dress: Dress::Gown,
            ..base
        },
        MAUD => Look {
            back: 0x35383c,
            skin: 0xd9ac8c,
            hair: 0xa9a49a,
            cloth: 0x8d7f66,
            cap: 0xe8ddc4,
            style: Hair::UpDo,
            head: Head::Veil,
            dress: Dress::Gown,
            ..base
        },
        ALDREN => Look {
            back: 0x33363a,
            hair: 0xc6c2b8,
            cloth: 0x2c3342,
            style: Hair::Long,
            beard: Beard::Full,
            dress: Dress::Fur,
            ..base
        },
        ELINOR => Look {
            back: 0x2e3b33,
            skin: 0xe8bd9a,
            hair: 0x9a6a34,
            cloth: 0x2f4f45,
            style: Hair::Braided,
            head: Head::Net,
            dress: Dress::Gown,
            ..base
        },
        HUGH_VALE => Look {
            back: 0x3d4a4a,
            skin: 0xeabc98,
            hair: 0x7a4a22,
            cloth: 0x1f3c6b,
            style: Hair::Curls,
            dress: Dress::Doublet,
            ..base
        },
        BERAN => Look {
            back: 0x4a3a2a,
            skin: 0xc8926a,
            hair: 0x1d130e,
            cloth: 0x4e1a20,
            cap: 0x5e1b22,
            head: Head::Cap,
            beard: Beard::Full,
            dress: Dress::Fur,
            ..base
        },
        ROLF => Look {
            back: 0x3a2b2b,
            skin: 0xc79474,
            hair: 0x6d6259,
            cloth: 0x2b2224,
            trim: 0x7c2a22,
            beard: Beard::Stubble,
            dress: Dress::Plate,
            ..base
        },
        AGNES => Look {
            back: 0x2d3438,
            skin: 0xdcae8a,
            hair: 0x221710,
            cloth: 0x14161c,
            style: Hair::Braided,
            head: Head::Net,
            dress: Dress::Gown,
            ..base
        },
        OREN => Look {
            back: 0x3b3328,
            skin: 0xd8a282,
            hair: 0xbcb6aa,
            cloth: 0xd9d0b8,
            cap: 0xece3cc,
            style: Hair::Bald,
            head: Head::Mitre,
            dress: Dress::Vestment,
            ..base
        },
        SIR_HUGH => Look {
            back: 0x2f3a46,
            skin: 0xcf9c78,
            hair: 0x9b968d,
            cloth: 0x8b939c,
            style: Hair::Long,
            beard: Beard::Short,
            dress: Dress::Plate,
            ..base
        },
        FERRYMAN => Look {
            hair: 0xb5ada0,
            cap: 0x5b5142,
            head: Head::Cap,
            beard: Beard::Short,
            ..base
        },
        MASON => Look {
            cap: 0x9a8a6a,
            cloth: 0x6b5a40,
            head: Head::Coif,
            beard: Beard::Stubble,
            ..base
        },
        HERALD => Look {
            cap: 0x8a2a1c,
            cloth: 0xa87822,
            trim: 0x8a2a1c,
            head: Head::Cap,
            dress: Dress::Doublet,
            ..base
        },
        CLERK => Look {
            cap: 0x23252b,
            cloth: 0x2d2f36,
            head: Head::Coif,
            hair: 0x8a8278,
            ..base
        },
        PIERS => Look {
            hair: 0x2a1a10,
            cloth: 0x3c4a2c,
            cap: 0x2f3a22,
            head: Head::Cap,
            dress: Dress::Fur,
            ..base
        },
        MILLER => Look {
            cap: 0xd8d0bc,
            cloth: 0x7a6a50,
            head: Head::Coif,
            beard: Beard::Short,
            ..base
        },
        _ => {
            // Townsfolk: varied from their number, never a principal's likeness.
            let n = s.who.0 as usize;
            let hairs = [0x3a2416, 0x6a4020, 0x1c120c, 0x8a5a2a];
            let cloths = [0x4b4236, 0x35495a, 0x5a3a2c, 0x45533a, 0x5a2e34];
            Look {
                hair: if s.age > 55 { 0xaaa498 } else { hairs[n % 4] },
                cloth: cloths[n % 5],
                cap: cloths[(n / 5) % 5],
                style: if s.woman { Hair::Braided } else { Hair::Short },
                head: match (s.woman, n % 3) {
                    (true, 0 | 1) => Head::Coif,
                    (false, 0) => Head::Cap,
                    _ => Head::Bare,
                },
                beard: if !s.woman && s.age > 30 && n.is_multiple_of(2) {
                    Beard::Short
                } else {
                    Beard::None
                },
                dress: if s.woman { Dress::Gown } else { Dress::Tunic },
                ..base
            }
        }
    }
}

/// Draws in units of the portrait's radius, clipped to its circle.
struct Painter<'a> {
    list: &'a mut DrawList,
    c: Vec2,
    r: f32,
    grey: bool,
    ring: Vec<Vec2>,
}

impl Painter<'_> {
    fn col(&self, v: u32) -> Color {
        self.tone(Color::hex(v))
    }

    fn tone(&self, c: Color) -> Color {
        if !self.grey {
            return c;
        }
        let [r, g, b, a] = c.0;
        let l = (0.3 * r as f32 + 0.6 * g as f32 + 0.1 * b as f32) as u8;
        Color::rgba(l, l, l, a)
    }

    fn at(&self, p: (f32, f32)) -> Vec2 {
        self.c + Vec2::new(p.0, p.1) * self.r
    }

    fn fill(&mut self, pts: Vec<Vec2>, color: Color) {
        let out = ornament::clip_convex(pts, &self.ring);
        self.list.fill_poly(&out, color);
    }

    fn poly(&mut self, pts: &[(f32, f32)], color: Color) {
        let q = pts.iter().map(|&p| self.at(p)).collect();
        self.fill(q, color);
    }

    fn blob(&mut self, pts: &[(f32, f32)], color: Color) {
        let q: Vec<Vec2> = pts.iter().map(|&p| self.at(p)).collect();
        let q = ornament::curve(&q, true, 6);
        self.fill(q, color);
    }

    fn oval(&mut self, x: f32, y: f32, rx: f32, ry: f32, color: Color) {
        let q = (0..28)
            .map(|i| {
                let a = i as f32 / 28.0 * std::f32::consts::TAU;
                self.at((x + a.cos() * rx, y + a.sin() * ry))
            })
            .collect();
        self.fill(q, color);
    }

    fn line(&mut self, pts: &[(f32, f32)], width: f32, color: Color) {
        let q: Vec<Vec2> = pts
            .iter()
            .map(|&p| {
                let d = (self.at(p) - self.c).clamp_length_max(self.r * 0.98);
                self.c + d
            })
            .collect();
        let q = ornament::curve(&q, false, 6);
        self.list.stroke(&q, (width * self.r).max(0.6), color, false);
    }
}

/// Who has a likeness, by the name of their model, in the order of the sheet. `examples/likeness.rs` makes it.
pub const FACES: [&str; 28] = [
    "edric",
    "edric_old",
    "ysabel",
    "maud",
    "elinor",
    "hugh_child",
    "hugh",
    "beran",
    "rolf",
    "agnes",
    "oren",
    "sir_hugh",
    "herald",
    "guard",
    "townsman_labourer",
    "townsman_merchant",
    "townswoman_matron",
    "townswoman_young",
    "ferryman",
    "mason",
    "clerk",
    "miller",
    "piers",
    "child_boy",
    "child_girl",
    "townsman_carter",
    "townsman_youth",
    "townswoman_goodwife",
];
/// The side of one face on the sheet, and faces to a row.
pub const CELL: u32 = 128;
pub const ROW: u32 = 5;

/// The faces rendered from the models, whole and at a third for small portraits.
pub struct Likenesses {
    sizes: [image::RgbaImage; 2],
    /// Where each size lies in the atlas, normalised: corner and extent.
    at: [Option<(Vec2, Vec2)>; 2],
}

impl Likenesses {
    pub fn read(png: &[u8]) -> Result<Self, String> {
        let whole = image::load_from_memory(png)
            .map_err(|e| e.to_string())?
            .to_rgba8();
        let (w, h) = whole.dimensions();
        if w != CELL * ROW {
            return Err(format!("the sheet of faces is {w} wide"));
        }
        let small = image::imageops::resize(
            &whole,
            w * 3 / 8,
            h * 3 / 8,
            image::imageops::FilterType::Triangle,
        );
        Ok(Likenesses {
            sizes: [whole, small],
            at: [None; 2],
        })
    }

    pub fn enter(&mut self, atlas: &mut super::text::Atlas) {
        for (img, at) in self.sizes.iter().zip(&mut self.at) {
            let (w, h) = img.dimensions();
            let side = atlas.size as f32;
            *at = atlas.insert(img, w, h).map(|(x, y)| {
                (
                    Vec2::new(x as f32, y as f32) / side,
                    Vec2::new(w as f32, h as f32) / side,
                )
            });
        }
    }

    /// The middle and half extent of a face in the atlas, for a portrait `across` pixels wide.
    pub(super) fn find(&self, name: &str, across: f32) -> Option<(Vec2, Vec2)> {
        let n = FACES.iter().position(|f| *f == name)? as u32;
        let rows = self.sizes[0].height() / CELL;
        if n / ROW >= rows {
            return None;
        }
        // An empty cell is a face not made yet.
        let (x, y) = (n % ROW * CELL + CELL / 2, n / ROW * CELL + CELL / 2);
        if self.sizes[0].get_pixel(x, y).0[3] == 0 {
            return None;
        }
        let (corner, extent) = self.at[usize::from(across < CELL as f32 * 0.5)]?;
        let cell = extent / Vec2::new(ROW as f32, rows as f32);
        let at = Vec2::new((n % ROW) as f32 + 0.5, (n / ROW) as f32 + 0.5);
        Some((corner + cell * at, cell * 0.48))
    }
}

/// A round portrait of radius `r` centred at `c`: the likeness of the model called `face`, else the illustration.
pub fn portrait(
    list: &mut DrawList,
    c: Vec2,
    r: f32,
    likenesses: Option<&Likenesses>,
    face: &str,
    sitter: Sitter,
) {
    let across = r * 2.0 * list.px_per_dp;
    let likeness = likenesses.and_then(|l| l.find(face, across));
    list.circle(c + Vec2::new(0.0, r * 0.06), r + 3.0, Color::rgba(0, 0, 0, 110));
    list.circle(c, r + (r * 0.07).clamp(2.0, 3.5), theme::GOLD_DARK);
    let ring = ornament::ring_points(c, r);
    if let Some((middle, half)) = likeness {
        let uvs: Vec<Vec2> = ring.iter().map(|p| middle + (*p - c) / r * half).collect();
        let tone = if sitter.alive {
            Color::rgba(255, 255, 255, 255)
        } else {
            Color::rgba(120, 126, 138, 255)
        };
        list.picture(&ring, &uvs, tone);
    } else {
        let mut p = Painter {
            list,
            c,
            r,
            grey: !sitter.alive,
            ring,
        };
        bust(&mut p, sitter);
    }
    list.ring(c, r + 0.4, (r * 0.045).clamp(1.0, 2.2), theme::GOLD);
    list.ring(
        c,
        r + (r * 0.07).clamp(2.0, 3.5),
        0.8,
        theme::GOLD_LIGHT.alpha(0.85),
    );
}

fn bust(p: &mut Painter<'_>, s: Sitter) {
    let l = look(s);
    let back = p.col(l.back);
    let dark = Color::hex(0x07090c);
    p.oval(0.0, 0.0, 1.1, 1.1, p.tone(back.mix(dark, 0.45)));
    for (k, a) in [(0.92, 0.35), (0.7, 0.4), (0.48, 0.45)] {
        p.oval(-0.2, -0.3, k, k, back.alpha(a));
    }
    let child = s.age < 14;
    // A child's head is larger for the body and sits lower.
    let (hs, hy) = if child { (0.92, 0.0) } else { (1.0, -0.12) };
    let skin = p.col(l.skin);
    let shade = p.tone(Color::hex(l.skin).mix(Color::hex(0x5a2a18), 0.3));
    let hair = p.col(l.hair);
    let hair_lo = p.tone(Color::hex(l.hair).mix(dark, 0.45));
    let cloth = p.col(l.cloth);
    let cloth_lo = p.tone(Color::hex(l.cloth).mix(dark, 0.4));
    let trim = p.col(l.trim);
    let cap = p.col(l.cap);
    let cap_lo = p.tone(Color::hex(l.cap).mix(dark, 0.3));
    let h = |x: f32, y: f32| (x * hs, hy + y * hs);

    // Behind the head: falling hair or a veil.
    if l.head == Head::Veil {
        p.blob(
            &[
                h(0.0, -0.57),
                h(0.42, -0.38),
                h(0.5, 0.1),
                h(0.66, 0.62),
                h(0.0, 0.75),
                h(-0.66, 0.62),
                h(-0.5, 0.1),
                h(-0.42, -0.38),
            ],
            cap_lo,
        );
    } else if l.style == Hair::Long {
        p.blob(
            &[
                h(0.0, -0.52),
                h(0.4, -0.3),
                h(0.45, 0.2),
                h(0.46, 0.46),
                h(0.2, 0.5),
                h(-0.2, 0.5),
                h(-0.46, 0.46),
                h(-0.45, 0.2),
                h(-0.4, -0.3),
            ],
            hair_lo,
        );
    } else if s.woman {
        let low = if l.style == Hair::Braided { 0.46 } else { 0.3 };
        p.blob(
            &[
                h(0.0, -0.54),
                h(0.42, -0.32),
                h(0.44, 0.1),
                h(0.32, low),
                h(-0.32, low),
                h(-0.44, 0.1),
                h(-0.42, -0.32),
            ],
            hair_lo,
        );
    }

    // Shoulders and dress.
    let w = if child {
        0.7
    } else if s.woman {
        0.8
    } else {
        0.96
    };
    let top = if child { 0.46 } else { 0.38 };
    p.blob(
        &[
            (-0.17, top - 0.02),
            (0.17, top - 0.02),
            (w * 0.55, top + 0.1),
            (w * 0.92, top + 0.28),
            (w, top + 0.75),
            (0.0, 1.3),
            (-w, top + 0.75),
            (-w * 0.92, top + 0.28),
            (-w * 0.55, top + 0.1),
        ],
        cloth,
    );
    p.blob(
        &[
            (w * 0.3, top + 0.2),
            (w * 0.92, top + 0.3),
            (w, top + 0.8),
            (w * 0.45, top + 0.75),
        ],
        cloth_lo,
    );
    // The neck.
    p.poly(
        &[
            h(-0.15, 0.2),
            h(0.15, 0.2),
            (0.16 * hs, top + 0.08),
            (-0.16 * hs, top + 0.08),
        ],
        shade,
    );
    match l.dress {
        Dress::Gown => {
            // A square neckline edged in linen and gold, with a pendant.
            p.poly(
                &[
                    (-0.26, top + 0.02),
                    (0.26, top + 0.02),
                    (0.22, top + 0.26),
                    (-0.22, top + 0.26),
                ],
                skin,
            );
            p.line(&[(-0.3, top + 0.03), (-0.24, top + 0.28)], 0.06, trim);
            p.line(&[(0.3, top + 0.03), (0.24, top + 0.28)], 0.06, trim);
            p.line(
                &[(-0.25, top + 0.28), (0.0, top + 0.3), (0.25, top + 0.28)],
                0.06,
                trim,
            );
            p.line(
                &[(-0.14, top - 0.02), (0.0, top + 0.16), (0.14, top - 0.02)],
                0.018,
                trim,
            );
            p.oval(0.0, top + 0.18, 0.045, 0.055, trim);
            p.line(&[(0.0, top + 0.34), (0.0, 1.0)], 0.045, trim);
        }
        Dress::Doublet => {
            p.poly(
                &[
                    (-0.2, top - 0.03),
                    (0.0, top + 0.14),
                    (0.2, top - 0.03),
                    (0.0, top + 0.04),
                ],
                p.col(0xe9e0c8),
            );
            p.line(
                &[(-0.22, top - 0.05), (0.0, top + 0.18), (0.22, top - 0.05)],
                0.07,
                cloth_lo,
            );
            p.line(
                &[
                    (-0.6, top + 0.24),
                    (-0.2, top + 0.3),
                    (0.0, top + 0.42),
                    (0.2, top + 0.3),
                    (0.6, top + 0.24),
                ],
                0.045,
                trim,
            );
            p.line(&[(0.0, top + 0.18), (0.0, 1.0)], 0.03, trim);
        }
        Dress::Fur => {
            let fur = p.col(0x6b543c);
            let fur_lo = p.col(0x3d2f22);
            for side in [-1.0f32, 1.0] {
                p.blob(
                    &[
                        (side * 0.12, top),
                        (side * 0.42, top + 0.02),
                        (side * 0.72, top + 0.3),
                        (side * 0.45, top + 0.42),
                        (side * 0.14, top + 0.6),
                        (side * 0.2, top + 0.3),
                    ],
                    fur,
                );
                for k in 0..6 {
                    let x = side * (0.18 + k as f32 * 0.085);
                    let y = top + 0.12 + k as f32 * 0.035;
                    p.line(&[(x, y), (x + side * 0.03, y + 0.1)], 0.018, fur_lo);
                }
            }
            // A chain of office.
            for k in 0..=8 {
                let t = k as f32 / 8.0;
                let x = -0.46 + 0.92 * t;
                let y = top + 0.2 + (std::f32::consts::PI * t).sin() * 0.3;
                p.oval(x, y, 0.05, 0.05, p.col(0xd6a94e));
            }
        }
        Dress::Plate => {
            let steel = p.col(0x9aa3ad);
            let steel_lo = p.col(0x4d545e);
            for side in [-1.0f32, 1.0] {
                p.oval(side * w * 0.68, top + 0.4, 0.3, 0.26, steel_lo);
                p.oval(side * w * 0.66, top + 0.36, 0.26, 0.22, steel);
                p.line(
                    &[
                        (side * w * 0.45, top + 0.42),
                        (side * w * 0.66, top + 0.48),
                        (side * w * 0.9, top + 0.42),
                    ],
                    0.02,
                    steel_lo,
                );
            }
            p.blob(
                &[
                    (-0.28, top + 0.04),
                    (0.28, top + 0.04),
                    (0.18, top + 0.2),
                    (-0.18, top + 0.2),
                ],
                steel,
            );
            p.line(
                &[(-0.28, top + 0.05), (0.0, top + 0.1), (0.28, top + 0.05)],
                0.03,
                trim,
            );
        }
        Dress::Vestment => {
            let gold = p.col(0xc99b3c);
            p.line(&[(-0.2, top), (-0.24, 1.0)], 0.13, gold);
            p.line(&[(0.2, top), (0.24, 1.0)], 0.13, gold);
            for y in [0.6f32, 0.82] {
                for x in [-0.23f32, 0.23] {
                    p.line(&[(x - 0.04, y), (x + 0.04, y)], 0.025, p.col(0x7a2024));
                    p.line(&[(x, y - 0.05), (x, y + 0.05)], 0.025, p.col(0x7a2024));
                }
            }
        }
        Dress::Tunic => {
            p.line(
                &[(-0.2, top - 0.03), (0.0, top + 0.08), (0.2, top - 0.03)],
                0.07,
                cloth_lo,
            );
            p.line(&[(0.0, top + 0.12), (0.0, top + 0.45)], 0.02, cloth_lo);
        }
    }

    // The head: a softer jaw for women and children.
    let jaw = if s.woman || child { 0.16 } else { 0.22 };
    p.oval(h(-0.31, 0.0).0, h(-0.31, 0.02).1, 0.055 * hs, 0.08 * hs, shade);
    p.oval(h(0.31, 0.0).0, h(0.31, 0.02).1, 0.055 * hs, 0.08 * hs, shade);
    let face = [
        h(0.0, -0.4),
        h(0.22, -0.34),
        h(0.31, -0.14),
        h(0.3, 0.1),
        h(jaw, 0.27),
        h(0.07, 0.36),
        h(-0.07, 0.36),
        h(-jaw, 0.27),
        h(-0.3, 0.1),
        h(-0.31, -0.14),
        h(-0.22, -0.34),
    ];
    p.blob(&face, skin);
    // Light from the left leaves the right side in shade.
    p.blob(
        &[
            h(0.12, -0.34),
            h(0.3, -0.16),
            h(0.3, 0.1),
            h(jaw, 0.27),
            h(0.05, 0.35),
            h(0.2, 0.12),
            h(0.22, -0.1),
        ],
        shade.alpha(0.6),
    );

    // Eyes, brows, nose and mouth.
    let ink = p.col(0x2a1710);
    for side in [-1.0f32, 1.0] {
        let ex = side * 0.13;
        p.oval(
            h(ex, -0.05).0,
            h(ex, -0.05).1,
            0.058 * hs,
            0.03 * hs,
            p.col(0xefe4d2),
        );
        p.oval(
            h(ex + 0.012, -0.05).0,
            h(ex, -0.048).1,
            0.03 * hs,
            0.031 * hs,
            p.col(0x3a2616),
        );
        p.line(
            &[h(ex - 0.065, -0.062), h(ex, -0.085), h(ex + 0.065, -0.062)],
            0.022,
            ink,
        );
        let tilt = if s.who == BERAN || s.who == ROLF {
            0.03
        } else {
            0.0
        };
        p.line(
            &[
                h(ex - side * 0.08, -0.13 + tilt),
                h(ex, -0.155),
                h(ex + side * 0.09, -0.13 - tilt),
            ],
            if s.woman { 0.022 } else { 0.036 },
            hair_lo,
        );
        p.oval(
            h(side * 0.17, 0.08).0,
            h(side * 0.17, 0.08).1,
            0.07 * hs,
            0.04 * hs,
            p.col(0xb4483a).alpha(0.18),
        );
    }
    p.line(&[h(0.015, -0.06), h(0.045, 0.09), h(-0.015, 0.11)], 0.022, shade);
    let lip = if s.woman { 0xa8453c } else { 0x8a4a3a };
    p.blob(
        &[
            h(-0.09, 0.2),
            h(-0.03, 0.18),
            h(0.0, 0.19),
            h(0.03, 0.18),
            h(0.09, 0.2),
            h(0.0, 0.215),
        ],
        p.col(lip),
    );
    p.blob(
        &[h(-0.07, 0.21), h(0.07, 0.21), h(0.0, 0.245)],
        p.tone(Color::hex(lip).mix(Color::hex(l.skin), 0.3)),
    );
    if s.age >= 48 {
        let w = shade.alpha(if s.age >= 60 { 0.95 } else { 0.7 });
        p.line(&[h(-0.14, -0.24), h(0.0, -0.255), h(0.14, -0.24)], 0.014, w);
        p.line(&[h(-0.1, -0.2), h(0.0, -0.21), h(0.1, -0.2)], 0.012, w);
        for side in [-1.0f32, 1.0] {
            p.line(
                &[h(side * 0.07, 0.1), h(side * 0.13, 0.17), h(side * 0.135, 0.24)],
                0.016,
                w,
            );
            p.line(&[h(side * 0.08, -0.005), h(side * 0.17, 0.005)], 0.012, w);
        }
    }

    // Beards.
    match l.beard {
        Beard::None => {}
        Beard::Stubble => {
            p.blob(
                &[
                    h(-0.29, 0.08),
                    h(-0.13, 0.17),
                    h(0.0, 0.15),
                    h(0.13, 0.17),
                    h(0.29, 0.08),
                    h(0.2, 0.29),
                    h(0.0, 0.37),
                    h(-0.2, 0.29),
                ],
                hair.alpha(0.3),
            );
        }
        Beard::Short | Beard::Full => {
            let drop = if l.beard == Beard::Full { 0.56 } else { 0.42 };
            p.blob(
                &[
                    h(-0.3, 0.02),
                    h(-0.19, 0.14),
                    h(0.0, 0.13),
                    h(0.19, 0.14),
                    h(0.3, 0.02),
                    h(0.27, 0.26),
                    h(0.15, drop - 0.07),
                    h(0.0, drop),
                    h(-0.15, drop - 0.07),
                    h(-0.27, 0.26),
                ],
                hair,
            );
            p.line(
                &[
                    h(-0.12, 0.19),
                    h(-0.04, 0.15),
                    h(0.0, 0.165),
                    h(0.04, 0.15),
                    h(0.12, 0.19),
                ],
                0.045,
                hair_lo,
            );
            p.line(
                &[h(-0.05, 0.215), h(0.0, 0.205), h(0.05, 0.215)],
                0.022,
                p.col(0x8a4a3a),
            );
            for k in [-0.16f32, -0.05, 0.07, 0.17] {
                p.line(&[h(k, 0.25), h(k * 0.8, drop - 0.09)], 0.014, hair_lo);
            }
        }
    }

    // Hair over the brow.
    match l.style {
        Hair::Bald => {
            for side in [-1.0f32, 1.0] {
                p.blob(
                    &[
                        h(side * 0.33, -0.22),
                        h(side * 0.25, -0.17),
                        h(side * 0.28, 0.06),
                        h(side * 0.37, -0.02),
                    ],
                    hair,
                );
            }
        }
        Hair::Tousled => {
            p.blob(
                &[
                    h(-0.35, 0.04),
                    h(-0.41, -0.22),
                    h(-0.34, -0.45),
                    h(-0.12, -0.55),
                    h(0.14, -0.56),
                    h(0.36, -0.42),
                    h(0.41, -0.18),
                    h(0.34, 0.06),
                    h(0.29, -0.15),
                    h(0.2, -0.27),
                    h(0.06, -0.24),
                    h(-0.04, -0.33),
                    h(-0.14, -0.22),
                    h(-0.26, -0.24),
                    h(-0.3, -0.1),
                ],
                hair,
            );
            for (a, b, c) in [
                ((-0.28, -0.36), (-0.1, -0.46), (0.04, -0.3)),
                ((0.02, -0.48), (0.22, -0.44), (0.3, -0.24)),
                ((-0.36, -0.18), (-0.3, -0.3), (-0.2, -0.3)),
            ] {
                p.line(&[h(a.0, a.1), h(b.0, b.1), h(c.0, c.1)], 0.025, hair_lo);
            }
        }
        Hair::Short | Hair::Long => {
            p.blob(
                &[
                    h(-0.33, -0.04),
                    h(-0.37, -0.28),
                    h(-0.22, -0.46),
                    h(0.02, -0.51),
                    h(0.26, -0.45),
                    h(0.37, -0.26),
                    h(0.33, -0.02),
                    h(0.27, -0.24),
                    h(0.1, -0.31),
                    h(-0.1, -0.3),
                    h(-0.27, -0.23),
                ],
                hair,
            );
            p.line(&[h(-0.2, -0.37), h(0.0, -0.45), h(0.22, -0.36)], 0.022, hair_lo);
        }
        Hair::Curls => {
            for (x, y) in [
                (-0.3, -0.24),
                (-0.2, -0.38),
                (-0.04, -0.43),
                (0.14, -0.41),
                (0.27, -0.31),
                (0.34, -0.14),
                (-0.35, -0.08),
                (-0.1, -0.33),
                (0.08, -0.32),
            ] {
                p.oval(h(x, y).0, h(x, y).1, 0.12 * hs, 0.11 * hs, hair);
                p.line(
                    &[h(x - 0.05, y + 0.01), h(x, y - 0.05), h(x + 0.05, y)],
                    0.02,
                    hair_lo,
                );
            }
        }
        Hair::UpDo | Hair::Braided => {
            for side in [-1.0f32, 1.0] {
                p.blob(
                    &[
                        h(0.0, -0.49),
                        h(side * 0.28, -0.42),
                        h(side * 0.39, -0.16),
                        h(side * 0.34, 0.14),
                        h(side * 0.29, -0.08),
                        h(side * 0.2, -0.26),
                        h(side * 0.01, -0.33),
                    ],
                    hair,
                );
                p.line(
                    &[
                        h(side * 0.04, -0.42),
                        h(side * 0.24, -0.33),
                        h(side * 0.33, -0.08),
                    ],
                    0.02,
                    hair_lo,
                );
            }
            if l.style == Hair::Braided {
                for side in [-1.0f32, 1.0] {
                    for k in 0..4 {
                        let y = 0.1 + k as f32 * 0.09;
                        p.oval(
                            h(side * 0.35, y).0,
                            h(side * 0.35, y).1,
                            0.065,
                            0.055,
                            if k % 2 == 0 { hair } else { hair_lo },
                        );
                    }
                }
            }
        }
    }

    // Headwear.
    match l.head {
        Head::Bare => {}
        Head::Pearls => {
            for k in 0..=10 {
                let t = k as f32 / 10.0;
                let x = -0.34 + 0.68 * t;
                let y = -0.24 - (std::f32::consts::PI * t).sin() * 0.2;
                p.oval(h(x, y).0, h(x, y).1, 0.034, 0.034, p.col(0xf4ecd8));
            }
            for side in [-1.0f32, 1.0] {
                p.oval(
                    h(side * 0.32, 0.14).0,
                    h(side * 0.32, 0.14).1,
                    0.03,
                    0.045,
                    p.col(0xf4ecd8),
                );
            }
        }
        Head::Veil => {
            for side in [-1.0f32, 1.0] {
                p.blob(
                    &[
                        h(0.0, -0.55),
                        h(side * 0.3, -0.46),
                        h(side * 0.43, -0.18),
                        h(side * 0.4, 0.3),
                        h(side * 0.3, 0.02),
                        h(side * 0.25, -0.24),
                        h(0.0, -0.37),
                    ],
                    cap,
                );
            }
            p.line(&[h(-0.28, -0.24), h(0.0, -0.37), h(0.28, -0.24)], 0.03, trim);
        }
        Head::Net => {
            let gold = p.col(0xd6a94e);
            for k in -3i32..=3 {
                let x = k as f32 * 0.09;
                p.line(&[h(x - 0.07, -0.5), h(x + 0.06, -0.33)], 0.012, gold.alpha(0.8));
                p.line(&[h(x + 0.07, -0.5), h(x - 0.06, -0.33)], 0.012, gold.alpha(0.8));
            }
            p.line(
                &[
                    h(-0.35, -0.2),
                    h(-0.2, -0.33),
                    h(0.0, -0.36),
                    h(0.2, -0.33),
                    h(0.35, -0.2),
                ],
                0.035,
                gold,
            );
        }
        Head::Cap => {
            p.blob(
                &[
                    h(-0.42, -0.3),
                    h(-0.36, -0.55),
                    h(-0.02, -0.66),
                    h(0.36, -0.57),
                    h(0.47, -0.37),
                    h(0.3, -0.27),
                    h(0.0, -0.32),
                    h(-0.3, -0.26),
                ],
                cap,
            );
            p.line(&[h(-0.37, -0.29), h(0.0, -0.34), h(0.35, -0.29)], 0.07, cap_lo);
            if s.who == BERAN || s.who == HERALD {
                p.oval(h(0.2, -0.37).0, h(0.2, -0.37).1, 0.065, 0.065, p.col(0xd6a94e));
                p.oval(h(0.2, -0.37).0, h(0.2, -0.37).1, 0.03, 0.03, p.col(0x7a2024));
            }
            if s.who == HERALD {
                p.line(
                    &[h(0.22, -0.4), h(0.4, -0.66), h(0.56, -0.62)],
                    0.07,
                    p.col(0xefe6cc),
                );
            }
        }
        Head::Mitre => {
            p.blob(
                &[
                    h(-0.32, -0.27),
                    h(-0.29, -0.55),
                    h(-0.12, -0.74),
                    h(0.0, -0.83),
                    h(0.12, -0.74),
                    h(0.29, -0.55),
                    h(0.32, -0.27),
                    h(0.0, -0.32),
                ],
                cap,
            );
            let gold = p.col(0xc99b3c);
            p.line(&[h(-0.31, -0.29), h(0.0, -0.34), h(0.31, -0.29)], 0.07, gold);
            p.line(&[h(0.0, -0.34), h(0.0, -0.78)], 0.055, gold);
        }
        Head::Coif => {
            for side in [-1.0f32, 1.0] {
                p.blob(
                    &[
                        h(0.0, -0.51),
                        h(side * 0.3, -0.42),
                        h(side * 0.39, -0.15),
                        h(side * 0.34, 0.12),
                        h(side * 0.27, -0.16),
                        h(0.0, -0.31),
                    ],
                    cap,
                );
            }
        }
    }
}
