//! A world's low cacti as its rules are told of them (the plant maker's slice 2, docs/plant-maker-plan/04-cacti.md): which it grows, made where its
//! deserts are (`forms::flora::cacti::low_cacti`), only on a world with the cacti's form; their two rows a kind at the end of its block (`lowMany_`,
//! `lowKinds_`, world/rules/world.wgsl), which the rules place them by (world/rules/treePlaces.wgsl `cactusOf`, `cactusKept`; lies.wgsl `roomOf`, `cactusWarm`);
//! read back from the block by kind, so that the processor's things are as big and take as much room as the rules made them (`world::strewn`).
use ::forms::flora::cacti::{FROST, LowCactus, LowForm, Lows, MOST, RANGES, low_cacti_in};
use ::forms::place::{TreePlace, TreeWorld};
use ::forms::things;

use super::own_forms::CACTUS;
use super::trees::LOW_AT;
use crate::given::World_;

/// The most kinds a desert's place is asked for (plan 08, "Budgets").
const ROOM: usize = 4;
/// Two rows a kind.
pub const ROWS: usize = 2 * MOST;
/// Of a desert's cells that would be its grey shrub, how many are its world's big low kinds, all together, the rest its grey shrub as before; of
/// those that would be its tussock (none stands on a world with the cacti: the hummock grass is the other worlds'), how many its globes. So
/// some 40 big ones a hectare stand on the mean, beside some 25 columns (counted on worlds 6 and 66, world/tests/thick.rs; a dense stand's 44 to 156,
/// biomes-plan/08); mounds of globes under them.
const BIG_SHARE: f64 = 0.6;
const SMALL_SHARE: f64 = 0.15;
/// How much of that each big form takes against the others: chollas stand thick (plan 04).
const WEIGHT: [f64; 4] = [1.0, 0.0, 1.5, 1.0];

/// A world's low kinds: none but where it has the cacti's form and a desert (`place`, its trees' role there).
pub fn low_of(seed: u32, forms: i32, place: Option<&TreePlace>, world: &TreeWorld) -> Vec<LowCactus> {
    low_of_in(seed, forms, place, world, &RANGES)
}
/// The same, its forms' ranges as the Ascended Editor saved them (`world::saved::Saved::lows`).
pub fn low_of_in(seed: u32, forms: i32, place: Option<&TreePlace>, world: &TreeWorld, lows: &Lows) -> Vec<LowCactus> {
    match place {
        Some(place) if forms & CACTUS != 0 => low_cacti_in(seed, place, world, ROOM, lows),
        _ => Vec::new(),
    }
}

/// A world's column cactus whole, its forms' ranges as the Ascended Editor saved them (`Saved::columns`; `ribbed::whole_in`).
pub fn column_whole(seed: u32, (place, world): (&TreePlace, &TreeWorld), want: ::forms::species::Want, saved: &crate::saved::Saved) -> ::forms::species::Whole {
    ::forms::flora::ribbed::whole_in(seed, place, world, want, None, &saved.columns)
}

/// Whether a kind is placed in a big thing's cell (a grey shrub's) or a small one's (a tussock's).
pub fn big(form: LowForm) -> bool {
    form != LowForm::Globes
}

/// Its rows (world/rules/world.wgsl `lowKinds_`): how many kinds; two rows each, the things' kind `LOW_AT + i`: its form (`LowForm` as a number),
/// its size's least, m, how much more at its most, the room it takes, times its size (0: a small one); the warmth of the coldest season it lives
/// through, °C (its coldest hours' over `FROST`), its share of the cells it takes, 1 big or 0 small, its lean, radians.
pub fn rows_of(low: &[LowCactus]) -> (f32, [[f32; 4]; ROWS]) {
    let mut rows = [[0f32; 4]; ROWS];
    let weights: f64 = low.iter().filter(|k| big(k.form)).map(|k| WEIGHT[k.form as usize]).sum();
    for (i, k) in low.iter().take(MOST).enumerate() {
        let (is_big, form) = (big(k.form), k.form as usize);
        let share = if is_big { BIG_SHARE * WEIGHT[form] / weights.max(1e-9) } else { SMALL_SHARE };
        rows[2 * i] = [form as f64, k.sized[0], k.sized[1], if is_big { k.room } else { 0.0 }].map(|v| v as f32);
        rows[2 * i + 1] = [k.cold + FROST, share, if is_big { 1.0 } else { 0.0 }, k.lean].map(|v| v as f32);
    }
    (low.len().min(MOST) as f32, rows)
}

/// A low kind as its world's block tells it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Low {
    pub form: LowForm,
    /// Its size's least, m, and how much more at its most.
    pub sized: [f64; 2],
    /// The room it takes round its middle, times its size; none: a small one.
    pub room: Option<f64>,
    /// The warmth of the coldest season it lives through, °C.
    pub winter: f64,
    /// Its share of the cells it takes.
    pub share: f64,
    pub lean: f64,
}
/// The low kind of a world that a thing's kind is, if it is one.
pub fn low(block: &World_, kind: usize) -> Option<Low> {
    let i = kind.checked_sub(LOW_AT).filter(|i| (*i as f32) < block.lowMany_ && *i < MOST)?;
    let (a, b) = (block.lowKinds_[2 * i], block.lowKinds_[2 * i + 1]);
    let form = ::forms::flora::cacti::LOW_FORMS.get(a.x as usize)?.1;
    let room = (b.z > 0.5).then_some(f64::from(a.w));
    Some(Low { form, sized: [f64::from(a.y), f64::from(a.z)], room, winter: f64::from(b.x), share: f64::from(b.y), lean: f64::from(b.w) })
}
/// How big a thing of a kind is, least and how much more (`things::sized`): a world's own low kind's from its block, else today's.
pub fn sized_of(block: &World_, kind: usize) -> [f64; 2] {
    low(block, kind).map_or_else(|| things::sized(kind), |l| l.sized)
}
/// How much room it takes round it, times its size (`things::room`); none: a small one.
pub fn room_of(block: &World_, kind: usize) -> Option<f64> {
    low(block, kind).map_or_else(|| things::room(kind), |l| l.room)
}
/// Its size, m, from the seven bits its rule writes (`things::size_of`).
pub fn size_of(block: &World_, kind: usize, written: u32) -> f64 {
    things::size_in(sized_of(block, kind), written)
}
