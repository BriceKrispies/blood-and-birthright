//! Colours sampled by eye from the references (see docs/REFERENCES.md). Values are sRGB.
use super::draw::Color;

pub const BACKDROP: Color = Color::hex(0x0b1422);
pub const PANEL: Color = Color::hex(0x15233b);
pub const PANEL_HI: Color = Color::hex(0x1e3152);
pub const PANEL_LO: Color = Color::hex(0x0e1828);
pub const GOLD: Color = Color::hex(0xd6a94e);
pub const GOLD_LIGHT: Color = Color::hex(0xf3d98c);
pub const GOLD_DARK: Color = Color::hex(0x7d5f27);
pub const INK: Color = Color::hex(0xf2e8cf);
pub const INK_MUTED: Color = Color::hex(0xb9b09a);
pub const INK_DARK: Color = Color::hex(0x2b1d12);
pub const PARCHMENT: Color = Color::hex(0xe9dbb5);
pub const PARCHMENT_SHADE: Color = Color::hex(0xd3bf8f);
pub const RUST: Color = Color::hex(0x9b4a2b);
pub const RUST_LIGHT: Color = Color::hex(0xc2683a);
pub const LEAF_GOLD: Color = Color::hex(0xc4963d);
pub const LEAF_GREEN: Color = Color::hex(0x6f7d35);
pub const HERON_BLUE: Color = Color::hex(0x1f3c6b);
pub const SEAL_RED: Color = Color::hex(0x9c2a25);
pub const POSITIVE: Color = Color::hex(0x8fd16b);
pub const NEGATIVE: Color = Color::hex(0xe07a5c);
pub const DISABLED: Color = Color::hex(0x5e5b54);
pub const DISABLED_INK: Color = Color::hex(0x9a958a);
pub const FOCUS: Color = Color::hex(0xffe9a0);
pub const WATER: Color = Color::hex(0x3d7aa6);
pub const LAND: Color = Color::hex(0x7f9a4a);
pub const WHEAT: Color = Color::hex(0xd8b75a);

/// Smallest touch target on either side, in dp (brief, section 12).
pub const MIN_TARGET_DP: f32 = 48.0;
/// Body text, in dp, at the default setting.
pub const BODY_DP: f32 = 17.0;
/// The smallest a label may be shrunk to before it wraps, in dp.
pub const MIN_TEXT_DP: f32 = 16.0;
