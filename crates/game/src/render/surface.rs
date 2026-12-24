//! What each kind of surface looks like at arm's length: which of the shared close-range layers lies over it,
//! and how weather has treated it.
use glam::Vec4;

/// Shared by every model, in the order of the constants below. Red is how light the grain is, green and blue its slope.
/// Made by `tools/blender/environment/env_photo.py`.
pub const LAYERS: [&[u8]; 11] = [
    include_bytes!("surfaces/grunge.jpg"),
    include_bytes!("surfaces/ripples.jpg"),
    include_bytes!("surfaces/stone.jpg"),
    include_bytes!("surfaces/plaster.jpg"),
    include_bytes!("surfaces/wood.jpg"),
    include_bytes!("surfaces/cloth.jpg"),
    include_bytes!("surfaces/grit.jpg"),
    include_bytes!("surfaces/turf.jpg"),
    include_bytes!("surfaces/bark.jpg"),
    include_bytes!("surfaces/metal.jpg"),
    include_bytes!("surfaces/wicker.jpg"),
];
const STONE: f32 = 2.0;
const PLASTER: f32 = 3.0;
const WOOD: f32 = 4.0;
const CLOTH: f32 = 5.0;
const GRIT: f32 = 6.0;
const TURF: f32 = 7.0;
const BARK: f32 = 8.0;
const METAL: f32 = 9.0;
const WICKER: f32 = 10.0;

/// Materials that have no picture, or a grey one: their colour is painted on the vertices, shade and all. Elsewhere the
/// brightness of a vertex is only how much sky reaches it.
pub const PAINTED: [&str; 10] = [
    "petal", "paint", "cloth", "linen", "sacking", "wicker", "clay", "rind", "board", "rug",
];

/// How the wind and the river move a material, by its name: the kind of motion the vertex stage knows, or 0. Cloth, hung
/// things, flags and boats carry it as the first word, which `plain` takes off again.
pub fn motion(name: &str) -> f32 {
    match name {
        "canopy" | "leaves" => 5.0,
        "tuft" => 6.0,
        "smoke" => 7.0,
        "flame" | "ember" => 8.0,
        _ => match name.split_once('_') {
            Some(("wind", _)) => 1.0,
            Some(("swing", _)) => 2.0,
            Some(("afloat", _)) => 3.0,
            Some(("fly", _)) => 4.0,
            _ => 0.0,
        },
    }
}

/// The name of a material without the word for how it moves.
pub fn plain(name: &str) -> &str {
    match name.split_once('_') {
        Some(("wind" | "swing" | "afloat" | "fly", rest)) => rest,
        _ => name,
    }
}

/// The two vectors the shader reads. `grain`: layer (below 0: none), repeats of the layer to one of the texture
/// (below 0: repeats to a metre of the world), how much it lightens and darkens, how much it bends the light.
/// `wear`: broad stains, dirt from the ground, moss, runs of rain.
pub struct Finish {
    pub grain: Vec4,
    pub wear: Vec4,
}

/// By the exact name of a material of the environment kit. Anything else, people above all, is left as it is.
pub fn finish(name: &str) -> Finish {
    // Metres one repeat of the model's own texture covers, as in `SPECS` of env_common.py; 0 where it has none.
    // Then metres of one repeat of the layer.
    let name = plain(name);
    let (tile, layer, size, light, bump) = match name {
        "stone" | "stone_in" => (2.4, STONE, 0.9, 0.40, 0.6),
        "stone_old" => (2.4, STONE, 1.0, 0.45, 0.6),
        "trim" | "trim_in" => (1.6, STONE, 0.8, 0.45, 0.7),
        "castle" => (8.0, STONE, 3.0, 0.45, 0.6),
        "rock" => (14.0, STONE, 2.4, 0.9, 1.5),
        "floor" | "flag" | "wet_flag" => (2.4, STONE, 1.1, 0.35, 0.5),
        "cobble" | "wet_cobble" => (2.0, GRIT, 0.9, 0.5, 0.7),
        "plaster" | "vault" => (2.0, PLASTER, 0.9, 0.7, 1.0),
        "timber" => (0.75, WOOD, 0.24, 1.2, 1.5),
        "oak" => (0.9, WOOD, 0.3, 0.9, 1.0),
        "planks" => (2.0, WOOD, 0.8, 0.6, 0.8),
        "roof" => (1.6, STONE, 0.7, 0.7, 0.8),
        "slate" => (1.8, STONE, 0.7, 0.45, 0.5),
        "thatch" => (1.6, TURF, 0.9, 0.5, 0.8),
        "dirt" | "wet_dirt" => (3.0, GRIT, 1.1, 0.45, 0.6),
        "verge" => (0.0, GRIT, 1.1, 0.45, 0.6),
        "field" => (4.0, GRIT, 1.3, 0.8, 1.0),
        "meadow" => (3.2, TURF, 1.0, 1.0, 1.2),
        "canopy_hill" => (9.0, TURF, 5.0, 0.8, 1.0),
        "cloth" => (1.6, CLOTH, 0.35, 0.5, 0.6),
        "stripe" => (1.6, CLOTH, 0.4, 0.5, 0.7),
        "bark" => (0.0, BARK, 0.9, 1.3, 1.4),
        "iron" => (0.0, METAL, 0.5, 1.2, 0.8),
        "steel" | "gold" => (0.0, METAL, 0.4, 0.6, 0.4),
        "paint" => (0.0, PLASTER, 0.5, 0.5, 0.4),
        "linen" => (0.0, CLOTH, 0.45, 0.35, 0.5),
        "rug" => (0.0, CLOTH, 0.22, 0.9, 1.2),
        "sacking" => (0.0, CLOTH, 0.28, 1.1, 1.6),
        "wicker" => (0.25, WICKER, 0.25, 1.5, 1.8),
        "clay" => (0.0, PLASTER, 0.35, 0.5, 0.35),
        "rind" => (0.0, PLASTER, 0.30, 0.35, 0.10),
        "board" => (1.0, WOOD, 0.5, 0.9, 1.0),
        "signs" => (0.0, WOOD, 0.7, 0.5, 0.6),
        _ => (0.0, -1.0, 1.0, 0.0, 0.0),
    };
    let wear = match name {
        "stone_in" | "trim_in" | "vault" => Vec4::new(0.7, 0.8, 0.0, 0.25),
        "stone" | "trim" => Vec4::new(0.8, 1.0, 0.35, 0.8),
        "stone_old" => Vec4::new(0.9, 1.0, 0.8, 0.8),
        "castle" | "rock" => Vec4::new(1.0, 0.3, 0.3, 0.6),
        "plaster" => Vec4::new(0.8, 1.0, 0.25, 1.0),
        "floor" | "flag" | "cobble" | "wet_flag" | "wet_cobble" => Vec4::new(0.7, 0.0, 0.35, 0.0),
        "timber" | "planks" | "oak" | "board" => Vec4::new(0.7, 0.8, 0.12, 0.5),
        "slate" => Vec4::new(1.3, 0.0, 0.8, 0.5),
        "roof" | "thatch" => Vec4::new(1.0, 0.0, 0.7, 0.4),
        "dirt" | "wet_dirt" | "verge" | "field" | "meadow" | "canopy_hill" => Vec4::new(1.0, 0.0, 0.0, 0.0),
        "sacking" | "wicker" | "clay" => Vec4::new(0.7, 0.5, 0.0, 0.0),
        "stripe" | "cloth" | "linen" => Vec4::new(0.5, 0.2, 0.0, 0.5),
        "bark" => Vec4::new(0.6, 0.0, 0.5, 0.0),
        _ => Vec4::new(0.3, 0.2, 0.0, 0.0),
    };
    Finish {
        // Laid by the world, the layer needs its size: a negative number says so.
        grain: Vec4::new(
            layer,
            if tile > 0.0 { tile / size } else { -1.0 / size },
            light,
            bump,
        ),
        wear,
    }
}
