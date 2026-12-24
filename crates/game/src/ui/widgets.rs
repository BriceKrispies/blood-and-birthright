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
    /// Where text and faces have been drawn, so that a passing notice can find room between them.
    pub inked: Vec<Rect>,
    pub focus: Option<u64>,
    pub hover: Option<u64>,
    pub pressed: Option<u64>,
    pub sel: &'a Selection,
    pub settings: &'a Settings,
    pub views: &'a HashMap<u64, View>,
    pub likenesses: Option<&'a portrait::Likenesses>,
    pub notice: Option<&'a str>,
    pub device: Device,
    pub time: f32,
    pub stack: &'a [Screen],
    /// The person close enough to deal with.
    pub reach: Option<PersonId>,
    /// Everyone who can be dealt with from here, as the shell found them.
    pub company: Option<&'a [PersonId]>,
    /// Compass bearing the player faces, radians clockwise from north.
    pub heading: f32,
    /// The player's feet in the opening set's metres, x and z, when the shell knows them.
    pub position: Option<Vec2>,
    pub plan: &'a super::plan::Plan,
    pub near_prop: Option<bb_sim::ItemId>,
    pub travelling: Option<bb_sim::Spot>,
    /// The control the screen being drawn offers to Enter before any arrow key.
    pub preferred: Option<u64>,
    pub person_at: Option<[Vec2; 2]>,
}

/// Options for a button.
pub struct Btn<'r> {
    pub enabled: bool,
    pub reason: Option<&'r str>,
    pub tap: Tap,
    pub icon: Option<Icon>,
    pub primary: bool,
    /// One of a row of tabs, and whether it is the one open. A tab is not a deed and does not look like one.
    pub tab: Option<bool>,
    /// The bound key, shown as a key cap when a keyboard or mouse is in use.
    pub key: Option<&'r str>,
}

impl<'r> Btn<'r> {
    pub fn tap(tap: Tap) -> Self {
        Btn {
            enabled: true,
            reason: None,
            tap,
            icon: None,
            primary: false,
            tab: None,
            key: None,
        }
    }
    pub fn key(mut self, key: &'r str) -> Self {
        self.key = Some(key);
        self
    }
    pub fn primary(mut self) -> Self {
        self.primary = true;
        self
    }
    pub fn primary_if(mut self, on: bool) -> Self {
        self.primary = on;
        self
    }
    pub fn tab(mut self, open: bool) -> Self {
        self.tab = Some(open);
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
    Journal,
    Sun,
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
        self.inked.push(Rect::new(r.min.x, r.min.y, r.w(), h));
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
        self.inked.push(Rect::new(r.min.x, y, r.w(), laid.height));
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
            told: true,
            base,
        });
        rid
    }

    /// Names the control Enter takes on this screen. The first to be named stands.
    pub fn prefer(&mut self, key: &str) {
        self.preferred.get_or_insert(id(key));
    }

    fn reason_style(&self) -> TextStyle {
        TextStyle::new(self.t(theme::MIN_TEXT_DP), Face::Italic, theme::INK_MUTED).align(Align::Center)
    }

    /// The heights of a greyed button's label and of the reason under it, in a button's words `wide`.
    fn reason_heights(&mut self, why: &str, wide: f32) -> (f32, f32) {
        let st = self.reason_style();
        (
            self.t(theme::BODY_DP) * 1.2,
            self.layout(why, &st, Some(wide)).height,
        )
    }

    /// How tall a button `w` wide has to be to say why it is greyed, and no lower than `least`.
    pub fn greyed_height(&mut self, why: Option<&str>, w: f32, least: f32) -> f32 {
        let Some(why) = why else { return least };
        let (lh, rh) = self.reason_heights(why, w - 16.0);
        least.max((lh + rh + 4.0).ceil())
    }

    /// Everyone who can be dealt with from where the player stands.
    pub fn company(&self) -> Vec<PersonId> {
        self.company.map_or_else(
            || super::screens::people::at_spot(self.world, self.world.player_spot),
            <[PersonId]>::to_vec,
        )
    }

    /// Whether this person can be dealt with from where the player stands.
    pub fn is_here(&self, who: PersonId) -> bool {
        self.world.people.get(&who).is_some_and(|p| p.alive) && self.company().contains(&who)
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
        // The frame is drawn on the edge of what is touched, so what is seen is as large as the target.
        let draw_r = Rect::new(r.min.x, r.min.y + shift, r.w(), r.h());

        let (fill_top, fill_bot, rim, ink) = if !b.enabled {
            (
                theme::PANEL_LO.mix(theme::DISABLED, 0.3),
                theme::PANEL_LO,
                theme::GOLD_DARK.alpha(0.75),
                theme::DISABLED_INK,
            )
        } else if b.primary {
            (
                theme::PLAQUE_HI,
                theme::PLAQUE,
                theme::GOLD_LIGHT,
                theme::INK_DARK,
            )
        } else if b.tab == Some(true) {
            (
                theme::PANEL_HI.mix(theme::GOLD, 0.1),
                theme::PANEL_HI,
                theme::GOLD_LIGHT,
                theme::INK,
            )
        } else if hovered || pressed {
            (
                theme::PANEL_HI.mix(theme::GOLD, 0.16),
                theme::PANEL,
                theme::GOLD_LIGHT,
                theme::INK,
            )
        } else if b.tab == Some(false) {
            (
                theme::PANEL_LO,
                theme::PANEL_LO,
                theme::GOLD_DARK.alpha(0.7),
                theme::INK,
            )
        } else {
            (theme::PANEL_HI, theme::PANEL_LO, theme::GOLD, theme::INK)
        };
        let dim = if pressed { 0.25 } else { 0.0 };
        let (fill_top, fill_bot) = (
            fill_top.mix(theme::PANEL_LO, dim),
            fill_bot.mix(theme::PANEL_LO, dim),
        );
        self.list
            .rect_gradient(draw_r.inset(2.0), fill_top, fill_top, fill_bot, fill_bot);
        ornament::gold_frame(self.list, draw_r, 7.0, rim);
        // The open tab is underlined.
        if b.tab == Some(true) {
            let bar = Rect::new(draw_r.min.x + 10.0, draw_r.max.y - 7.0, draw_r.w() - 20.0, 4.0);
            self.list.rect(bar, theme::GOLD_LIGHT);
        }
        if focused {
            let ring = super::draw::round_rect_points(draw_r.inset(-3.0), 6.0, self.list.px_per_dp);
            self.list.stroke(&ring, 2.0, theme::FOCUS, true);
        }
        let face = if b.primary { Face::Bold } else { Face::Medium };
        let gold = if !b.enabled {
            theme::DISABLED_INK
        } else if b.primary {
            theme::INK_DARK
        } else {
            theme::GOLD_LIGHT
        };
        // A greyed control says why under its label. A frame with no words of its own has them written by its
        // caller, the reason among them.
        let mut told = true;
        match b.reason.filter(|_| !b.enabled && !label.is_empty()) {
            Some(why) => {
                let wide = draw_r.w() - 16.0;
                let (lh, rh) = self.reason_heights(why, wide);
                if lh + rh <= draw_r.h() - 2.0 {
                    let y = draw_r.min.y + (draw_r.h() - lh - rh) * 0.5;
                    let top = Rect::new(draw_r.min.x + 8.0, y, wide, lh);
                    self.prompt(top, b.icon, b.key, label, face, ink, gold);
                    let st = self.reason_style();
                    self.paragraph(Rect::new(top.min.x, top.max.y, wide, rh), why, st);
                } else {
                    told = false;
                    self.prompt(draw_r.inset(8.0), b.icon, b.key, label, face, ink, gold);
                }
            }
            None => self.prompt(draw_r.inset(8.0), b.icon, b.key, label, face, ink, gold),
        }
        self.hits.push(Hit {
            id: hid,
            rect: abs,
            clip: self.list.current_clip(),
            kind: HitKind::Button,
            tap: b.tap.clone(),
            enabled: b.enabled,
            reason: b.reason.map(|s| s.to_string()),
            told,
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
            told: true,
            base: 1.0,
        });
    }

    /// Lights a hand-drawn control while it is under the mouse, and rings it when it has focus.
    pub fn hot(&mut self, key: &str, r: Rect) {
        let k = id(key);
        if self.hover == Some(k) || self.pressed == Some(k) {
            self.list.rect(r.inset(3.0), theme::GOLD_LIGHT.alpha(0.09));
        }
        if self.focus == Some(k) {
            let ring = super::draw::round_rect_points(r.inset(-2.0), 6.0, self.list.px_per_dp);
            self.list.stroke(&ring, 2.0, theme::FOCUS, true);
        }
    }

    /// A tappable row of a list, drawn by the caller.
    pub fn hit_row(&mut self, key: &str, r: Rect, tap: Tap) {
        self.hit(key, r, tap, true);
    }

    /// Whether prompts name keys: a keyboard or mouse was used last.
    pub fn keys(&self) -> bool {
        self.device != Device::Touch
    }

    /// The width of a key cap for `key`.
    pub fn key_width(&mut self, key: &str) -> f32 {
        let st = TextStyle::new(self.t(theme::KEY_DP), Face::Medium, theme::INK);
        (self.text.measure(key, &st, None).x + 14.0).max(self.t(theme::KEY_DP) * 1.6)
    }

    /// A key cap centred on `c`. Returns its width.
    pub fn key_cap(&mut self, c: Vec2, key: &str) -> f32 {
        let w = self.key_width(key);
        let h = self.t(theme::KEY_DP) * 1.5;
        let r = Rect::new(c.x - w * 0.5, c.y - h * 0.5, w, h);
        ornament::key_cap(self.list, r);
        let st = TextStyle::new(self.t(theme::KEY_DP), Face::Medium, theme::IVORY).align(Align::Center);
        self.label(r, key, st);
        w
    }

    /// Icon, key cap (only for keyboard and mouse) and words, centred together in `r`.
    #[allow(clippy::too_many_arguments)]
    pub fn prompt(
        &mut self,
        r: Rect,
        icon: Option<Icon>,
        key: Option<&str>,
        label: &str,
        face: Face,
        ink: Color,
        mark: Color,
    ) {
        let key = key.filter(|_| self.keys());
        let gap = 8.0;
        let icon_w = if icon.is_some() {
            (r.h() * 0.62).min(24.0) + gap
        } else {
            0.0
        };
        let key_w = match key {
            Some(k) => self.key_width(k) + gap,
            None => 0.0,
        };
        let style = TextStyle::new(self.t(theme::BODY_DP), face, ink);
        let room = (r.w() - icon_w - key_w).max(10.0);
        let style = self.fit(label, style, room);
        let text_w = self.text.measure(label, &style, None).x.min(room);
        let mut x = r.min.x + ((r.w() - icon_w - key_w - text_w) * 0.5).max(0.0);
        if let Some(icon) = icon {
            let s = icon_w - gap;
            draw_icon(
                self.list,
                icon,
                Vec2::new(x + s * 0.5, r.center().y),
                s * 0.45,
                mark,
            );
            x += icon_w;
        }
        if let Some(k) = key {
            self.key_cap(Vec2::new(x + (key_w - gap) * 0.5, r.center().y), k);
            x += key_w;
        }
        if !label.is_empty() {
            self.label(Rect::new(x, r.min.y, text_w + 2.0, r.h()), label, style);
        }
    }

    /// A great panel: woven cloth, a double gold rule and gold scrollwork in the corners.
    pub fn panel(&mut self, r: Rect) {
        ornament::weave(
            self.list,
            r,
            theme::PANEL_HI.alpha(0.97),
            theme::PANEL_LO.alpha(0.98),
        );
        ornament::gold_frame(self.list, r, 8.0, theme::GOLD);
        let s = (r.w().min(r.h()) * 0.16).min(42.0);
        if s >= 16.0 {
            for (c, d) in [
                (r.min, Vec2::new(1.0, 1.0)),
                (Vec2::new(r.max.x, r.min.y), Vec2::new(-1.0, 1.0)),
                (r.max, Vec2::new(-1.0, -1.0)),
                (Vec2::new(r.min.x, r.max.y), Vec2::new(1.0, -1.0)),
            ] {
                ornament::filigree(self.list, c + d * 3.0, d, s, theme::GOLD.alpha(0.85));
            }
        }
    }

    /// A small dark plate behind text that lies over the world.
    pub fn plate(&mut self, r: Rect) {
        self.list.rect(r.inset(-2.0), Color::rgba(0, 0, 0, 70));
        self.list.rect_gradient(
            r,
            theme::PANEL_HI.alpha(0.9),
            theme::PANEL_HI.alpha(0.9),
            theme::PANEL_LO.alpha(0.92),
            theme::PANEL_LO.alpha(0.92),
        );
        ornament::gold_frame(self.list, r, 7.0, theme::GOLD);
    }

    /// Darker cloth for the left leaf of the Journal.
    pub fn parchment_dark(&mut self, r: Rect, _lit: bool) {
        ornament::weave(self.list, r, theme::PANEL_HI, theme::PANEL_LO);
        ornament::gold_frame(self.list, r.inset(5.0), 9.0, theme::GOLD);
    }

    /// Vellum for the bound book and letters.
    pub fn parchment(&mut self, r: Rect) {
        self.list.rect_gradient(
            r,
            theme::PAGE,
            theme::PAGE.mix(theme::PAGE_SHADE, 0.45),
            theme::PAGE_SHADE,
            theme::PAGE,
        );
        ornament::gold_frame(self.list, r.inset(5.0), 9.0, theme::GOLD_DARK);
    }

    /// What the illustration of a person needs to know.
    pub fn sitter(&self, who: PersonId) -> portrait::Sitter {
        let p = self.world.people.get(&who);
        portrait::Sitter {
            who,
            age: p.map_or(30, |p| self.world.now.date().year - p.born),
            woman: p.is_some_and(|p| p.pronoun == bb_sim::world::Pronoun::She),
            alive: p.is_none_or(|p| p.alive),
        }
    }

    /// A portrait of a person: the registered texture if any, otherwise the illustration.
    pub fn portrait(&mut self, who: PersonId, c: Vec2, r: f32) {
        let sitter = self.sitter(who);
        let face = crate::cast::costume(self.world, who)[0];
        portrait::portrait(self.list, c, r, self.likenesses, face, sitter);
        self.inked.push(Rect::new(c.x - r, c.y - r, r * 2.0, r * 2.0));
    }

    /// Whether there is a painted likeness of this person, not only a drawing.
    pub fn has_likeness(&self, who: PersonId, r: f32) -> bool {
        let face = crate::cast::costume(self.world, who)[0];
        let across = r * 2.0 * self.list.px_per_dp;
        self.likenesses.is_some_and(|l| l.find(face, across).is_some())
    }

    /// The heading strip of a panel, centred.
    pub fn title(&mut self, r: Rect, s: &str, size: f32, face: Face) {
        let style = TextStyle::new(self.t(size), face, theme::GOLD_LIGHT).align(Align::Center);
        self.label(r, s, style);
    }

    /// A heading centred in `r` in the given colour.
    pub fn title_in(&mut self, r: Rect, s: &str, size: f32, face: Face, color: Color) {
        let style = TextStyle::new(self.t(size), face, color).align(Align::Center);
        self.label(r, s, style);
    }

    /// Draws a notice (a disabled control's reason, or a message) on a small framed plate in the lower half
    /// of `r`, in the lowest room that no control takes. Titles and the compass are all along the top.
    pub fn notice_line(&mut self, r: Rect) {
        let Some(s) = self.notice else {
            return;
        };
        let s = s.to_string();
        let style = TextStyle::new(self.t(theme::MIN_TEXT_DP), Face::Medium, theme::INK).align(Align::Center);
        let phone = self.layout == Layout::Phone;
        let most = r.w().min(if phone { 400.0 } else { 520.0 });
        let one = self.text.measure(&s, &style, None).x;
        let w = (one + 30.0).min(most);
        let tall = self.text.measure(&s, &style, Some(w - 24.0)).y + 12.0;
        let columns = [r.center().x - w * 0.5, r.min.x + 8.0, r.max.x - w - 8.0];
        let lowest = r.max.y - tall - 4.0;
        let pressed = |plate: &Rect| {
            self.hits
                .iter()
                .any(|h| h.kind == HitKind::Button && !h.rect.intersect(plate).is_empty())
        };
        let written = |plate: &Rect| self.inked.iter().any(|i| !i.intersect(plate).is_empty());
        let places = || {
            (0..)
                .map(|i| lowest - i as f32 * 8.0)
                .take_while(|y| *y > r.center().y)
                .flat_map(|y| columns.map(|x| Rect::new(x, y, w, tall)))
        };
        // Clear of controls, and if it can be of words and faces too.
        let plate = places()
            .find(|p| !pressed(p) && !written(p))
            .or_else(|| places().find(|p| !pressed(p)))
            .unwrap_or_else(|| Rect::new(columns[0], lowest, w, tall));
        self.list.rect(plate, theme::PANEL_LO.alpha(0.95));
        ornament::gold_frame(self.list, plate, 7.0, theme::GOLD);
        let room = Rect::new(
            plate.min.x + 12.0,
            plate.min.y + 6.0,
            plate.w() - 24.0,
            plate.h() - 12.0,
        );
        self.paragraph(room, &s, style);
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

/// Draws an icon in the square of half-size `s` centred on `c`.
pub fn draw_icon(list: &mut DrawList, icon: Icon, c: Vec2, s: f32, color: Color) {
    match icon {
        Icon::Envelope => {
            let r = Rect::new(c.x - s, c.y - s * 0.7, s * 2.0, s * 1.4);
            ornament::envelope(list, r, color.alpha(0.2), color);
        }
        Icon::Journal => ornament::book(
            list,
            Rect::new(c.x - s * 1.1, c.y - s * 0.85, s * 2.2, s * 1.7),
            theme::GOLD_DARK,
            color,
        ),
        Icon::Sun => ornament::sun(list, c, s, color),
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
            Rect::new(c.x - s * 1.1, c.y - s * 0.85, s * 2.2, s * 1.7),
            theme::GOLD_DARK,
            color,
        ),
        Icon::Heron => ornament::heron_shield(list, Rect::new(c.x - s * 0.8, c.y - s, s * 1.6, s * 2.0)),
    }
}
