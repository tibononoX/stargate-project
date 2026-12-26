use super::covers::Cover;
use super::own_forms::{BAOBAB, BEECH, BLOSSOM, CLOUDED, LARCH, PINE};
use crate::map::covers::QuickBiome as Q;

/// The trees' kinds: a place each to fill, which a world's own species does. Their order is the card's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Spruce,
    Oak,
    Beech,
    Birch,
    Larch,
    Pine,
    DwarfPine,
    Snag,
    Blossom,
    Acacia,
    BushTree,
    Baobab,
    ColumnCactus,
    CanopyTree,
    Giant,
    Palm,
    TreeFern,
    MossyTree,
    Bamboo,
    GiantRosette,
    Laurel,
    Gum,
    Olive,
    StonePine,
    Cypress,
    GiantFir,
    MossMaple,
    Willow,
    Poplar,
    SwampCypress,
    Mangrove,
}
pub const KINDS: usize = 31;
/// How far each one's crown reaches as they stand, m, where a world has none of it.
pub const CROWN: [f64; KINDS] =
    [4.2, 6.5, 5.5, 3.8, 4.4, 4.6, 2.2, 3.2, 2.7, 6.5, 3.2, 6.4, 0.9, 6.2, 6.5, 3.1, 2.5, 4.6, 3.9, 0.7, 5.1, 6.5, 3.4, 6.5, 1.65, 6.5, 6.5, 5.5, 2.2, 5.4, 4.0];
/// How thick each one's grown trunk is at its foot, m (its radius), where a world has none of it (today's `treePlaces.ts` `TRUNK`).
pub const TRUNK: [f64; KINDS] =
    [0.31, 0.5, 0.4, 0.22, 0.3, 0.32, 0.15, 0.28, 0.18, 0.25, 0.2, 1.2, 0.3, 0.6, 1.2, 0.2, 0.15, 0.25, 0.4, 0.12, 0.32, 0.6, 0.4, 0.36, 0.2, 1.15, 0.42, 0.5, 0.27, 0.55, 0.2];
/// The cactus and the bamboo never stand dead, nor ancient.
pub const NEVER_DEAD: [usize; 2] = [Kind::ColumnCactus as usize, Kind::Bamboo as usize];

fn below((lo, hi): (f64, f64), v: f64) -> f64 {
    1.0 - rise((lo, hi), v)
}
fn rise((lo, hi): (f64, f64), v: f64) -> f64 {
    let t = 1f64.min(0f64.max((v - lo) / (hi - lo)));
    // (As it is made there: one less what is under it.)
    1.0 - (1.0 - t * t * (3.0 - 2.0 * t))
}

/// A place as its rule for trees reads it: its cover, how many firs its wood has, its year's and its summer's warmth (°C), its rain over its dry edge, how
/// grown its woods are and how whole, its height (m), how much a valley's floor and a ridge it is.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub cover: Cover,
    pub firs: f64,
    pub warm: f64,
    pub summer: f64,
    pub wets: f64,
    pub grown: f64,
    pub wooded: f64,
    pub above: f64,
    pub floor: f64,
    pub ridge: f64,
    pub forms: i32,
}
/// How much of a jungle is cloud forest where it is so warm, °C, and how much monsoon forest where its rain is so many times its dry edge
/// (world/rules/treePlaces.wgsl `jungleOf`).
pub fn jungles(warm: f64, wets: f64) -> [f64; 2] {
    let cloud = below((16.0, 21.0), warm);
    [cloud, below((1.6, 2.6), wets) * (1.0 - cloud)]
}
/// How much of a mild wood is cloud forest: a mountain's, so high over its sea, m, that never turns cold (its summer so little warmer than its year).
pub fn cool_cloud(warm: f64, swing: f64, above: f64) -> f64 {
    below((2.0, 3.0), swing) * rise((8.0, 10.0), warm) * rise((700.0, 1100.0), above)
}
impl Spot {
    /// Its coldest season's mean, °C.
    fn winter(&self) -> f64 {
        2.0 * self.warm - self.summer
    }
    fn has(&self, form: i32) -> bool {
        self.forms & form != 0
    }
    /// Which kind stands there, by one number from 0 to 1 and its own chance to be a giant.
    pub fn kind(&self, u: f64, giant: f64) -> Kind {
        match self.cover {
            Cover::Map(Q::Savanna) => self.savanna(u),
            Cover::Map(Q::Desert) => Kind::ColumnCactus,
            Cover::Map(Q::Jungle) => self.jungle(u, giant),
            Cover::Map(Q::Beach) if u < rise((17.0, 20.0), self.warm) * rise((2.0, 6.0), self.winter()) => Kind::Palm,
            Cover::Map(Q::Beach) => Kind::Pine,
            Cover::Map(Q::TussockMoor) => Kind::GiantRosette,
            Cover::Map(Q::EvergreenForest) => self.evergreen(u),
            Cover::Map(Q::Mediterranean) => self.mediterranean(u),
            Cover::Map(Q::HeathAndMoor) => parted(u, [(0.4, Kind::Blossom), (0.7, Kind::Birch)], Kind::Cypress),
            Cover::Map(Q::TemperateRainforest) => self.rainforest(u),
            Cover::FreshLava | Cover::OldLava if self.warm > 15.0 => Kind::BushTree,
            Cover::FreshLava | Cover::OldLava if self.warm > 4.0 && u < 0.4 && self.has(PINE) => Kind::Pine,
            Cover::FreshLava | Cover::OldLava => Kind::Birch,
            Cover::Map(cover) => self.wood(u, cover == Q::Woods),
            _ => self.wet(u),
        }
    }
    fn wood(&self, u: f64, clouded: bool) -> Kind {
        let cloud = if clouded { cool_cloud(self.warm, self.summer - self.warm, self.above) } else { 0.0 };
        if u < cloud {
            return self.cloud(u / cloud);
        }
        let r = (u - cloud) / (1.0 - cloud);
        if r < self.firs { self.conifer(r / self.firs) } else { self.broadleaf((r - self.firs) / (1.0 - self.firs)) }
    }
    /// A temperate rainforest's: where it never turns cold, laurels and tree ferns are half of it.
    fn rainforest(&self, k: f64) -> Kind {
        let mild = 0.5 * rise((9.0, 12.0), self.winter());
        if k < mild {
            return if k / mild < 0.65 { Kind::Laurel } else { Kind::TreeFern };
        }
        parted((k - mild) / (1.0 - mild), [(0.4, Kind::GiantFir), (0.9, Kind::Spruce)], Kind::MossMaple)
    }
    fn conifer(&self, k: f64) -> Kind {
        let dwarf = if self.warm < 3.0 { below((0.1, 0.35), self.grown) } else { 0.0 };
        let larch = if self.has(LARCH) { below((-9.0, -4.0), self.warm) } else { 0.0 };
        let pine = if self.has(PINE) { below((1.9, 3.0), self.wets - 0.6 * self.ridge) } else { 0.0 };
        let larches = dwarf + (1.0 - dwarf) * larch;
        let pines = dwarf + (1.0 - dwarf) * (larch + (1.0 - larch) * pine);
        if k < dwarf { Kind::DwarfPine } else { parted(k, [(larches, Kind::Larch), (pines, Kind::Pine)], Kind::Spruce) }
    }
    fn broadleaf(&self, k: f64) -> Kind {
        let warm_enough = rise((4.0, 6.0), self.warm);
        let beech = self.has(BEECH);
        let oaks = if beech { 0.3 } else { 0.55 } * warm_enough;
        let beeches = if beech { (0.775 - 0.3) * rise((3.0, 5.0), self.warm) } else { 0.0 };
        let blossom = if self.has(BLOSSOM) { 0.3 * below((0.35, 0.75), self.wooded) * warm_enough } else { 0.0 };
        if k < blossom {
            return Kind::Blossom;
        }
        parted((k - blossom) / (1.0 - blossom), [(oaks, Kind::Oak), (oaks + beeches, Kind::Beech)], Kind::Birch)
    }
    fn savanna(&self, k: f64) -> Kind {
        let wet = rise((0.9, 1.6), self.wets);
        let baobab = if self.has(BAOBAB) { 0.03 * (1.0 - wet) * rise((10.0, 14.0), self.winter()) } else { 0.0 };
        if k < baobab {
            return Kind::Baobab;
        }
        if (k - baobab) / (1.0 - baobab) < 0.9 + (0.3 - 0.9) * wet { Kind::Acacia } else { Kind::BushTree }
    }
    /// A cloud forest's. (Its bamboo in tracts, by its place: world/rules/bamboo.wgsl; one in five over all, in the one of its world's two forests that has
    /// it, this or the monsoon's.)
    fn cloud(&self, k: f64) -> Kind {
        let others = if self.has(CLOUDED) { 0.8 } else { 1.0 };
        parted(k, [(0.8 * others, Kind::MossyTree), (others, Kind::TreeFern)], Kind::Bamboo)
    }
    fn jungle(&self, u: f64, giant: f64) -> Kind {
        let [cloud, monsoon] = jungles(self.warm, self.wets);
        if giant < 0.016 * (1.0 - cloud) {
            return Kind::Giant;
        }
        if u < cloud {
            return self.cloud(u / cloud);
        }
        if u < cloud + monsoon {
            let others = if self.has(CLOUDED) { 1.0 } else { 0.8 };
            return parted((u - cloud) / monsoon, [(0.875 * others, Kind::CanopyTree), (others, Kind::Palm)], Kind::Bamboo);
        }
        parted((u - cloud - monsoon) / 1e-6f64.max(1.0 - cloud - monsoon), [(0.6, Kind::CanopyTree), (0.9, Kind::Palm)], Kind::TreeFern)
    }
    fn evergreen(&self, k: f64) -> Kind {
        let gums = below((2.2, 3.2), self.wets);
        let ferns = 0.3 * rise((0.45, 0.75), self.floor) * (1.0 - gums);
        if k < ferns {
            return Kind::TreeFern;
        }
        if (k - ferns) / (1.0 - ferns) < gums { Kind::Gum } else { Kind::Laurel }
    }
    fn mediterranean(&self, k: f64) -> Kind {
        if k < 0.1 {
            return Kind::Cypress;
        }
        let r = (k - 0.1) / (1.0 - 0.1);
        let pines = 0.25 + (0.6 - 0.25) * below((60.0, 300.0), self.above);
        if r < pines {
            return Kind::StonePine;
        }
        // (No olive where the winter is under some 2 to 4 °C: the holm oak has its place.)
        let holm = 1.0 - (1.0 - 1f64.min(0f64.max(0.4 + 0.5 * (self.floor - self.ridge)))) * rise((2.0, 4.0), self.winter());
        if (r - pines) / (1.0 - pines) < holm { Kind::Laurel } else { Kind::Olive }
    }
    fn wet(&self, k: f64) -> Kind {
        match self.cover {
            Cover::Mangrove => return Kind::Mangrove,
            Cover::Bog => return if self.has(PINE) { Kind::Pine } else { Kind::Spruce },
            Cover::Marsh if k < 0.5 => return Kind::Willow,
            Cover::Marsh => return if self.warm > 4.0 && self.has(BEECH) { Kind::Beech } else { Kind::Birch },
            _ => {}
        }
        if self.cover == Cover::SwampForest {
            let hot = rise((17.0, 19.0), self.winter());
            return if k >= hot {
                Kind::SwampCypress
            } else if k / hot < 0.6 {
                Kind::CanopyTree
            } else {
                Kind::Palm
            };
        }
        let hot = rise((17.0, 20.0), self.warm) * rise((2.0, 6.0), self.winter());
        if k < hot {
            return if k / hot < 0.9 { Kind::Palm } else { Kind::Acacia };
        }
        if (k - hot) / (1.0 - hot) < 0.65 { Kind::Poplar } else { Kind::Willow }
    }
}
/// The first whose edge is past it.
fn parted(k: f64, [(a, first), (b, second)]: [(f64, Kind); 2], last: Kind) -> Kind {
    if k < a {
        first
    } else if k < b {
        second
    } else {
        last
    }
}
