//! What the displays say of the land (rust/docs/systems/the-jumpers-hud-displays.md): what covers the ground at a place, by its name.
use world::map::covers::QuickBiome as Q;
use world::numbers::covers::Cover;

/// What covers the ground, said as a name.
pub fn cover_name(c: Cover) -> &'static str {
    match c {
        Cover::Map(q) => match q {
            Q::Sea => "Sea",
            Q::SeaIce => "Sea ice",
            Q::Ice => "Ice",
            Q::BareRock => "Bare rock",
            Q::Tundra => "Tundra",
            Q::Taiga => "Taiga",
            Q::Woods => "Woods",
            Q::Meadows => "Meadows",
            Q::Steppe => "Steppe",
            Q::Savanna => "Savanna",
            Q::Jungle => "Jungle",
            Q::Desert => "Desert",
            Q::Badlands => "Badlands",
            Q::HighGround => "High ground",
            Q::LavaPlain => "Lava plain",
            Q::FrostBrokenStone => "Frost-broken stone",
            Q::DriedSeaBed => "Dried sea bed",
            Q::SandSea => "Sand sea",
            Q::Beach => "Beach",
            Q::PolarDesert => "Polar desert",
            Q::ColdDesert => "Cold desert",
            Q::TussockMoor => "Tussock moor",
            Q::EvergreenForest => "Evergreen forest",
            Q::Mediterranean => "Mediterranean scrub",
            Q::HeathAndMoor => "Heath and moor",
            Q::TemperateRainforest => "Temperate rainforest",
        },
        Cover::Marsh => "Marsh",
        Cover::SwampForest => "Swamp forest",
        Cover::Bog => "Bog",
        Cover::Mangrove => "Mangrove",
        Cover::SaltMarsh => "Salt marsh",
        Cover::GreenRibbon => "Green ribbon",
        Cover::FreshLava => "Fresh lava",
        Cover::OldLava => "Old lava",
    }
}
