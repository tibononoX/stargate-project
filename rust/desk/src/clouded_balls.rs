//! Clouds on a world seen as a ball in the sky: laid into its ground's picture (`afar.rs`) on a job's thread, from its own weather, and made again as that goes on. The sky's own
//! program knows nothing of them (`clouded.rs` has those of the worlds near enough for a scene of their own).
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use base::jobs::{Asked, Need, Pool, State};
use draw::clouds::shapes;
use rules::light::reflects;
use world::weather::systems::{Lows, Made, Systems, Systems_, over};
use world::weather::{Grounds, Hours, Table};
use world::worlds::Placed;

/// How many points a face its weather is asked at, whatever its picture has.
const ASKED: usize = 128;
/// Made again once its weather is so many hours on.
const OLD: f64 = 1.0;
/// How wide the shapes its clouds are cut to are laid, km; those combed along their wind, and how far apart its steps are where it is swift (`clouded.wgsl`, from afar).
const WIDE: [f64; 2] = [610.0, 227.0];
const COMBED: [f64; 2] = [590.0, 101.0];

/// What a world's clouds are made of, its ground's picture as it was baked: so little that the world itself is let go of.
struct Under {
    numbers: world::given::World_,
    table: Table,
    made: Made,
    km: f64,
    begins: [f64; 3],
    ground: Vec<u8>,
    side: usize,
    /// The shapes' smaller sizes (`shapes::coarser`): a point of its picture is some 20 km wide.
    shapes: Vec<u8>,
}
/// Of one world: its world till they are begun, what they are made of from then on; which hour of its weather its picture has.
pub struct Cloudy {
    place: Option<Arc<Placed>>,
    under: Option<Arc<Under>>,
    making: Option<Asked<(Arc<Under>, Vec<u8>)>>,
    hour: f64,
}
/// The way of a point of a face (+x, -x, +y, -y, +z, -z), as `pass/globed.wgsl` `cubeWay` bakes it.
fn way(face: usize, s: f64, t: f64) -> [f64; 3] {
    let v = match face {
        0 => [1.0, -t, -s],
        1 => [-1.0, -t, s],
        2 => [s, 1.0, t],
        3 => [s, -1.0, -t],
        4 => [s, -t, 1.0],
        _ => [-s, -t, -1.0],
    };
    let l = base::sums::length(v);
    v.map(|c| c / l)
}
/// How much one of the shapes' noises (0 the heaps', 2 the sheets') stands at a place, 0 to 1: between the points round it of the block's size whose points are about as far
/// apart as those it is read by (`apart`, of the block's width).
fn stands(sizes: &[u8], noise: usize, p: [f64; 3], apart: f64) -> f32 {
    let (mut n, mut from) = (shapes::COARSE, 0);
    while n > 4 && apart * n as f64 > 1.4 {
        from += 4 * n * n * n;
        n /= 2;
    }
    let block = &sizes[from..];
    let at = p.map(|v| v.rem_euclid(1.0) * n as f64 - 0.5);
    let (c, f) = (at.map(|v| v.floor()), at.map(|v| (v - v.floor()) as f32));
    let mut sum = 0.0;
    for k in 0..8usize {
        let by = [k & 1, k >> 1 & 1, k >> 2];
        let [x, y, z] = core::array::from_fn(|i| (c[i] as i64 + by[i] as i64).rem_euclid(n as i64) as usize);
        let share: f32 = (0..3).map(|i| if by[i] == 1 { f[i] } else { 1.0 - f[i] }).product();
        sum += share * f32::from(block[4 * ((z * n + y) * n + x) + noise]);
    }
    sum / 255.0
}
/// Light as a byte of a picture.
fn byte(light: f64) -> u8 {
    let v = if light <= 0.003_130_8 { 12.92 * light } else { 1.055 * light.powf(1.0 / 2.4) - 0.055 };
    (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}
impl Under {
    fn of(p: &Placed, ground: Vec<u8>, side: usize, shapes: Arc<Vec<u8>>) -> Under {
        let begins = crate::clouded::begins(p.mapped.facts.seed).map(f64::from);
        Under { numbers: p.numbers, table: p.mapped.plan.weather.clone(), made: p.weather(), km: p.mapped.map.radius_km, begins, ground, side, shapes: shapes::coarser(&shapes) }
    }
    /// How much of a point is covered, how thick its clouds are where they are deepest, the wind that combs them: its weather there.
    fn asked(&self, told: &Systems_, grounds: &Grounds, d: [f64; 3]) -> Asks {
        let o = over(&self.numbers, told, d, &grounds.at(d));
        let [low, middle, high, tower] = [o.low, o.middle, o.high, o.tower];
        let bare = (1.0 - 0.8 * low) * (1.0 - 0.92 * middle) * (1.0 - 0.35 * high) * (1.0 - 0.97 * tower);
        let [x, y, z] = o.combed;
        [1.0 - bare, 34.0 + 16.0 * middle + 120.0 * tower, x, y, z]
    }
    /// Its picture at an hour of its weather, every size one after the other, each its six faces in turn.
    fn at(&self, hours: f64) -> Vec<u8> {
        let (mut room, mut all, mut told) = (Lows::new(), Systems::new(), Box::new(<Systems_ as base::bytemuck::Zeroable>::zeroed()));
        self.made.at(&self.table, hours, &mut room, &mut all);
        all.give(&self.made, &mut told);
        let grounds = Grounds::new(&self.table, self.made.tracks.clock.season_at(hours));
        let mid = |i: usize, n: usize| (2 * i + 1) as f64 / n as f64 - 1.0;
        let covers: Vec<Asks> = (0..6 * ASKED * ASKED).map(|k| self.asked(&told, &grounds, way(k / (ASKED * ASKED), mid(k % ASKED, ASKED), mid(k / ASKED % ASKED, ASKED)))).collect();
        let (side, light): (usize, [f64; 256]) = (self.side, core::array::from_fn(|c| reflects(c as f64 / 255.0)));
        let mut out = self.ground.clone();
        for (k, px) in out.chunks_exact_mut(4).enumerate() {
            let (face, i, j) = (k / (side * side), k % side, k / side % side);
            let [much, thick, x, y, z] = between(&covers[face * ASKED * ASKED..][..ASKED * ASKED], [i, j], side);
            if much < 0.004 {
                continue;
            }
            // (Too small a picture for shapes: the plain cover.)
            let (mut cut, mut deep) = (much, 0.35 + 0.5 * much);
            if side > ASKED {
                let shape = self.shape(way(face, mid(i, side), mid(j, side)), [x, y, z]);
                // (As `clouded.wgsl` has them from as far: the shapes fray a sheet, and it is thinner where there is less of it.)
                let over = 0.5 + 0.4 * (shape - 0.5) - 1.0 + much;
                let edge = 0.42f32.min(1.2 * much.min(1.0 - much)).max(0.05);
                let within = ((over + edge) / (2.0 * edge)).clamp(0.0, 1.0);
                cut = 0.7 * within * within * (3.0 - 2.0 * within) + 0.3 * much;
                deep = 0.7 * ((over + edge) / 0.95).clamp(0.0, 1.0) + 0.3 * 0.45;
            }
            // (How much light so thick a cloud sends back, `clouded.wgsl` `sentBack_` under a high sun; the land goes on through the rest.)
            let on = 0.14 * thick * deep.powf(1.9);
            let hides = f64::from(cut * on / (1.333 + on));
            for c in &mut px[..3] {
                *c = byte(light[usize::from(*c)] * (1.0 - hides) * (1.0 - hides) + 0.97 * hides);
            }
        }
        sizes(out, side)
    }
    /// How high the shapes stand at a way, 0 to 1, combed there by a wind: their mean over five steps along it.
    fn shape(&self, d: [f64; 3], wind: [f32; 3]) -> f32 {
        let at = |w: f64, noise: usize, off: [f64; 3], wider: f64| stands(&self.shapes, noise, core::array::from_fn(|c| (d[c] * self.km + off[c]) / w + self.begins[c]), wider * std::f64::consts::FRAC_PI_2 * self.km / self.side as f64 / w);
        let even = |v: f32, spread: f32| 0.5 + 0.5 * (0.8 * (v - 0.5) / (0.2887 * spread)).tanh();
        let own = even(0.5 * (at(WIDE[0], 0, [0.0; 3], 1.0) + at(WIDE[1], 0, [0.0; 3], 1.0)), 0.707);
        let wind = wind.map(f64::from);
        let swift = base::sums::length(wind);
        let comb = base::sums::smooth(3.0, 16.0, swift) as f32;
        if comb <= 0.0 {
            return own;
        }
        // (Four times coarser than its points: combed, what is fine is drawn out into lines a point or two apart.)
        let combed: f32 = (-2i32..=2).map(|k| (3 - k.abs()) as f32 / 9.0 * at(COMBED[0], 2, wind.map(|v| v / swift * COMBED[1] * f64::from(k)), 4.0)).sum();
        0.5 + (1.0 - 0.6 * comb) * (own - 0.5) + 0.6 * comb * (even(combed, 0.62) - 0.5)
    }
}
/// What a point is asked for (`Under::asked`).
type Asks = [f32; 5];
/// What lies between a face's points at the one `i`, `j` of `side` a side.
fn between(covers: &[Asks], at: [usize; 2], side: usize) -> Asks {
    let [x, y] = at.map(|v| ((v as f32 + 0.5) * ASKED as f32 / side as f32 - 0.5).clamp(0.0, (ASKED - 1) as f32));
    let (i, j) = (x as usize, y as usize);
    let (u, v, i1, j1) = (x - i as f32, y - j as f32, (i + 1).min(ASKED - 1), (j + 1).min(ASKED - 1));
    core::array::from_fn(|c| {
        let g = |i: usize, j: usize| covers[j * ASKED + i][c];
        (1.0 - v) * ((1.0 - u) * g(i, j) + u * g(i1, j)) + v * ((1.0 - u) * g(i, j1) + u * g(i1, j1))
    })
}
/// Six faces one after the other, then their halves, down to the least a kept ground has.
fn sizes(faces: Vec<u8>, side: usize) -> Vec<u8> {
    let (mut all, mut from, mut side) = (faces, 0, side);
    for _ in 1..draw::globed::levels(side as u32) {
        let half = side / 2;
        for k in 0..6 * half * half * 4 {
            let (c, p) = (k % 4, k / 4);
            let (face, x, y) = (p / (half * half), 2 * (p % half), 2 * (p / half % half));
            let at = |i: usize, j: usize| u32::from(all[from + 4 * (face * side * side + (y + j) * side + x + i) + c]);
            all.push(((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) / 4) as u8);
        }
        from += 6 * side * side * 4;
        side = half;
    }
    all
}
impl Cloudy {
    /// A frame: its picture, when there is one newer than the last; one asked for as its weather goes on. `ground`: its faces as they were baked, once they are read back.
    pub fn beat(&mut self, pool: &Pool, ground: &mut Option<Vec<u8>>, shapes: &Arc<Vec<u8>>, time: f64) -> Option<Picture> {
        if let Some(job) = &mut self.making {
            return match job.take() {
                State::Waiting => None,
                State::Done((under, picture)) => {
                    (self.under, self.making) = (Some(under), None);
                    Some(Picture(picture))
                }
                State::Failed => {
                    self.making = None;
                    None
                }
            };
        }
        let hours = Hours::of(time).told();
        if (hours - self.hour).abs() < OLD {
            return None;
        }
        self.making = if let Some(u) = self.under.clone() {
            Some(pool.ask(Need::Idle, move |_| (u.clone(), u.at(hours))))
        } else {
            let (place, faces) = (self.place.clone()?, ground.take()?);
            self.place = None;
            let (side, shapes) = (((faces.len() / 24) as f64).sqrt().round() as usize, shapes.clone());
            Some(pool.ask(Need::Ahead, move |_| {
                let u = Arc::new(Under::of(&place, faces, side, shapes));
                let picture = u.at(hours);
                (u, picture)
            }))
        };
        self.hour = hours;
        None
    }
}
/// A ground with its clouds, every size of it.
pub struct Picture(Vec<u8>);
impl Picture {
    /// Onto its cube.
    pub fn put(&self, queue: &wgpu::Queue, cube: &wgpu::Texture) {
        let mut from = 0;
        for level in 0..cube.mip_level_count() {
            let side = cube.width() >> level;
            let long = (6 * side * side * 4) as usize;
            let into = wgpu::TexelCopyTextureInfo { mip_level: level, ..cube.as_image_copy() };
            let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * side), rows_per_image: Some(side) };
            queue.write_texture(into, &self.0[from..from + long], layout, wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 6 });
            from += long;
        }
    }
}
/// The ball of the world one is on: the map draws it with that world's own ground (`Scene::globe`), which has no clouds, so with this once they are laid.
pub(crate) struct Home {
    place: Arc<Placed>,
    cube: wgpu::Texture,
    view: wgpu::TextureView,
    back: Option<(wgpu::Buffer, Arc<AtomicBool>)>,
    faces: Option<Vec<u8>>,
    cloudy: Cloudy,
    laid: bool,
}
impl crate::afar::Afar {
    /// A frame with the map open: the ball of the world one is on, its ground copied as it was baked, then its clouds as its weather goes on.
    pub(crate) fn home_beat(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), pool: &Pool, scene: &draw::scene::Scene, (place, time): (&Arc<Placed>, f64)) {
        if self.home.as_ref().is_some_and(|h| !Arc::ptr_eq(&h.place, place)) {
            self.home = None;
        }
        let Some(shapes) = self.clouds.clone() else { return };
        if self.home.is_none()
            && let Some(cloudy) = self.cloudy_of(place)
            && let Some(cube) = scene.globe_kept(device, queue, crate::afar::FINE)
        {
            let view = cube.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::Cube), ..Default::default() });
            let back = Some(crate::afar::read_back(device, queue, &cube));
            self.home = Some(Home { place: place.clone(), cube, view, back, faces: None, cloudy, laid: false });
        }
        let Some(h) = &mut self.home else { return };
        if let Some((buffer, _)) = h.back.take_if(|b| b.1.load(Relaxed)) {
            h.faces = buffer.slice(..).get_mapped_range().ok().map(|data| data.to_vec());
        }
        if let Some(picture) = h.cloudy.beat(pool, &mut h.faces, &shapes, time) {
            picture.put(queue, &h.cube);
            h.laid = true;
        }
    }
    /// That ball, once its clouds are laid.
    pub(crate) fn home_ball(&self, place: &Arc<Placed>) -> Option<&wgpu::TextureView> {
        self.home.as_ref().filter(|h| h.laid && Arc::ptr_eq(&h.place, place)).map(|h| &h.view)
    }
    /// The clouds a world's ball is to have: none with the weather's switch off, or where its air holds none.
    pub(crate) fn cloudy_of(&self, place: &Arc<Placed>) -> Option<Cloudy> {
        let any = self.clouds.is_some() && crate::clouded::any(place);
        any.then(|| Cloudy { place: Some(place.clone()), under: None, making: None, hour: f64::NEG_INFINITY })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each size is there, whole, down to the least a kept ground has, and holds what it halves.
    #[test]
    fn every_size_of_a_picture_is_there() {
        let side = 32;
        let all = sizes(vec![77; 6 * side * side * 4], side);
        assert_eq!(all.len(), 4 * 6 * (32 * 32 + 16 * 16 + 8 * 8));
        assert!(all.iter().all(|b| *b == 77));
    }
    /// A byte made light and back is itself.
    #[test]
    fn a_ground_with_no_cloud_over_it_stays_as_it_was() {
        for c in 0..=255u8 {
            assert_eq!(byte(reflects(f64::from(c) / 255.0)), c);
        }
    }
}
