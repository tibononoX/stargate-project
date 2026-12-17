use base::stream::Stream;
use base::sums::{log, pow};
use serde::Serialize;

use super::builds::{Conifer, Tuft};
use super::place::{Asks, Habit, Mark, TreePlace, TreeWorld, clamp, lerp};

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
    pub keeps: bool,
}
impl Want {
    pub const fn a(sort: Sort) -> Want {
        Want { sort, tall: 1.0, giant: false, flat: None, column: None, bottle: None, stilts: None, planks: None, keeps: false }
    }
}

/// How it stands among others: the shade it bears, whether it comes first on open ground, how much of it stands in the roof.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Ways {
    pub shade: f64,
    pub first: f64,
    pub roof: f64,
}
/// Its size, m (`foot`: its trunk's radius there); how flat its top, how swollen, how much on props or on planks; its trunks.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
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
}
/// What sets its leaves apart from its world's others.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Guise {
    Plain,
    Wax,
    Silver,
    Red,
}
/// Degrees round the wheel, and how much lighter.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Shade {
    pub hue: f64,
    pub light: f64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LeafSort {
    Whole,
    Lobes,
    Leaflets,
    Needles,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BarkSort {
    Ridged,
    Plated,
    Corky,
    Paper,
    Shedding,
    Smooth,
    Ringed,
    Shaggy,
}

/// A species as a world's numbers need it. What its trees are made by (its boughs, its leaves' shape, its colours, its year) is not here yet.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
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
    c: Climate,
    mark: Mark,
    want: Want,
    tuft: Option<Tuft>,
    cone: Option<Conifer>,
    /// Its first draws: its leader, its grain, its droop, its size, its breadth.
    draws: [f64; 5],
}

pub fn species_of(seed: u32, p: &TreePlace, w: &TreeWorld, want: Want) -> Species {
    let mut r = Stream::new(seed, 12);
    let draws: [f64; 5] = std::array::from_fn(|_| r.share());
    let mark = Mark::of(w, p);
    let (mean, moist) = (p.mean(), p.moist());
    let c = Climate {
        wet: clamp(0.66 * moist.sqrt()),
        warm: clamp((mean + 2.0) / 25.0),
        wind: clamp((p.wind - 2.5) / 5.5),
        open: p.open + (1.0 - p.open) * clamp(0.4 * mark.burnt + 0.25 * mark.dim),
        mean,
        moist,
        asks: Asks::of(p),
    };
    let tuft = Tuft::of(seed, p, &mark, c.open, want.sort);
    let cone = Conifer::of(seed, p, &mark, c.open, want.sort);
    let d = Drawing { seed, p, c, mark, want, tuft, cone, draws };
    let ways = d.ways();
    let (genes, form) = d.size();
    let habit = d.habit();
    let (guise, shade) = d.colours(w);
    let (bark, red) = d.bark();
    Species { seed, ways, genes, form, habit, mark, guise, shade, leaf: d.leaf(habit), bark, red }
}

impl Drawing<'_> {
    fn draw(&self, salt: u32) -> f64 {
        Stream::new(self.seed, salt).share()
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

    fn size(&self) -> (Size, Form) {
        let Drawing { c, mark, want, tuft, cone, .. } = self;
        let [led, fine, droop, bold, spread] = self.draws;
        let grown = cone.is_none() && tuft.is_none();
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
        let mut s = self.trunks(tall, flat, column, giant);
        let breadth = if column {
            0.8
        } else if giant {
            0.95
        } else {
            1.15
        };
        s.wide = tall * lerp(0.36, 0.85, c.open) * breadth * lerp(0.8, 1.25, spread) * mark.reach;
        s.foot = (foot_for(tall, c.open, column) * mark.stout + 0.006 * (mark.bark - 1.6)) * (1.0 + 0.18 * (f64::from(s.stems) - 1.0));
        match cone {
            Some(cone) if cone.sort == Sort::Pine => {
                s.wide = tall * cone.wide * if flat > 0.0 { 1.35 } else { 1.0 } * mark.reach;
                s.foot = foot_for(tall, c.open, true) * mark.stout * 1.25;
            }
            Some(cone) if cone.spire() => s.wide = tall * cone.slim * lerp(0.9, 1.15, spread) * mark.reach,
            Some(_) => s.wide *= 0.72,
            None => {}
        }
        // (A bottle: no taller for its girth, a thin crown.)
        if s.bottle > 0.0 {
            s.tall = 0.82 * tall;
            s.wide = 0.82 * tall * lerp(0.6, 0.95, spread) * mark.reach;
            s.flat = flat.min(0.35);
        }
        if let Some(t) = tuft {
            (s.wide, s.foot, s.stems) = (t.wide, t.foot, t.stems);
        }
        let form = match (tuft, cone) {
            (Some(t), _) => t.form,
            (_, Some(cone)) if cone.spire() => Form::Spire,
            _ if giant => Form::Giant,
            _ if column => Form::Column,
            _ if flat > 0.0 => Form::Flat,
            _ if tall < 7.0 => Form::Small,
            _ => Form::Broad,
        };
        (s, form)
    }
    /// Several from one foot; swollen with water; on props; with planks. (What is said of it leaves its draws as they are: each is taken all the same.)
    fn trunks(&self, tall: f64, flat: f64, column: bool, giant: bool) -> Size {
        let Drawing { c, mark, want, tuft, cone, .. } = self;
        let (cone, grown) = (cone.is_some(), cone.is_none() && tuft.is_none());
        let [mut trunks, mut swells, mut props, mut boards] = [22, 27, 28, 29].map(|salt| Stream::new(self.seed, salt));
        let plain = ![want.bottle, want.stilts, want.planks].contains(&Some(true));
        let odds = (0.1 + 0.3 * clamp((0.6 - c.wet) / 0.25) + 0.2 * mark.burnt) * if column { 0.4 } else { 1.0 };
        let several = grown && !giant && plain && trunks.share() < odds;
        let stems = if several { 2 + (2.99 * trunks.share()) as u32 } else { 1 };
        let hot = clamp((c.mean - 18.0) / 4.0) * clamp((self.p.coldest() - 6.0) / 6.0);
        let soaked = hot * clamp((c.moist - 1.1) / 0.5);
        let mut bottle = 0.0;
        if grown && !several {
            let own = c.open > 0.5 && swells.share() < 0.15 * hot * clamp(c.asks.dry / 0.25);
            bottle = if want.bottle.unwrap_or(own) { lerp(0.45, 1.0, swells.share()) } else { 0.0 };
        }
        let mut stilts = 0.0;
        if !cone && !giant {
            let own = match tuft {
                Some(t) => t.form == Form::Forked && props.share() < 0.4,
                None => !several && tall < 25.0 && props.share() < 0.11 * soaked,
            };
            stilts = if want.stilts.unwrap_or(own) { lerp(0.35, 1.0, props.share()) } else { 0.0 };
        }
        let mut planks = 0.0;
        if (want.planks == Some(true) || !cone) && tuft.is_none() && stilts == 0.0 {
            let own = tall > 17.0 && boards.share() < if giant { 0.9 } else { 0.4 } * soaked;
            planks = if want.planks.unwrap_or(own) { lerp(0.5, 1.0, boards.share()) } else { 0.0 };
        }
        Size { tall, wide: 0.0, foot: 0.0, stems, flat, bottle, stilts, planks }
    }

    fn habit(&self) -> Habit {
        match (&self.tuft, &self.cone) {
            (None, Some(cone)) if cone.sheds() => Habit::Cold,
            (None, None) if !self.want.keeps => self.c.asks.habit(self.draw(14)),
            _ => Habit::Keeps,
        }
    }
    fn leaf(&self, habit: Habit) -> LeafSort {
        let Climate { mean, moist, .. } = self.c;
        if self.cone.is_some() {
            return LeafSort::Needles;
        }
        if self.tuft.is_some() {
            return LeafSort::Whole;
        }
        let mut r = Stream::new(self.seed, 13);
        let [_, _, _, cut, kind]: [f64; 5] = std::array::from_fn(|_| r.share());
        let compound = 100.0 * 0.5f64.min(0.03f64.max(0.03 + 0.0095 * mean + if moist < 0.65 && mean > 18.0 { 0.08 } else { 0.0 }));
        let lobed = if habit == Habit::Keeps { 3.0 } else { 100.0 * 0.03f64.max(0.22 - 0.009 * mean) };
        match () {
            () if kind * 100.0 < compound => LeafSort::Leaflets,
            () if cut * 100.0 < lobed => LeafSort::Lobes,
            () => LeafSort::Whole,
        }
    }
    /// Wax in dry, sunny or flared lands, silver hairs in hot dry bright ones, a red beech's red anywhere.
    fn colours(&self, w: &TreeWorld) -> (Guise, Shade) {
        let mut r = Stream::new(self.seed, 16);
        let [hue, light, guised]: [f64; 3] = std::array::from_fn(|_| r.share());
        let Climate { mean, moist, .. } = self.c;
        let sun = w.light();
        let dry = clamp((0.8 - moist) / 0.5);
        let hot = clamp((mean - 18.0) / 8.0);
        let dim = clamp(1.0 - sun);
        let wax = 0.3 * dry.max(w.harsh).max(clamp(sun - 1.0)) * (1.0 - 0.5 * dim);
        let hairs = 0.2 * (dry * hot).max(0.7 * w.harsh) * clamp(1.5 * sun);
        let reds = 0.015 + 0.12 * w.harsh;
        let guise = match guised {
            g if g < wax => Guise::Wax,
            g if g < wax + hairs => Guise::Silver,
            g if g < wax + hairs + reds => Guise::Red,
            _ => Guise::Plain,
        };
        (guise, Shade { hue: 24.0 * (hue - 0.5), light: 0.3 * (light - 0.5) - 0.12 * clamp(moist - 1.2) * (1.0 - self.p.open) })
    }
    /// Its sort, and its colour's red alone.
    fn bark(&self) -> (BarkSort, f64) {
        const DARK: f64 = 0.25;
        const LIGHT: f64 = 0.43;
        const WARM: f64 = 0.42;
        const WHITE: f64 = 0.78;
        const GREY: f64 = 0.44;
        if let Some(t) = self.tuft.as_ref().filter(|t| t.form != Form::Forked) {
            let mut r = Stream::new(self.seed, 26);
            let (shade, tint) = (r.share(), r.share());
            let ringed = lerp(lerp(0.36, 0.5, shade), WARM, 0.35 * tint);
            return if t.form == Form::Fern { (BarkSort::Shaggy, lerp(0.2, 0.31, shade)) } else { (BarkSort::Ringed, ringed) };
        }
        let Drawing { c, mark, p, .. } = self;
        let mut r = Stream::new(self.seed, 19);
        let (which, shade, tint) = (r.share(), r.share(), r.share());
        let cold = clamp((5.0 - p.warmth[2]) / 12.0);
        let soaked = clamp((c.mean - 16.0) / 6.0) * clamp((c.moist - 0.9) / 0.6);
        let dry = clamp((0.9 - c.moist) / 0.5);
        let burns = clamp((mark.bark - 1.7) / 2.0);
        let brown = lerp(lerp(DARK, LIGHT, shade), WARM, if tint > 0.75 { 0.6 } else { 0.15 * tint });
        let each = [
            (BarkSort::Ridged, 1.0 - 0.75 * soaked, brown),
            (BarkSort::Plated, 0.35 + 0.7 * dry, lerp(brown, GREY, 0.3 * shade)),
            (BarkSort::Corky, 0.1 + 2.5 * burns, lerp(brown, LIGHT, 0.4)),
            (BarkSort::Paper, 0.05 + 0.5 * cold * (1.0 - burns), lerp(WHITE, lerp(WARM, WHITE, 0.45), tint * tint)),
            (BarkSort::Shedding, (0.18 + 0.5 * soaked + 0.3 * dry) * (1.0 - burns), lerp(brown, GREY, 0.55)),
            (BarkSort::Smooth, (0.3 + 1.1 * soaked) * (1.0 - burns), lerp(GREY, brown, 0.45 * shade)),
        ];
        let mut left = which * each.iter().fold(0.0, |sum, e| sum + e.1);
        let own = each.iter().find(|e| {
            left -= e.1;
            left < 0.0
        });
        let (sort, _, red) = own.unwrap_or(&each[0]);
        (*sort, lerp(lerp(*red, 0.16, 0.55 * mark.burnt), 0.27, 0.35 * mark.mossy))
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
