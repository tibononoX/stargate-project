use base::stream::Stream;
use base::sums::{pow, round};

use crate::place::{Mark, TreePlace, clamp, lerp, within};
use crate::species::{Form, Sort};

/// Leaves in a tuft, on a stem or on each of its forks: a palm, a tree fern, a forked tree. What of it its size hangs on, m.
pub struct Tuft {
    pub form: Form,
    pub tall: f64,
    pub foot: f64,
    pub stems: u32,
    pub wide: f64,
}
/// How far from its stem a frond reaches: its length, how arched it is.
fn reach(long: f64, arch: f64) -> f64 {
    long * 0.55f64.max(0.92 - 0.28 * arch)
}
impl Tuft {
    /// None: that sort has none.
    pub fn of(seed: u32, p: &TreePlace, mark: &Mark, open: f64, sort: Sort) -> Option<Tuft> {
        let mut r = Stream::new(seed, 25);
        r.share();
        let draws: [f64; 9] = std::array::from_fn(|_| r.share());
        let wet = clamp(0.66 * p.moist().sqrt());
        match sort {
            Sort::Fern => Some(Tuft::fern(mark, draws)),
            Sort::Forked => Some(Tuft::forked(mark, wet, draws)),
            Sort::Palm => Some(Tuft::palm(mark, wet, open, draws)),
            _ => None,
        }
    }
    fn fern(mark: &Mark, [size, _, b, c, _, e, ..]: [f64; 9]) -> Tuft {
        let tall = lerp(1.8, 7.5, pow(size, 1.4)) * mark.height;
        let wide = 2.0 * reach(lerp(1.9, 3.5, b) * mark.reach, lerp(0.8, 1.35, e));
        Tuft { form: Form::Fern, tall, foot: lerp(0.08, 0.14, c) * mark.stout, stems: 1, wide }
    }
    fn forked(mark: &Mark, wet: f64, [size, _, b, _, _, e, _, g, _]: [f64; 9]) -> Tuft {
        let tall = lerp(3.5, 11.0, size) * (0.75 + 0.35 * wet) * mark.height;
        let first = lerp(0.28, 0.52, b);
        let sword = lerp(0.45, 1.15, g) * mark.reach * 0.85;
        Tuft { form: Form::Forked, tall, foot: lerp(0.016, 0.032, e) * tall * mark.stout, stems: 1, wide: 2.0 * (tall * (1.0 - first) * 0.55 * mark.reach + sword) }
    }
    /// A close wet wood's slim, some several from one foot; an open land's stout.
    fn palm(mark: &Mark, wet: f64, open: f64, [size, a, b, _, d, e, f, _, _]: [f64; 9]) -> Tuft {
        let tall = lerp(4.5, 24.0, pow(size, 1.25)) * (0.62 + 0.42 * wet) * mark.height;
        let fans = a < lerp(0.6, 0.25, clamp(2.0 * wet - 0.7));
        let clumps = !fans && b < 0.35 * (1.0 - open);
        let (long, arch) = if fans {
            (lerp(0.9, 1.7, d) * mark.reach, lerp(0.2, 0.7, f))
        } else {
            let feather = lerp(2.3, 4.6, d) * mark.reach * within(pow(tall / 13.0, 0.35), 0.75, 1.2);
            (feather * if clumps { 0.75 } else { 1.0 }, lerp(0.65, 1.55, f))
        };
        let slim = if clumps { 0.6 } else { 1.0 };
        let foot = lerp(0.07, 0.2, 0.35 * open + 0.65 * f) * within(pow(tall / 14.0, 0.45), 0.6, 1.3) * mark.stout * slim;
        let stems = if clumps { 3 + round(3.0 * e) as u32 } else { 1 };
        Tuft { form: Form::Palm, tall, foot, stems, wide: 2.0 * reach(long, arch) }
    }
}

/// A conifer's: how high its kind stands there, m; a spire's width, a pine's crown's, over that; how flat its top is.
pub struct Conifer {
    pub sort: Sort,
    pub tall: f64,
    pub slim: f64,
    pub wide: f64,
    pub flat: f64,
}
impl Conifer {
    /// A larch is a spire that sheds.
    pub fn sheds(&self) -> bool {
        self.sort == Sort::Larch
    }
    pub fn spire(&self) -> bool {
        matches!(self.sort, Sort::Spire | Sort::Larch)
    }
    pub fn of(seed: u32, p: &TreePlace, mark: &Mark, open: f64, sort: Sort) -> Option<Conifer> {
        if !matches!(sort, Sort::Spire | Sort::Larch | Sort::Pine | Sort::Cypress) {
            return None;
        }
        let mut r = Stream::new(seed, 24);
        r.share();
        let [_, size, slim, _, _, a, _, _, _, _, f, g]: [f64; 12] = std::array::from_fn(|_| r.share());
        let mean = p.mean();
        let snow = clamp((3.0 - p.coldest()) / 12.0);
        let wind = clamp((p.wind - 2.5) / 5.5);
        let wet = clamp(0.66 * p.moist().sqrt());
        let warm = clamp((mean + 2.0) / 25.0);
        let spire = matches!(sort, Sort::Spire | Sort::Larch);
        let grown = lerp(7.0, 34.0, pow(wet, 0.7) * (0.55 + 0.45 * warm));
        Some(Conifer {
            sort,
            tall: grown * lerp(0.78, 1.28, size) * (1.0 - 0.35 * wind) * (1.0 - 0.25 * open) * mark.height,
            slim: if spire { lerp(0.2, 0.4, slim) * lerp(1.0, 0.68, snow) * (1.0 + 0.35 * open) } else { 0.0 },
            wide: lerp(0.3, 0.52, a) * (1.0 + 0.5 * open),
            flat: if sort == Sort::Pine && mean > 9.0 && f < 0.25 + 0.4 * open { lerp(0.35, 0.85, g) } else { 0.0 },
        })
    }
}
