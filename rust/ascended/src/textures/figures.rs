//! A kind in figures (docs/rust-plan/20-the-ground/09-making-the-textures.md, "Checked by numbers, then by eye"): how even its painting is, whether it lies
//! along one direction, of how many sizes its shapes are, and whether 60 m of it from above looks like itself once moved. Read back from the card once, worked
//! out on the pool.
use base::jobs::{Asked, Need, Pool, State};
use desk::card::Card;
use draw::scene::Scene;
use world::given::Frame;

use super::laid::{Ground, Layers};
use super::look::{Eye, Look};

/// The side of a layer, points, and of the picture from above; how wide that is on the ground, m; moved by less than this, m, it is itself still.
const SIDE: usize = 512;
const ACROSS: f64 = 60.0;
const MOVED: f64 = 1.2;

/// `even`: how far the mean tone of the worst of its 64 squares is from the whole's, a share of it. `along`: how much stronger its strongest direction is than
/// the mean of all (1: none is). `sizes`: how much of its painting is shapes of each size, from two points across, each twice the last; they sum to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Face {
    pub even: f64,
    pub along: f64,
    pub sizes: [f64; 8],
}
/// Its two faces; how like itself it is at worst, moved, seen from above (0 not at all, 1 the same), and by how far, m.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Figures {
    pub faces: [Face; 2],
    pub repeat: (f64, f64),
}

type C = (f64, f64);
/// Fourier's own, in place, `n` a power of two.
fn turned(a: &mut [C]) {
    let n = a.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            a.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let (s, c) = (-core::f64::consts::TAU / len as f64).sin_cos();
        for part in a.chunks_exact_mut(len) {
            let mut w = (1.0, 0.0);
            let (low, high) = part.split_at_mut(len / 2);
            for (x, y) in low.iter_mut().zip(high) {
                let t = (y.0 * w.0 - y.1 * w.1, y.0 * w.1 + y.1 * w.0);
                *y = (x.0 - t.0, x.1 - t.1);
                *x = (x.0 + t.0, x.1 + t.1);
                w = (w.0 * c - w.1 * s, w.0 * s + w.1 * c);
            }
        }
        len *= 2;
    }
}
/// How strong each wave is in a square picture, its mean taken away: the square of its height, its rows the waves down.
fn power(p: &[f32]) -> Vec<f64> {
    let mean = p.iter().map(|v| f64::from(*v)).sum::<f64>() / p.len() as f64;
    let mut a: Vec<C> = p.iter().map(|v| (f64::from(*v) - mean, 0.0)).collect();
    both(&mut a);
    a.iter().map(|c| c.0 * c.0 + c.1 * c.1).collect()
}
fn both(a: &mut [C]) {
    a.chunks_exact_mut(SIDE).for_each(turned);
    let mut column = vec![(0.0, 0.0); SIDE];
    for x in 0..SIDE {
        (0..SIDE).for_each(|y| column[y] = a[y * SIDE + x]);
        turned(&mut column);
        (0..SIDE).for_each(|y| a[y * SIDE + x] = column[y]);
    }
}
/// A wave's own number each way, the short way round.
fn wave(k: usize) -> f64 {
    if k > SIDE / 2 { k as f64 - SIDE as f64 } else { k as f64 }
}

/// A layer's tone, `SIDE` each way, 0 to 1.
pub fn face(tone: &[f32]) -> Face {
    let mean = |at: &mut dyn Iterator<Item = usize>| {
        let (n, sum) = at.fold((0.0, 0.0), |(n, s), k| (n + 1.0, s + f64::from(tone[k])));
        sum / n
    };
    let whole = mean(&mut (0..SIDE * SIDE));
    let part = SIDE / 8;
    let squares = (0..64).map(|q| mean(&mut (0..part * part).map(|k| (q / 8 * part + k / part) * SIDE + q % 8 * part + k % part)));
    let even = squares.map(|m| (m - whole).abs()).fold(0.0, f64::max) / whole.max(1e-6);
    let (mut sizes, mut ways) = ([0.0; 8], [0.0; 12]);
    for (k, p) in power(tone).iter().enumerate().skip(1) {
        let (x, y) = (wave(k % SIDE), wave(k / SIDE));
        let many = x.hypot(y);
        // (Twice as wide each time: 256 waves a side are shapes two points across.)
        sizes[((SIDE as f64 / 2.0 / many).log2().round().max(0.0) as usize).min(7)] += p;
        // (The few widest waves lie along the picture's own sides whatever is painted, and there are finer ones toward its corners than toward its sides:
        // neither tells its direction.)
        if (6.0..=SIDE as f64 / 2.0).contains(&many) {
            ways[((y.atan2(x) / core::f64::consts::PI * 12.0).round().rem_euclid(12.0) as usize).min(11)] += p;
        }
    }
    let (all, told) = (sizes.iter().sum::<f64>().max(1e-12), ways.iter().sum::<f64>().max(1e-12));
    Face { even, along: ways.iter().copied().fold(0.0, f64::max) * 12.0 / told, sizes: sizes.map(|s| s / all) }
}

/// A picture of `ACROSS` m, moved every way over itself: how like itself it is at worst, and by how far moved, m.
fn repeat(p: &[f32]) -> (f64, f64) {
    let mut a: Vec<C> = power(p).iter().map(|v| (*v, 0.0)).collect();
    both(&mut a);
    let point = ACROSS / SIDE as f64;
    let own = a[0].0.max(1e-12);
    let moved = |k: usize| wave(k % SIDE).hypot(wave(k / SIDE)) * point;
    let worst = (1..SIDE * SIDE).filter(|k| moved(*k) > MOVED).max_by(|a_, b| a[*a_].0.total_cmp(&a[*b].0)).unwrap_or(0);
    (a[worst].0 / own, moved(worst))
}

/// Being worked out, of which part, how often it was painted by then; then its figures.
#[derive(Default)]
pub struct Measured {
    of: Option<(usize, u32, u32)>,
    asked: Option<Asked<Figures>>,
    pub figures: Option<Figures>,
}
impl Measured {
    /// Read again if it is of another kind, painted again, or its ground made again (`of`). True: there.
    pub fn beat(&mut self, (card, pool): (&Card, &Pool), (ground, scene, numbers): (&Ground, &Scene, &Frame), layers: Layers<'_>, texture: Option<&wgpu::Texture>, of: (usize, u32, u32)) -> Result<bool, String> {
        if self.of != Some(of) && ground.there() {
            let texture = texture.ok_or("its layers are not there")?;
            let kind = of.0 as u32;
            let mut encoder = card.device.create_command_encoder(&Default::default());
            // (Straight down, its tone alone, so far that the whole is as wide as said.)
            let eye = Eye { lift: core::f64::consts::FRAC_PI_2 - 1e-3, ..Eye::from(0.5 * ACROSS / super::look::WIDE, 85.0) };
            let above = one(card);
            let look = Look { kind: of.0, shown: 3, eye, ..Look::default() };
            ground.draw(card, &mut encoder, (scene, numbers), (&look, [None, None]), (&above.create_view(&Default::default()), [SIDE as u32; 2]), &[layers])?;
            card.queue.submit([encoder.finish()]);
            let red = |t: &wgpu::Texture, layer| {
                let p = draw::pictures::read_layer(&card.device, &card.queue, t, layer)?;
                Ok::<Vec<f32>, String>(p.chunks_exact(4).map(|c| f32::from(c[0]) / 255.0).collect())
            };
            let (first, second, above) = (red(texture, 2 * kind)?, red(texture, 2 * kind + 1)?, red(&above, 0)?);
            self.asked = Some(pool.ask(Need::UnderTheFeet, move |_| Figures { faces: [face(&first), face(&second)], repeat: repeat(&above) }));
            (self.of, self.figures) = (Some(of), None);
        }
        if let Some(State::Done(f)) = self.asked.as_mut().map(Asked::take) {
            (self.asked, self.figures) = (None, Some(f));
        }
        Ok(self.figures.is_some())
    }
}
/// The picture from above.
fn one(card: &Card) -> wgpu::Texture {
    card.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("a kind from above"),
        size: wgpu::Extent3d { width: SIDE as u32, height: SIDE as u32, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: draw::pictures::COLOUR,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(f: impl Fn(f64, f64) -> f64) -> Vec<f32> {
        (0..SIDE * SIDE).map(|k| f((k % SIDE) as f64 / SIDE as f64, (k / SIDE) as f64 / SIDE as f64) as f32).collect()
    }
    /// A chance for each point, always the same.
    fn chance(k: u32) -> f64 {
        let h = (k ^ 0x9e37_79b9).wrapping_mul(0x85eb_ca6b);
        f64::from((h ^ (h >> 13)).wrapping_mul(0xc2b2_ae35) >> 8) / f64::from(1u32 << 24)
    }

    #[test]
    fn ripples_lie_along_one_way_and_grains_along_none() {
        let ripples = face(&of(|x, _| 0.5 + 0.2 * (x * 32.0 * core::f64::consts::TAU).sin()));
        assert!(ripples.along > 11.0 && ripples.even < 0.01, "{ripples:?}");
        assert!(ripples.sizes[3] > 0.99, "sixteen points across, one size: {:?}", ripples.sizes);
        let grains = face(&(0..(SIDE * SIDE) as u32).map(|k| (0.4 + 0.2 * chance(k)) as f32).collect::<Vec<_>>());
        assert!(grains.along < 1.2 && grains.even < 0.02, "{grains:?}");
    }
    #[test]
    fn a_square_lighter_than_the_rest_is_not_even() {
        let f = face(&of(|x, y| if x < 0.125 && y < 0.125 { 0.6 } else { 0.5 }));
        assert!((f.even - 0.2).abs() < 0.01, "{f:?}");
    }
    #[test]
    fn what_repeats_is_found_and_how_far_apart() {
        let part = SIDE / 8;
        let tiled: Vec<f32> = (0..SIDE * SIDE).map(|k| chance(((k / SIDE % part) * part + k % SIDE % part) as u32) as f32).collect();
        let (like, far) = repeat(&tiled);
        assert!(like > 0.99 && (far / 7.5).fract().min(1.0 - (far / 7.5).fract()) < 0.45 && far >= 7.4, "{like} {far}");
        let never: Vec<f32> = (0..(SIDE * SIDE) as u32).map(|k| chance(k) as f32).collect();
        assert!(repeat(&never).0 < 0.03);
    }
}
