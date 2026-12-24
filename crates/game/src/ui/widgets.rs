//! The drawing context for one frame, and the controls built on it.
//!
//! Every control registers a [`Hit`] with its absolute rectangle, so the next frame's input finds it
//! where it was drawn. Targets are never smaller than [`theme::MIN_TARGET_DP`].
use super::draw::{Color, DrawList, Rect};
use super::ornament;
use super::portrait;
use super::text::{Align, Face, Laid, TextStyle, TextSystem};
use super::theme;
use super::{Device, Hit, HitKind, Insets, Layout, Screen, Selection, Settings, Tap, View, id};
use bb_sim::{PersonId, World};
use glam::Vec2;
use std::collections::HashMap;

/// Everything a screen needs for one frame.
pub struct Cx<'a> {
    pub list: &'a mut DrawList,
    pub text: &'a mut TextSystem,
    pub world: &'a World,
    pub layout: Layout,
    /// Viewport size in dp.
    pub size: Vec2,
    pub safe: Insets,
    pub text_scale: f32,
    pub hits: Vec<Hit>,
    pub focus: Option<u64>,
    pub hover: Option<u64>,
    pub pressed: Option<u64>,
    pub sel: &'a Selection,
    pub settings: &'a Settings,
    pub views: &'a HashMap<u64, View>,
    pub portraits: &'a HashMap<PersonId, u32>,
    pub notice: Option<&'a str>,
    pub device: Device,
    pub time: f32,
    pub stack: &'a [Screen],
    /// The person close enough to deal with.
    pub reach: Option<PersonId>,
}

/// Options for a button.
pub struct Btn<'r> {
    pub enabled: bool,
    pub reason: Option<&'r str>,
    pub tap: Tap,
    pub icon: Option<Icon>,
    pub primary: bool,
}

impl<'r> Btn<'r> {
    pub fn tap(tap: Tap) -> Self {
        Btn {
            enabled: true,
            reason: None,
            tap,
            icon: None,
            primary: false,
        }
    }
    pub fn primary(mut self) -> Self {
        self.primary = true;
        self
    }
    pub fn primary_if(mut self, on: bool) -> Self {
        self.primary = on;
        self
    }
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    /// A control that cannot be used right now, and why.
    pub fn disabled(mut self, reason: &'r str) -> Self {
        self.enabled = false;
        self.reason = Some(reason);
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Envelope,
    Chevron,
    Coin,
    Check,
    Cross,
    Pin,
    Waves,
    Rings,
    Crown,
    Book,
    Heron,
}

impl<'a> Cx<'a> {
    pub fn top(&self) -> Screen {
        *self.stack.last().unwrap_or(&Screen::Title)
    }

    /// A size in dp scaled by the player's text setting.
    pub fn t(&self, base: f32) -> f32 {
        base * self.text_scale
    }

    pub fn abs(&self, r: Rect) -> Rect {
        Rect {
            min: self.list.to_abs(r.min),
            max: self.list.to_abs(r.max),
        }
    }

    pub fn view(&self, key: &str) -> View {
        self.views.get(&id(key)).copied().unwrap_or_default()
    }

    pub fn view_id(&self, key: u64) -> View {
        self.views.get(&key).copied().unwrap_or_default()
    }

    /// Shapes and draws text at `pos`. Returns the drawn size.
    pub fn text(&mut self, pos: Vec2, s: &str, style: TextStyle) -> Vec2 {
        self.text.text(self.list, pos, s, &style, None)
    }

    /// Wrapped text in `r`, top-aligned. Returns the height used.
    pub fn paragraph(&mut self, r: Rect, s: &str, style: TextStyle) -> f32 {
        let laid = self.text.layout(s, &style, Some(r.w()));
        let h = laid.height;
        self.text.draw(self.list, r.min, &laid, &style, Some(r.w()));
        h
    }

    /// Single-line text in `r`, vertically centred and aligned. Shrinks to fit down to the minimum
    /// size; a label that still does not fit is wrapped rather than clipped.
    pub fn label(&mut self, r: Rect, s: &str, mut style: TextStyle) {
        let fitted = self.fit(s, style, r.w());
        style.size = fitted.size;
        let laid = self.text.layout(s, &style, Some(r.w()));
        let y = r.min.y + ((r.h() - laid.height) * 0.5).max(0.0);
        self.text
            .draw(self.list, Vec2::new(r.min.x, y), &laid, &style, Some(r.w()));
    }

    /// The largest size, not below the minimum, at which `s` fits in `max_w`.
    pub fn fit(&mut self, s: &str, style: TextStyle, max_w: f32) -> TextStyle {
        let min = (theme::MIN_TEXT_DP * self.text_scale.min(1.0)).max(10.0);
        let mut st = style;
        loop {
            let w = self.text.measure(s, &st, None).x;
            if w <= max_w || st.size <= min {
                return st;
            }
            st.size = (st.size - 0.5).max(min);
        }
    }

    /// Measures a paragraph.
    pub fn layout(&mut self, s: &str, style: &TextStyle, max_w: Option<f32>) -> Laid {
        self.text.layout(s, style, max_w)
    }

    /// Registers a scroll or zoom region. Returns its id, for [`View`] lookups.
    pub fn region(&mut self, key: &str, r: Rect, zoom: bool) -> u64 {
        self.region_base(key, r, zoom, 1.0)
    }

    /// As [`Cx::region`], with the content laid out at `base` before the view's zoom.
    pub fn region_base(&mut self, key: &str, r: Rect, zoom: bool, base: f32) -> u64 {
        let rid = id(key);
        let abs = self.abs(r);
        self.hits.push(Hit {
            id: rid,
            rect: abs,
            clip: self.list.current_clip(),
            kind: HitKind::Region { zoom },
            tap: Tap::None,
            enabled: true,
            reason: None,
            base,
        });
        rid
    }

    /// A control. Enforces the 48 dp minimum by growing the target about its centre.
    pub fn button(&mut self, key: &str, r: Rect, label: &str, b: Btn<'_>) -> bool {
        let r = min_target(r);
        let abs = self.abs(r);
        let hid = id(key);
        let focused = self.focus == Some(hid);
        let hovered = self.hover == Some(hid);
        let pressed = self.pressed == Some(hid) && b.enabled;
        let shift = if pressed { 1.0 } else { 0.0 };
        let draw_r = Rect::new(r.min.x, r.min.y + shift, r.w(), r.h());

        let (fill_top, fill_bot, rim, ink) = if !b.enabled {
            (
                theme::PANEL_LO.mix(theme::DISABLED, 0.4),
                theme::PANEL_LO,
                theme::GOLD_DARK.alpha(0.6),
                theme::DISABLED_INK,
            )
        } else if b.primary {
            (
                theme::PARCHMENT,
                theme::PARCHMENT_SHADE,
                theme::GOLD,
                theme::INK_DARK,
            )
        } else if hovered || pressed {
            (
                theme::PANEL_HI.mix(theme::GOLD, 0.12),
                theme::PANEL,
                theme::GOLD,
                theme::INK,
            )
        } else {
            (theme::PANEL_HI, theme::PANEL, theme::GOLD, theme::INK)
        };
        let fill_top = if pressed && b.enabled {
            fill_top.mix(theme::PANEL_LO, 0.25)
        } else {
            fill_top
        };
        let fill_bot = if pressed && b.enabled {
            fill_bot.mix(theme::PANEL_LO, 0.25)
        } else {
            fill_bot
        };
        let shape = super::draw::round_rect_points(draw_r, 4.0, self.list.px_per_dp);
        // Gradient body: a fill, then a lighter top band.
        self.list.fill_poly(&shape, fill_bot);
        let top_band = Rect::new(
            draw_r.min.x + 2.0,
            draw_r.min.y + 2.0,
            draw_r.w() - 4.0,
            draw_r.h() * 0.5,
        );
        self.list.rect_gradient(
            top_band,
            fill_top.alpha(0.9),
            fill_top.alpha(0.9),
            fill_top.alpha(0.0),
            fill_top.alpha(0.0),
        );
        self.list.stroke(&shape, 1.4, rim, true);
        let inner = draw_r.inset(3.5);
        self.list.stroke(
            &super::draw::round_rect_points(inner, 2.0, self.list.px_per_dp),
            0.7,
            rim.alpha(0.5),
            true,
        );
        if focused {
            let ring = super::draw::round_rect_points(draw_r.inset(-3.0), 6.0, self.list.px_per_dp);
            self.list.stroke(&ring, 2.0, theme::FOCUS, true);
        }
        let mut text_r = draw_r.inset(10.0);
        if let Some(icon) = b.icon {
            let s = draw_r.h() * 0.36;
            let ic = Rect::new(draw_r.min.x + 12.0, draw_r.center().y - s * 0.5, s, s);
            let c = ic.center();
            let col = if b.enabled {
                theme::GOLD_LIGHT
            } else {
                theme::DISABLED_INK
            };
            draw_icon(self.list, icon, c, s * 0.5, col);
            text_r.min.x = ic.max.x + 8.0;
        }
        let size = self.t(theme::BODY_DP);
        let style =
            TextStyle::new(size, if b.primary { Face::Bold } else { Face::Medium }, ink).align(Align::Center);
        self.label(text_r, label, style);
        self.hits.push(Hit {
            id: hid,
            rect: abs,
            clip: self.list.current_clip(),
            kind: HitKind::Button,
            tap: b.tap.clone(),
            enabled: b.enabled,
            reason: b.reason.map(|s| s.to_string()),
            base: 1.0,
        });
        // Report the tap state to the caller so it can show what changed.
        b.enabled
    }

    /// Registers a control without drawing it, for targets that are drawn by hand (map pins, tree nodes).
    pub fn hit(&mut self, key: &str, r: Rect, tap: Tap, enabled: bool) {
        let abs = self.abs(r);
        self.hits.push(Hit {
            id: id(key),
            rect: abs,
            clip: self.list.current_clip(),
            kind: HitKind::Button,
            tap,
            enabled,
            reason: None,
            base: 1.0,
        });
    }

    /// A tappable row of a list, drawn by the caller.
    pub fn hit_row(&mut self, key: &str, r: Rect, tap: Tap) {
        self.hit(key, r, tap, true);
    }

    /// A framed dark panel with gold rules and notched corners.
    pub fn panel(&mut self, r: Rect) {
        let shape = super::draw::round_rect_points(r, 3.0, self.list.px_per_dp);
        self.list.rect_gradient(
            r,
            theme::PANEL_HI.alpha(0.96),
            theme::PANEL.alpha(0.96),
            theme::PANEL_LO.alpha(0.98),
            theme::PANEL.alpha(0.96),
        );
        let _ = shape;
        ornament::gold_frame(self.list, r, 9.0, theme::GOLD);
    }

    /// Darker parchment for the left leaf of the Journal.
    pub fn parchment_dark(&mut self, r: Rect, _lit: bool) {
        self.list
            .rect_gradient(r, theme::PANEL_HI, theme::PANEL, theme::PANEL_LO, theme::PANEL);
        ornament::gold_frame(self.list, r, 8.0, theme::GOLD_DARK);
    }

    /// Parchment for the bound book and letters.
    pub fn parchment(&mut self, r: Rect) {
        self.list.rect_gradient(
            r,
            theme::PARCHMENT,
            theme::PARCHMENT_SHADE.mix(theme::PARCHMENT, 0.5),
            theme::PARCHMENT_SHADE,
            theme::PARCHMENT,
        );
        ornament::gold_frame(self.list, r, 8.0, theme::GOLD_DARK);
    }

    /// A portrait of a person: the registered texture if any, otherwise the silhouette.
    pub fn portrait(&mut self, who: PersonId, c: Vec2, r: f32) {
        let has = self.portraits.contains_key(&who);
        let tint = portrait_tint(who);
        portrait::portrait(self.list, c, r, has, tint);
    }

    /// The heading strip of a panel, centred.
    pub fn title(&mut self, r: Rect, s: &str, size: f32, face: Face) {
        let style = TextStyle::new(self.t(size), face, theme::GOLD_LIGHT).align(Align::Center);
        self.label(r, s, style);
    }

    /// Draws a notice (a disabled control's reason, or a message) along the bottom of `r`.
    pub fn notice_line(&mut self, r: Rect) {
        if let Some(s) = self.notice {
            let s = s.to_string();
            let bg = Rect::new(
                r.min.x,
                r.max.y - self.t(theme::BODY_DP) * 2.0,
                r.w(),
                self.t(theme::BODY_DP) * 2.0,
            );
            self.list.rect(bg, theme::BACKDROP.alpha(0.92));
            let style = TextStyle::new(self.t(theme::BODY_DP), Face::Medium, theme::INK).align(Align::Center);
            self.label(bg.inset(8.0), &s, style);
        }
    }
}

/// Grows a rectangle about its centre to the minimum target size.
pub fn min_target(r: Rect) -> Rect {
    let w = r.w().max(theme::MIN_TARGET_DP);
    let h = r.h().max(theme::MIN_TARGET_DP);
    if w == r.w() && h == r.h() {
        return r;
    }
    let c = r.center();
    Rect::new(c.x - w * 0.5, c.y - h * 0.5, w, h)
}

/// A colour for a person's silhouette, so people read apart. Muted, dark.
pub fn portrait_tint(who: PersonId) -> Color {
    let v = who.0 as u32;
    let hue = [0x2c3e5c, 0x4a3a2c, 0x3b4a3a, 0x4a2f33, 0x2f3d4d, 0x3c3a4f];
    Color::hex(hue[(v as usize) % hue.len()])
}

/// Draws an icon in the square of half-size `s` centred on `c`.
pub fn draw_icon(list: &mut DrawList, icon: Icon, c: Vec2, s: f32, color: Color) {
    match icon {
        Icon::Envelope => {
            let r = Rect::new(c.x - s, c.y - s * 0.7, s * 2.0, s * 1.4);
            ornament::envelope(list, r, color.alpha(0.2), color);
        }
        Icon::Chevron => ornament::chevron_right(list, c, s * 1.6, color),
        Icon::Coin => ornament::coin(list, c, s),
        Icon::Check => ornament::check(list, c, s * 0.8, color),
        Icon::Cross => ornament::cross(list, c, s * 0.8, color),
        Icon::Pin => ornament::pin(list, c, s * 1.8, color),
        Icon::Waves => ornament::waves(list, Rect::new(c.x - s, c.y - s * 0.6, s * 2.0, s * 1.2), color),
        Icon::Rings => ornament::rings(list, c, s * 1.4, color),
        Icon::Crown => ornament::crown(list, c, s, color),
        Icon::Book => ornament::book(
            list,
            Rect::new(c.x - s, c.y - s * 0.8, s * 2.0, s * 1.6),
            color,
            theme::PARCHMENT,
        ),
        Icon::Heron => ornament::heron_shield(list, Rect::new(c.x - s * 0.8, c.y - s, s * 1.6, s * 2.0)),
    }
}
