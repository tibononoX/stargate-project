// A species made up from a seed: a place's climate leans each number, its world's gravity, air and star another way, a few free draws choose within it, and
// what goes together in real trees goes together here; its colours are its world's, its year its place's (SEEDED_TREES_PLAN).
use base::stream::Stream;
use base::sums::{log, pow, round};
use serde::{Deserialize, Serialize};

pub use crate::bark::BarkSort;
use crate::bark::{Bark, V3, mix, times};
use crate::climbers::Climbers;
use crate::builds::{Conifer, Forked, Frond, Plume, Spire, Tuft};
use crate::flora::culms::Culms;
use crate::flora::ribbed::Ribbed;
use crate::leaf::{Leaf, LeafPlace};
use crate::pigment::{Colours, green_of};
pub use crate::pigment::{Guise, Shade};
use crate::place::{Mark, TreePlace, TreeWorld, clamp, lerp, within};
use crate::year::{Asks, Habit, LeafYear, YearHere};

/// What sort of tree a place asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Broad,
    Spire,
    Larch,
    Pine,
    Cypress,
    Palm,
    Fern,
    Forked,
    /// A column cactus, ribbed (`flora::ribbed`).
    Ribbed,
    /// A bamboo, culms from one foot (`flora::culms`).
    Culms,
}
/// And, of a broad one, how it is (none said: its seed's); so many times as tall as its climate's own.
#[derive(Clone, Copy, Debug)]
pub struct Want {
    pub sort: Sort,
    pub tall: f64,
    pub giant: bool,
    pub flat: Option<bool>,
    pub column: Option<bool>,
    pub bottle: Option<bool>,
    pub stilts: Option<bool>,
    pub planks: Option<bool>,
    pub weeps: Option<bool>,
    pub keeps: bool,
    pub mossy: bool,
}
impl Want {
    pub const fn a(sort: Sort) -> Want {
        Want { sort, tall: 1.0, giant: false, flat: None, column: None, bottle: None, stilts: None, planks: None, weeps: None, keeps: false, mossy: false }
    }
}

/// How it stands among others: the shade it bears, whether it comes first on open ground, how much of it stands in the roof.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ways {
    pub shade: f64,
    pub first: f64,
    pub roof: f64,
}
/// Its size, m (`foot`: its trunk's radius there); how flat its top, how swollen, how much on props or on planks; its trunks.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Size {
    pub tall: f64,
    pub wide: f64,
    pub foot: f64,
    pub stems: u32,
    pub flat: f64,
    pub bottle: f64,
    pub stilts: f64,
    pub planks: f64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Form {
    Broad,
    Column,
    Flat,
    Giant,
    Small,
    Spire,
    Palm,
    Fern,
    Forked,
    /// Many stems from one foot, or a grove of single ones: a bamboo's.
    Clump,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LeafSort {
    Whole,
    Lobes,
    Leaflets,
    Needles,
}
/// A species as a world's numbers need it, and as two are told apart: a few of its numbers (`Whole::told`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Species {
    pub seed: u32,
    pub ways: Ways,
    pub genes: Size,
    pub form: Form,
    pub habit: Habit,
    pub mark: Mark,
    pub guise: Guise,
    pub shade: Shade,
    pub leaf: LeafSort,
    pub bark: BarkSort,
    /// How red its bark is, 0 to 1.
    pub red: f64,
}

/// What its trees are grown by: its height, its crown's width, m, the bare share of its height under its crown, its trunk's radius at its foot; its crown's
/// outline (how far up it is widest, how full under that and over it, 1 a cone to 3 a box; `flat`, 0 to 1, an umbrella instead); how much its leader wins over
/// its side shoots (0.5: neither); the angle a side shoot leaves at, radians; how much a shoot turns to the free room, and up, its side shoots apart; how
/// little light a bough may have before it falls; its trunks from one foot; how swollen with water, how high on props, how high its planks climb (0 to 1); how
/// it wanders, how bent its trunk, how lopsided its crown; how many years it grows, how much it has to give each year.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Genes {
    pub tall: f64,
    pub wide: f64,
    pub base: f64,
    pub foot: f64,
    pub widest: f64,
    pub under: f64,
    pub over: f64,
    pub flat: f64,
    pub lead: f64,
    pub angle: f64,
    pub space: f64,
    pub rise: f64,
    pub rise_side: f64,
    pub shed: f64,
    pub stems: u32,
    pub bottle: f64,
    pub stilts: f64,
    pub planks: f64,
    pub wander: f64,
    pub crook: f64,
    pub lop: f64,
    pub years: f64,
    pub vigour: f64,
}
impl Genes {
    /// How long one joint of its wood is, m.
    pub fn step(&self) -> f64 {
        0.7f64.min(0.1f64.max((self.tall / 38.0).min(self.wide / 10.0)))
    }
}
/// How its trees are built: a crown grown bud by bud, a straight stem in rings of boughs, a tuft of leaves on a stem or on each of its forks; or a column
/// cactus, or a bamboo, laid out and meshed by its own maker, nothing grown (`flora::ribbed`, `flora::culms`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "as", rename_all = "lowercase")]
pub enum Build {
    Crown,
    Spire { spire: Spire },
    Plume { plume: Plume, forked: Forked },
    Ribbed { ribbed: Ribbed },
    Culms { culms: Culms },
}
/// What its trees are made of: whether never bare; its bark; its leaves' two tones, its twigs' colour; its leaf; its fronds, in place of any other leaf.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Matter {
    pub kept: bool,
    pub bark: Bark,
    pub cols: [V3; 2],
    pub twig_col: V3,
    pub leaf: Leaf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frond: Option<Frond>,
    /// What climbs them and hangs from them (`climbers`): none in today's game.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub climbers: Option<Climbers>,
}
/// A species whole: all its trees are grown, meshed and coloured by. `young`: how much stouter than the grown its young stand; `most`: the tallest any could be
/// there, m; `early`: its own pace, -1 to 1, some weeks before others or after.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Whole {
    pub seed: u32,
    pub ways: Ways,
    pub genes: Genes,
    pub build: Build,
    pub matter: Matter,
    pub young: f64,
    pub most: f64,
    pub form: Form,
    pub mark: Mark,
    pub colours: Colours,
    pub habit: Habit,
    pub early: f64,
    pub year: LeafYear,
}
impl Whole {
    pub fn told(&self) -> Species {
        let Genes { tall, wide, foot, stems, flat, bottle, stilts, planks, .. } = self.genes;
        let leaf = &self.matter.leaf;
        let sort = match () {
            () if leaf.needles.is_some() => LeafSort::Needles,
            () if leaf.leaflets > 0.0 => LeafSort::Leaflets,
            () if leaf.lobes > 0.0 => LeafSort::Lobes,
            () => LeafSort::Whole,
        };
        Species {
            seed: self.seed,
            ways: self.ways,
            genes: Size { tall, wide, foot, stems, flat, bottle, stilts, planks },
            form: self.form,
            habit: self.habit,
            mark: self.mark,
            guise: self.colours.guise,
            shade: self.colours.shade,
            leaf: sort,
            bark: self.matter.bark.kind,
            red: self.matter.bark.col[0],
        }
    }
}

/// Of a world, by its number there: no two worlds' first alike.
pub fn seed_in(world: u32, nth: u32) -> u32 {
    if world == 0 { nth } else { (world.wrapping_mul(2_654_435_761) ^ (nth + 1).wrapping_mul(40503)) >> 1 }
}

/// A trunk's radius at its foot by its height: closed woods' slender, open land's stout (measured, Jucker 2025).
fn foot_for(tall: f64, open: f64, led: bool) -> f64 {
    0.15 * pow(tall / lerp(21.4, 11.5, open), 1.0 / if led { 0.66 } else { 0.56 })
}

/// A place as a species' shape answers to it, 0 to 1 each.
struct Climate {
    wet: f64,
    warm: f64,
    wind: f64,
    open: f64,
    mean: f64,
    moist: f64,
    asks: Asks,
}
/// A species as it is drawn.
struct Drawing<'a> {
    seed: u32,
    p: &'a TreePlace,
    w: &'a TreeWorld,
    c: Climate,
    mark: Mark,
    want: Want,
    tuft: Option<Tuft>,
    cone: Option<Conifer>,
    /// Its first draws: its leader, its grain, its droop, its size, its breadth; its hue.
    draws: [f64; 5],
    hue: f64,
}
/// Its outline, in a few words: a column, an umbrella (how flat), a giant, weeping; its height before anything swells it, m.
struct Shape {
    column: bool,
    flat: f64,
    giant: bool,
    weeps: bool,
    tall: f64,
}

pub fn species_of(seed: u32, p: &TreePlace, w: &TreeWorld, want: Want) -> Species {
    whole_of(seed, p, w, want).told()
}
pub fn whole_of(seed: u32, p: &TreePlace, w: &TreeWorld, want: Want) -> Whole {
    if want.sort == Sort::Ribbed {
        return crate::flora::ribbed::whole(seed, p, w, want, None);
    }
    if want.sort == Sort::Culms {
        return crate::flora::culms::whole(seed, p, w, want, None);
    }
    let mut r = Stream::new(seed, 12);
    let [led, fine, droop, bold, spread, _, _, hue]: [f64; 8] = std::array::from_fn(|_| r.share());
    let mark = Mark::of(w, p);
    let here = YearHere::of(p);
    let (mean, moist) = (p.mean(), p.moist());
    let c = Climate {
        wet: clamp(0.66 * moist.sqrt()),
        warm: clamp((mean + 2.0) / 25.0),
        wind: clamp((p.wind - 2.5) / 5.5),
        open: p.open + (1.0 - p.open) * clamp(0.4 * mark.burnt + 0.25 * mark.dim),
        mean,
        moist,
        asks: here.asks(),
    };
    let tuft = Tuft::of(seed, p, &mark, c.open, want.sort);
    let cone = Conifer::of(seed, p, &mark, w.gravity, c.open, want.sort);
    let d = Drawing { seed, p, w, c, mark, want, tuft, cone, draws: [led, fine, droop, bold, spread], hue };
    let ways = d.ways();
    let shape = d.shape();
    let genes = d.genes(&shape, &ways);
    let habit = d.habit();
    let early = 2.0 * d.draw(15) - 1.0;
    let leaf = d.leaf(&shape, habit);
    let colours = d.colours(&leaf, habit);
    let bark = d.bark(&genes);
    let matter = Matter {
        kept: habit == Habit::Keeps,
        bark,
        cols: colours.cols,
        twig_col: mix(if bark.kind == BarkSort::Paper { bark.under } else { bark.col }, [0.4, 0.35, 0.29], 0.5),
        leaf: if shape.weeps { Leaf { hang: 0.6f64.max(leaf.hang), ..leaf } } else { leaf },
        frond: d.tuft.as_ref().map(|t| t.frond),
        climbers: None,
    };
    let form = match (&d.tuft, &d.cone) {
        (Some(t), _) => t.form,
        (_, Some(cone)) if cone.spire() => Form::Spire,
        _ if shape.giant => Form::Giant,
        _ if shape.column => Form::Column,
        _ if shape.flat > 0.0 => Form::Flat,
        _ if shape.tall < 7.0 => Form::Small,
        _ => Form::Broad,
    };
    let build = match (&d.cone, &d.tuft) {
        (Some(cone), _) if cone.spire() => Build::Spire { spire: cone.spire },
        (_, Some(t)) => Build::Plume { plume: t.plume, forked: t.forked },
        _ => Build::Crown,
    };
    Whole { seed, ways, genes, build, matter, young: mark.young, most: 0.95 * mark.ceiling, form, mark, colours, habit, early, year: LeafYear::of(&here, habit, early) }
}

impl Drawing<'_> {
    fn draw(&self, salt: u32) -> f64 {
        Stream::new(self.seed, salt).share()
    }
    /// Neither a conifer nor a tuft: a crown grown bud by bud, of broad leaves.
    fn grown(&self) -> bool {
        self.cone.is_none() && self.tuft.is_none()
    }
    /// Those that bear shade come late; those that come first want all the light.
    fn ways(&self) -> Ways {
        let (bears, comes, open) = (self.draw(20), self.draw(21), self.c.open);
        if let Some(t) = &self.tuft {
            let (shade, roof) = match t.form {
                Form::Fern => (0.85, 0.1),
                Form::Palm => (0.75 * (1.0 - open) + 0.1 * bears, lerp(0.35, 1.0, open)),
                _ => (0.1, 1.0),
            };
            return Ways { shade, first: 0.3 + 0.5 * comes, roof };
        }
        match self.cone.as_ref().map(|c| c.sort) {
            Some(Sort::Pine | Sort::Larch) => Ways { shade: 0.15 * bears, first: 0.7 + 0.3 * comes, roof: 1.0 },
            Some(Sort::Spire) => Ways { shade: 0.5 + 0.5 * bears, first: 0.5 * comes, roof: 1.0 },
            _ => Ways { shade: clamp(lerp(bears, 0.15, 0.6 * open)), first: clamp(1.05 - bears + 0.5 * (comes - 0.5)), roof: 1.0 },
        }
    }

    fn shape(&self) -> Shape {
        let Drawing { c, mark, want, tuft, cone, .. } = self;
        let [led, fine, droop, bold, _] = self.draws;
        let grown = self.grown();
        let column = match cone {
            Some(cone) => cone.sort == Sort::Cypress,
            None => grown && want.column.unwrap_or(led > 0.66 && c.open < 0.7),
        };
        // (Umbrellas: most trees of an open land that is dry, or dry a part of its year.)
        let parched = clamp((0.6 - c.wet) / 0.2).max(clamp(c.asks.dry / 0.3));
        let umbrella = || grown && !column && want.flat.unwrap_or(c.open > 0.6 && self.draw(18) < 0.78 * parched);
        let flat = cone.as_ref().map_or_else(|| if umbrella() { lerp(0.45, 1.0, droop) } else { 0.0 }, |c| c.flat);
        let giant = grown && flat == 0.0 && want.giant;
        let by_climate = lerp(5.0, 32.0, pow(c.wet, 0.8) * (0.45 + 0.55 * c.warm));
        let usual = by_climate * lerp(0.8, 1.2, bold) * (1.0 - 0.35 * c.wind) * (1.0 - 0.3 * c.open) * mark.height;
        let of_its = tuft.as_ref().map(|t| t.tall).or(cone.as_ref().map(|c| c.tall)).unwrap_or(usual);
        let tall = want.tall * if giant { (0.9 * mark.ceiling).min(usual * lerp(1.35, 1.7, fine)) } else { (0.7 * mark.ceiling).min(of_its) };
        let weeps = grown && !column && flat == 0.0 && want.weeps.unwrap_or(droop > 0.82 && c.wet > 0.5);
        Shape { column, flat, giant, weeps, tall }
    }
    /// Several from one foot; swollen with water; on props; with planks: (stems, bottle, stilts, planks). (What is said of it leaves its draws as they are.)
    fn trunks(&self, s: &Shape) -> (u32, f64, f64, f64) {
        let Drawing { c, mark, want, tuft, cone, .. } = self;
        let (cone, grown) = (cone.is_some(), self.grown());
        let [mut trunks, mut swells, mut props, mut boards] = [22, 27, 28, 29].map(|salt| Stream::new(self.seed, salt));
        let plain = ![want.bottle, want.stilts, want.planks].contains(&Some(true));
        let odds = (0.1 + 0.3 * clamp((0.6 - c.wet) / 0.25) + 0.2 * mark.burnt) * if s.column { 0.4 } else { 1.0 };
        let several = grown && !s.giant && plain && trunks.share() < odds;
        let stems = if several { 2 + (2.99 * trunks.share()) as u32 } else { 1 };
        let hot = clamp((c.mean - 18.0) / 4.0) * clamp((self.p.coldest() - 6.0) / 6.0);
        let soaked = hot * clamp((c.moist - 1.1) / 0.5);
        let mut bottle = 0.0;
        if grown && !several {
            let own = c.open > 0.5 && swells.share() < 0.15 * hot * clamp(c.asks.dry / 0.25);
            bottle = if want.bottle.unwrap_or(own) { lerp(0.45, 1.0, swells.share()) } else { 0.0 };
        }
        let mut stilts = 0.0;
        if !cone && !s.giant {
            let own = match tuft {
                Some(t) => t.form == Form::Forked && props.share() < 0.4,
                None => !several && s.tall < 25.0 && props.share() < 0.11 * soaked,
            };
            stilts = if want.stilts.unwrap_or(own) { lerp(0.35, 1.0, props.share()) } else { 0.0 };
        }
        let mut planks = 0.0;
        if (want.planks == Some(true) || !cone) && tuft.is_none() && stilts == 0.0 {
            let own = s.tall > 17.0 && boards.share() < if s.giant { 0.9 } else { 0.4 } * soaked;
            planks = if want.planks.unwrap_or(own) { lerp(0.5, 1.0, boards.share()) } else { 0.0 };
        }
        (stems, bottle, stilts, planks)
    }
    /// A broad crown's, or a column's: what every build starts from.
    fn crown(&self, s: &Shape, ways: &Ways) -> Genes {
        let Drawing { c, mark, .. } = self;
        let [led, fine, droop, _, spread] = self.draws;
        let Shape { column, flat, giant, weeps, tall } = *s;
        let (stems, bottle, stilts, planks) = self.trunks(s);
        let pick = |of_column: f64, other: f64| if column { of_column } else { other };
        let breadth = pick(0.8, if giant { 0.95 } else { 1.15 });
        let low = pick(lerp(0.08, 0.3, 1.0 - c.open), lerp(0.5, 0.2, c.open) * lerp(0.85, 1.15, fine));
        let side = match () {
            () if column => lerp(0.2, 0.05, droop),
            () if flat > 0.0 => 0.0,
            () if weeps => -0.14 * self.w.gravity.sqrt(),
            () => lerp(0.1, -0.02, droop),
        };
        let umbrella = flat > 0.0;
        let mut g = Genes {
            tall,
            wide: tall * lerp(0.36, 0.85, c.open) * breadth * lerp(0.8, 1.25, spread) * mark.reach,
            base: within(low * lerp(1.2, 0.72, ways.shade) + 0.14 * mark.burnt, 0.0, 0.62),
            // (Several trunks: each a little slimmer than one alone would be, so more wood in all at their foot.)
            foot: (foot_for(tall, c.open, column) * mark.stout + 0.006 * (mark.bark - 1.6)) * (1.0 + 0.18 * (f64::from(stems) - 1.0)),
            widest: pick(0.3, lerp(0.58, 0.42, c.open)),
            under: 2.0,
            over: pick(1.4, 2.0),
            flat,
            lead: pick(lerp(0.55, 0.6, led), if umbrella { lerp(0.462, 0.478, led) } else { lerp(0.47, 0.495, led) }),
            // (A heavy world's boughs leave steeply and short, a light one's reach out level.)
            angle: pick(lerp(0.45, 1.1, droop), lerp(0.7, 1.05, c.open)) * mark.reach.sqrt(),
            space: pick(0.25, lerp(0.4, 0.62, c.open)),
            rise: pick(0.35, lerp(0.18, 0.02, flat)),
            rise_side: side + if weeps { 0.0 } else { 0.2 * (1.0 - mark.reach) },
            stems,
            bottle,
            stilts,
            planks,
            shed: pick(0.12, lerp(0.18, 0.34, 1.0 - c.open)) + 0.06 * mark.burnt,
            wander: lerp(0.18, 0.42, (1.0 - c.wet) * 0.7 + 0.3 * c.wind),
            crook: (0.2 * (1.0 - c.wet) + 0.1 * c.wind) * pick(0.4, 1.0),
            lop: 0.5,
            years: if umbrella { 24.0 } else { 20.0 },
            vigour: if umbrella { 2.4 } else { 1.9 },
        };
        // (As wide as it is high, it has more to fill: more to give, or it never gets to its top.)
        if !umbrella && !column && bottle == 0.0 {
            g.vigour += 0.55 * clamp((g.wide / g.tall - 0.6) / 0.35);
        }
        g
    }
    /// A pine's: a high bare stem, its crown a few flat masses on top.
    fn pine(&self, g: &mut Genes, cone: &Conifer, s: &Shape) {
        let Drawing { c, mark, .. } = self;
        let [_, fine, droop, ..] = self.draws;
        let umbrella = s.flat > 0.0;
        g.base = within(cone.bare + 0.1 * mark.burnt, 0.1, 0.66);
        g.wide = s.tall * cone.wide * if umbrella { 1.35 } else { 1.0 } * mark.reach;
        g.foot = foot_for(s.tall, c.open, true) * mark.stout * 1.25;
        (g.shed, g.lop, g.over, g.under, g.widest) = (0.36, 0.8, if cone.led { 1.5 } else { 2.4 }, 1.5, 0.4);
        if !umbrella {
            g.lead = if cone.led { lerp(0.54, 0.565, fine) } else { lerp(0.49, 0.51, fine) };
            g.angle = lerp(0.95, 1.25, droop) * mark.reach.sqrt();
            (g.rise, g.rise_side, g.space, g.vigour, g.years) = (0.12, 0.11, 0.42, 1.8, 20.0);
        }
        // (Asked for low, it is the thicket at the tree line, not a tall one made small: several stems from one foot, leafy from the ground, broader than high;
        // stout, as what stands under snow is: by its height alone its foot was a thread, and its crown floated over it from afar.)
        if self.want.tall < 0.5 {
            g.stems = 3 + u32::from(cone.led);
            (g.base, g.flat, g.lead) = (0.05, 0.0, lerp(0.485, 0.5, fine));
            g.wide = s.tall * lerp(1.15, 1.6, droop) * mark.reach.min(1.2);
            g.foot = 0.026 * s.tall * mark.stout;
            (g.over, g.under, g.widest, g.angle) = (1.8, 1.8, 0.42, 1.0);
            (g.rise, g.rise_side, g.space, g.vigour, g.years) = (0.12, 0.11, 0.42, 2.3, 22.0);
        }
        // (A narrow crown grows by short joints: years enough to reach its top.)
        g.years = g.years.max(round((g.tall / g.step()) * if cone.led && !umbrella { 0.5 } else { 0.62 } + 5.0));
    }
    fn genes(&self, s: &Shape, ways: &Ways) -> Genes {
        let Drawing { c, mark, tuft, cone, .. } = self;
        let [_, fine, _, _, spread] = self.draws;
        let mut g = self.crown(s, ways);
        if let Some(cone) = cone.as_ref().filter(|c| c.sort == Sort::Pine) {
            self.pine(&mut g, cone, s);
        }
        // (A bottle: no taller for its girth, its limbs few, short and level, a thin crown.)
        if g.bottle > 0.0 {
            g.tall = 0.82 * s.tall;
            g.wide = 0.82 * s.tall * lerp(0.6, 0.95, spread) * mark.reach;
            g.base = lerp(0.42, 0.62, fine);
            g.flat = s.flat.min(0.35);
            (g.lead, g.shed, g.vigour, g.years) = (0.48, 0.4, 1.7, 17.0);
        }
        if let Some(t) = tuft {
            (g.wide, g.foot, g.stems) = (t.wide, t.foot, t.stems);
            g.base = 1.0 - 0.5f64.min(t.frond.long / s.tall);
            g.crook *= 0.5;
        }
        match cone {
            Some(cone) if cone.sort == Sort::Cypress => (g.base, g.wide) = (0.5 * g.base, 0.72 * g.wide),
            Some(cone) if cone.spire() => {
                g.wide = s.tall * cone.slim * lerp(0.9, 1.15, spread) * mark.reach;
                g.base = within(lerp(0.34, 0.03, c.open) * lerp(1.25, 0.55, ways.shade) + 0.1 * mark.burnt, 0.02, 0.5);
                g.crook *= 0.25;
            }
            _ => {}
        }
        // (A straight stem gains two joints a year at most: years enough to reach its top.)
        if s.column {
            g.years = round(g.tall / g.step() / 2.0 + 5.0);
        }
        g
    }

    fn habit(&self) -> Habit {
        match (&self.tuft, &self.cone) {
            (None, Some(cone)) if cone.sheds() => Habit::Cold,
            (None, None) if !self.want.keeps => self.c.asks.habit(self.draw(14)),
            _ => Habit::Keeps,
        }
    }
    /// From its place, thick ones darker; needles: many over each other, or they would be all sky; a larch's fewer, soft.
    fn leaf(&self, s: &Shape, habit: Habit) -> Leaf {
        let (p, w) = (self.p, self.w);
        let hottest = p.warmth.iter().fold(f64::NEG_INFINITY, |most, t| most.max(*t)) + 5.0;
        let place = LeafPlace {
            mean: self.c.mean,
            hottest,
            moist: self.c.moist,
            wind: p.wind,
            air: w.density(self.c.mean),
            gravity: w.gravity,
            light: w.light(),
            tall: s.tall,
            kept: habit == Habit::Keeps,
        };
        let blade = Leaf::of(&place, &mut Stream::new(self.seed, 13));
        let plain = Leaf { lobes: 0.0, teeth: 0.0, tip: 0.0, leaflets: 0.0, ..blade };
        match (&self.cone, &self.tuft) {
            (Some(cone), _) => {
                let pine = cone.sort == Sort::Pine;
                let (area, tilt) = if pine { (3.4, 22.0) } else { (6.0, 60.0) };
                Leaf { long: 0.04, ratio: 0.12, deep: 0.0, area, tilt, hang: 0.1, needles: Some(cone.needles), ..plain }
            }
            (_, Some(_)) => Leaf { ratio: 0.5, long: 0.08, ..plain },
            _ => blade,
        }
    }
    /// All painted green here: its world's pigment is put in them after.
    fn colours(&self, leaf: &Leaf, habit: Habit) -> Colours {
        let sheds = self.cone.as_ref().map(Conifer::sheds);
        let thick = sheds.map_or_else(|| clamp((leaf.mass - 80.0) / 120.0), |sheds| if sheds { 0.0 } else { 1.0 });
        let deep = if sheds == Some(false) { 0.8 } else { 1.0 };
        let dry = 0.5 * (1.0 - self.c.wet);
        let light = times(green_of(0.12 + 0.1 * self.hue + 0.3 * dry), (1.0 - 0.22 * thick) * deep);
        let dark = times(green_of(0.04 + 0.08 * self.hue + 0.22 * dry), (0.97 - 0.28 * thick) * deep);
        Colours::of([light, dark], self.w, self.p, habit, &mut Stream::new(self.seed, 16))
    }
    /// Its ridges no wider than its trunk can bear: a slim one's finer.
    fn bark(&self, genes: &Genes) -> Bark {
        let trunk = Bark::of(self.p, &self.mark, &mut Stream::new(self.seed, 19));
        let rind = match &self.tuft {
            Some(t) if t.form != Form::Forked => trunk.of_stem(t.form == Form::Fern, &mut Stream::new(self.seed, 26)),
            _ => trunk,
        };
        Bark { moss: if self.want.mossy { 0.75f64.max(rind.moss) } else { rind.moss }, wide: rind.wide.min(0.02 + 0.16 * genes.foot), ..rind }
    }
}

/// How unlike two look, 0 the same: their height, outline and leaf most, then their colour and their bark.
pub fn unlike(a: &Species, b: &Species) -> f64 {
    let apart = |x: f64, y: f64| log(x / y).abs();
    let other = |is: bool| if is { 1.0 } else { 0.0 };
    let (g, h) = (&a.genes, &b.genes);
    let shape = 0.8 * (a.ways.shade - b.ways.shade).abs() + 2.0 * apart(g.tall, h.tall) + 1.2 * other(a.form != b.form) + 1.4 * (g.bottle - h.bottle).abs();
    let trunks = shape + 0.6 * other((g.stilts > 0.0) != (h.stilts > 0.0)) + 0.7 * other((g.stems > 1) != (h.stems > 1));
    let leaves = trunks + 0.7 * other(a.leaf != b.leaf) + apart(g.wide / g.tall, h.wide / h.tall) + 0.6 * other(a.guise != b.guise);
    let colours = leaves + (a.shade.hue - b.shade.hue).abs() / 24.0 + 2.0 * (a.shade.light - b.shade.light).abs();
    colours + 0.35 * other(a.bark != b.bark) + (a.red - b.red).abs()
}
