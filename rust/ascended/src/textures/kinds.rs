//! The eleven kinds of ground the game paints (`world/rules/made/inputs.wgsl` `painted`), in its order, and ice, which it paints as snow yet; the lights they are looked at by, how far from, on
//! what shape of ground.

use rules::environment::{Environment, Rock, rock_of};

/// A kind: its name; its folder of propositions (`ascended/textures/`); the cover whose colours it is shown in (`world/src/map/covers.rs` `TABLE`; 24, a
/// marsh, past it), one that lays it.
pub struct Kind {
    pub name: &'static str,
    pub folder: &'static str,
    pub cover: i32,
    /// The kind of the game's whose two layers it is painted in: its own, but for one the game has not yet.
    pub paints: usize,
}
const fn kind(name: &'static str, folder: &'static str, cover: i32, paints: usize) -> Kind {
    Kind { name, folder, cover, paints }
}
/// Ice (rust-plan/20, part 15).
pub const ICE: usize = 11;
pub const KINDS: [Kind; 12] = [
    kind("Grass", "grass", 5, 0),
    kind("Earth", "earth", 4, 1),
    kind("Litter", "litter", 4, 2),
    kind("Rock", "rock", 1, 3),
    kind("Scree", "scree", 1, 4),
    kind("Snow", "snow", 0, 5),
    kind("Sand", "sand", 15, 6),
    kind("Humus", "humus", 22, 7),
    kind("Gravel", "gravel", 11, 8),
    kind("Crust", "crust", 14, 9),
    kind("Mud", "mud", 24, 10),
    kind("Ice", "ice", 0, 5),
];
/// What may be laid on a kind, by its name and its file (`ascended/textures/on/`): a sheet of sixteen for the large ones, its first face, and of sixteen for the small.
pub const THINGS: [(&str, &str); 1] = [("Stones", "stones")];
/// The stones a world may be made of, in the order the ground is painted by them (`Frame::u_paint_rock`).
pub const STONES: [(&str, Rock); 6] =
    [("Granite", Rock::Granite), ("Basalt", Rock::Basalt), ("Sandstone", Rock::Sandstone), ("Limestone", Rock::Limestone), ("Slate", Rock::Slate), ("Quartz", Rock::Quartz)];
/// The number among them of the stone a world is made of, by its seed.
pub fn stone(env: &Environment, seed: u32) -> usize {
    let own = rock_of(env, seed);
    STONES.iter().position(|s| s.1 == own).unwrap_or(0)
}
/// The lands a kind may be in the colours of, by their names: every cover of the game's, at its number.
pub fn lands() -> Vec<String> {
    world::numbers::covers::COVERS.iter().map(|c| desk::hud_land::cover_name(*c).to_string()).collect()
}
/// By its name, whatever its capitals.
pub fn named(name: &str) -> Option<usize> {
    KINDS.iter().position(|k| k.name.eq_ignore_ascii_case(name.trim()))
}

/// A light: how high its sun is, degrees; from which side of where the eye begins, degrees (0 behind it, 90 from its right); how much of the sky is clouds;
/// how much of the sun nothing hides.
pub struct Light {
    pub name: &'static str,
    pub sun: [f64; 2],
    pub clouds: f32,
    pub open: f32,
}
const fn light(name: &'static str, sun: [f64; 2], clouds: f32, open: f32) -> Light {
    Light { name, sun, clouds, open }
}
pub const LIGHTS: [Light; 5] = [
    light("From the side, 35°", [35.0, 90.0], 0.0, 1.0),
    light("Noon", [75.0, 60.0], 0.0, 1.0),
    light("Low sun, 10°", [10.0, 90.0], 0.0, 1.0),
    light("Overcast", [45.0, 90.0], 1.0, 1.0),
    light("Shade", [35.0, 90.0], 0.0, 0.0),
];
/// Past those: the sun turned by hand; the world's own light, as its view last had it.
pub const BY_HAND: usize = LIGHTS.len();
pub const WORLDS: usize = LIGHTS.len() + 1;
pub fn lights() -> Vec<String> {
    LIGHTS.iter().map(|l| l.name).chain(["Turned by hand", "The world's own"]).map(String::from).collect()
}

/// How far the eye is, m, and how far down it looks, degrees.
pub const FROM: [(&str, f64, f64); 5] = [("At a boot", 0.6, 40.0), ("Standing", 2.6, 38.0), ("10 m", 10.0, 25.0), ("60 m, from above", 60.0, 85.0), ("300 m, from above", 300.0, 85.0)];

pub const SHAPES: [&str; 3] = ["Flat", "A slope of 30°", "A hollow and a rise"];
pub const SHOWN: [&str; 4] = ["As the game draws it", "Its colours alone", "Its height", "Its tone"];
/// The widths each picture of a kind is repeated at, m (`groundPaint.wgsl` `G_REPEAT`), one alone; all of them first.
pub const SIZES: [&str; 4] = ["All three", "1.7 m alone", "7.3 m alone", "31 m alone"];

#[cfg(test)]
mod tests {
    use super::*;

    /// As many as the game paints, two layers each, but its three ices, whose propositions are laid in its snow's, and the fourteen other looks of its
    /// grounds, the stones, the leaves and the needles laid on them, and the cracks; the covers their colours are of are there; the sizes named are the game's; its stones are in the paint's order.
    #[test]
    fn they_are_the_games() {
        assert_eq!(2 * (ICE + 17) + 8, world::moment::LAYERS);
        let cracked = std::fs::read_to_string("../draw/shaders/ground/cracked.wgsl").unwrap_or_default();
        assert!(cracked.contains(&format!("const CRACKED_: i32 = {};", world::moment::LAYERS / 2 - 1)), "the cracks are the last");
        assert!(STONES.iter().enumerate().all(|(i, s)| s.1 as usize == i), "the ground is painted by its stone's place among them");
        assert!(KINDS.iter().enumerate().all(|(k, kind)| kind.paints == if k == ICE { 5 } else { k }));
        assert!(KINDS.iter().all(|k| (0..32).contains(&k.cover)));
        let paint = std::fs::read_to_string("../world/rules/made/groundPaint.wgsl").unwrap_or_default();
        assert!(paint.contains("G_REPEAT: array<f32, 3> = array<f32, 3>(1.7, 7.3, 31.0)"), "the sizes named here are to be those laid");
        assert_eq!(named(" sand"), Some(6));
        assert_eq!(named("lava"), None);
    }
}
