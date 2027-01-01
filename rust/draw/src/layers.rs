//! The frame's layers (docs/ascended-editor-plan/02-the-program.md §6, the Ascended Editor's phase A4): the frame's programs by family, each family
//! shown or hidden. A hidden one's programs draw nothing; their passes are still begun and ended, so their pictures are cleared or kept as the list
//! says. No memory asked, no program made again. All are shown unless told (`Scene::hide`): the game never hides any.
use crate::list::FRAME;

/// A family of the frame's programs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Land,
    Gate,
    Dhd,
    Person,
    Jumper,
    Rocks,
    Plants,
    FarThings,
    GrassNear,
    GrassFar,
    TreesNear,
    TreesFar,
    WorldBeside,
    Sky,
    Wormhole,
    SunInTheEye,
}

/// Each layer, its name and its programs (`list::FRAME`'s names, without their kinds).
pub const LAYERS: [(Layer, &str, &[&str]); 16] = [
    (Layer::Land, "Land", &["pack", "cavePack", "coarse", "mark", "wallsKept", "walls", "colour", "bed", "water_early", "water", "water_laid"]),
    (Layer::Gate, "Gate", &["gate_early", "gate", "gateLines"]),
    (Layer::Dhd, "DHD", &["dhd_early", "dhd"]),
    (Layer::Person, "Person", &["person"]),
    (Layer::Jumper, "Jumper", &["ship_early", "ship", "shipGlass", "shipGlow"]),
    (Layer::Rocks, "Rocks and stones", &["stones", "cave", "caveLid", "caveHole"]),
    (Layer::Plants, "Plants", &["sown_early", "sown", "under"]),
    (Layer::FarThings, "Far things", &["sownFar", "stoneFar"]),
    (Layer::GrassNear, "Grass near", &["blades"]),
    (Layer::GrassFar, "Grass far", &["cards"]),
    // (Their depth first and then lit: hidden together, or the first alone would leave black cut-outs.)
    (Layer::TreesNear, "Trees near", &["trees_early", "trees"]),
    (Layer::TreesFar, "Trees far", &["afar", "dotted", "dots"]),
    (Layer::WorldBeside, "World beside", &["others"]),
    (Layer::Sky, "Sky", &["sky"]),
    (Layer::Wormhole, "Wormhole", &["sheetdeep", "sheet", "lay", "beyond", "beyondHim", "imprint"]),
    (Layer::SunInTheEye, "Sun in the eye", &["rays"]),
];

/// The frame's programs that belong to no layer: the far air later passes read, the land's lists, what the sun's disc is seen through, the northern
/// lights from above (their own switch, by the frame's numbers), smoothing, the light given to the screen (told there is no sun in the eye where that
/// layer is hidden: `Scene::told`), the jumper's marks on the land, its speed and its HUD, the last frame kept, the screen.
pub const NONE: [&str; 17] = ["clouds", "cloudCast", "cloudMarch", "cloudKept", "air", "sort", "sunseen", "over", "smooth", "tone", "near", "onland", "outlined", "sped", "hud", "keep", "show"];

/// Which layers are hidden, one bit each by its place in `LAYERS`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Layers(pub u32);

impl Layers {
    /// All shown.
    pub const ALL: Layers = Layers(0);
    fn bit(layer: Layer) -> u32 {
        1 << LAYERS.iter().position(|l| l.0 == layer).unwrap_or(0)
    }
    /// Whether the sun in the eye is left out: the pass that gives the light to the screen, which is of no layer, has none to lay then.
    pub(crate) fn no_sun_in_the_eye(&self) -> bool {
        self.hidden(Layer::SunInTheEye)
    }
    pub fn hidden(self, layer: Layer) -> bool {
        self.0 & Layers::bit(layer) != 0
    }
    /// The same, with one shown or hidden.
    pub fn with(self, layer: Layer, hidden: bool) -> Layers {
        Layers(if hidden { self.0 | Layers::bit(layer) } else { self.0 & !Layers::bit(layer) })
    }
    /// Whether a program of the frame draws nothing.
    pub fn hides(self, program: &str) -> bool {
        self.0 != 0 && of(program).is_some_and(|l| self.hidden(l))
    }
}

/// The layer a program of the frame is in, if any.
pub fn of(program: &str) -> Option<Layer> {
    LAYERS.iter().find(|l| l.2.contains(&program)).map(|l| l.0)
}

/// Every program the frame draws, without their kinds.
pub fn programs() -> impl Iterator<Item = &'static str> {
    FRAME.iter().flat_map(|p| p.programs.iter().copied())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each program of the frame is in one layer, or among those of none; each layer's programs are the frame's.
    #[test]
    fn every_program_of_the_frame_has_its_layer_or_none() {
        for p in programs() {
            let ins = LAYERS.iter().filter(|l| l.2.contains(&p)).count();
            assert!(ins + usize::from(NONE.contains(&p)) == 1, "{p}: in {ins} layers, and of none: {}", NONE.contains(&p));
        }
        for (_, name, of) in LAYERS {
            assert!(of.iter().all(|p| programs().any(|q| q == *p)), "{name}: {of:?}, each the frame's");
        }
        let some = Layers::ALL.with(Layer::TreesNear, true).with(Layer::Sky, true);
        assert!(some.hides("trees_early") && !some.hides("sown_early") && some.hides("trees") && some.hides("sky") && !some.hides("afar") && !some.hides("show"));
        assert_eq!(some.with(Layer::Sky, false).with(Layer::TreesNear, false), Layers::ALL);
    }
}
