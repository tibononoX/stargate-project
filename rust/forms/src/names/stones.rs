//! The stones' names. A rock has no Latin: geologists call a body of it by a place of its own and what rock it is, in the plainest word (the
//! International Stratigraphic Guide: "Shap Granite", "Navajo Sandstone"). So a world's rock of a family is one body, one name, however its stones
//! came; plainly, one is told by its colour, its rock and how it came to lie where it does. Two alike in all three are one find. Pure.
use super::hues::hue_of;
use super::{Family as Named, Name, stem};
use crate::rocks::families::{Breaks, Family};
use crate::rocks::kinds::{Stone, Way};
use base::stream::Stream;

/// How a place's name ends, after a stem.
pub const PLACES: [&str; 4] = ["en", "ar", "eth", "un"];
/// What tells a place's ending, past its stem's own streams.
const PLACE: u32 = 50;

/// A stone as one calls it by how it came: in place, fallen from a cliff, rolled by a river, by the sea, left by ice, cut by the wind, split by frost, thrown by a crater,
/// loose in a field, out of a lava.
fn lies(way: Way) -> &'static str {
    match way {
        Way::InPlace => "ledge",
        Way::Fallen => "scree",
        Way::River => "river stone",
        Way::Shore => "beach stone",
        Way::Ice => "erratic",
        Way::Wind => "windstone",
        Way::Frost => "frost-split block",
        Way::Crater => "crater block",
        Way::OldCrater => "old crater stone",
        Way::Field => "fieldstone",
        Way::Lava => "lava block",
        Way::Tower => "ice tower",
        Way::Blade => "ice blade",
        Way::Block => "ice block",
        Way::Arch => "arch",
        Way::Shelter => "rock shelter",
    }
}
/// A family's body of rock on a world: its place's name.
pub fn place_of(family: Family, world: u32) -> String {
    let kin = family as u32;
    let mut r = Stream::new(world.wrapping_add(1).wrapping_mul(7919), Named::Stones.streams() + PLACE + kin);
    format!("{}{}", stem(Named::Stones, kin, world, 0), PLACES[((r.share() * PLACES.len() as f64) as usize).min(PLACES.len() - 1)])
}
/// A rock's colour as geologists write it: greys by how dark they are, else its tint, a dull one; no flower's word (Rock-Color Chart's: buff, not peach).
fn colour_of(c: [f64; 3]) -> &'static str {
    let (most, least) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
    let (strong, warm) = (if most > 0.0 { (most - least) / most } else { 0.0 }, c[0] >= c[2]);
    if strong < if warm { 0.16 } else { 0.07 } {
        return match most {
            m if m > 0.78 => "White",
            m if m > 0.56 => "Pale grey",
            m if m > 0.34 => "Grey",
            m if m > 0.18 => "Dark grey",
            _ => "Black",
        };
    }
    match hue_of(c).latin {
        "rosea" => "Pink",
        "coccinea" | "atrorubens" => "Red",
        "persicina" | "cervina" => "Buff",
        "ochroleuca" => "Cream",
        "aurantiaca" => "Rust-red",
        "aurea" | "lutea" => "Yellow",
        "olivacea" => "Olive",
        "viridis" | "thalassina" => "Green",
        "azurea" | "caerulea" => "Blue-grey",
        "violacea" | "lilacina" | "purpurea" => "Purple",
        "nigra" => "Black",
        _ => "Brown",
    }
}
/// A word with its first letter a capital.
fn capital(w: &str) -> String {
    format!("{}{}", w[..1].to_uppercase(), &w[1..])
}
/// One's names; `bedrock`: its world's bedrock's colour, which its own stones have. Ice is one mineral on every world: its crystals' own name (ice Ih, the ice of snow and glaciers).
pub fn name_of(k: &Stone, bedrock: [f64; 3], world: u32) -> Name {
    // (Its world's own rock has one colour, whatever a shade one of its stones is off it.)
    let colour = if k.paint.of_world { bedrock } else { k.paint.colour };
    let (rock, hue) = (k.family.name(), colour_of(colour));
    if k.family == Family::Ice {
        let plain = match k.way {
            Way::Tower | Way::Blade | Way::Block => capital(lies(k.way)),
            way => format!("Ice {}", lies(way)),
        };
        return Name { latin: "Ice Ih".into(), plain };
    }
    // (Told by more than its colour where its looks are its own: a slate splits in plates, a bomb is round.)
    let bomb = k.family == Family::Pyroclastic && k.way == Way::Lava && k.wide < 0.6;
    let lies = match (k.way, k.family.ranges().breaks) {
        (Way::Lava, _) if bomb => "lava bomb",
        (Way::InPlace, Breaks::Columns) => "columns",
        (Way::Fallen, Breaks::Plates) => "slab scree",
        (way, _) => lies(way),
    };
    Name { latin: format!("{} {}", place_of(k.family, world), capital(rock)), plain: format!("{hue} {rock} {lies}") }
}
