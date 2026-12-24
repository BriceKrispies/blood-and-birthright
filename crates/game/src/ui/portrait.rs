//! Round gold-rimmed portraits. Until a texture is registered for a person (rendered from the 3D model),
//! a dark silhouette stands in.
use super::draw::{Color, DrawList};
use super::theme;
use glam::Vec2;

/// A round portrait of radius `r` centred at `c`. `has_texture` says a rendered likeness exists;
/// it is accepted now and drawn once the renderer binds per-person textures.
pub fn portrait(list: &mut DrawList, c: Vec2, r: f32, has_texture: bool, tint: Color) {
    let _ = has_texture;
    list.circle(c, r + 2.2, theme::GOLD);
    list.circle(c, r + 0.6, theme::GOLD_DARK);
    list.circle(c, r, theme::BACKDROP);
    // Background: a dim glow from the top.
    list.circle(c - Vec2::new(0.0, r * 0.3), r * 0.7, theme::PANEL_HI.alpha(0.55));
    silhouette(list, c, r, tint);
    list.ring(c, r + 0.6, 0.9, theme::GOLD_LIGHT.alpha(0.6));
}

/// A head and shoulders in a single dark tone.
pub fn silhouette(list: &mut DrawList, c: Vec2, r: f32, tint: Color) {
    let body = tint.mix(Color::hex(0x05080e), 0.35);
    list.circle(
        c + Vec2::new(0.0, r * 0.36),
        r * 0.2,
        body.mix(Color::hex(0x05080e), 0.1).alpha(0.98),
    );
    // Shoulders: a rounded line from the left, rising to the neck, falling to the right, then the base.
    let shoulders: Vec<Vec2> = (0..=18)
        .map(|i| {
            let t = i as f32 / 18.0;
            let x = -0.82 + 1.64 * t;
            let y = 0.66 - (std::f32::consts::PI * t).sin() * 0.16 + (t - 0.5).powi(2) * 0.4;
            c + Vec2::new(x * r, y * r)
        })
        .chain([
            c + Vec2::new(r * 0.82, r * 1.3),
            c + Vec2::new(-r * 0.82, r * 1.3),
        ])
        .collect();
    list.fill_poly(&shoulders, body);
    list.circle(c + Vec2::new(0.0, -r * 0.12), r * 0.36, body);
}
