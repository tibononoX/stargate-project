//! The sky's bodies' grounds (today's world.ts `askShownGrounds`, and `ground` and `near` of its planetsFrom): the sky told which of its system's bodies
//! the card keeps a ground of, before its moment; what it asks for after: those in view drawn 4 px across or more, and one drawn 250 px across finer,
//! kept till it is under 150 (nothing baked for what cannot be seen); the cubes in its places, for the scene. The very cubes the star map draws
//! (afar.rs): a world in the sky is the one on the map and the one landed on. And what the map asks for, beside the sky's, made the same way.
use std::sync::Arc;

use crate::afar::{FINE as SIDE, SMALL};
use rules::bodies::SystemBodies;
use world::other_world::Which;
use world::sky::{Grounds, PLANETS, SkyPlanet};

use crate::afar::{Afar, Ask, which_of};
use crate::flown::Flown;

/// So many px across a body is drawn, or more, its ground asked for; its finer one from, and let go under (world.ts GROUND_FROM, FINE_FROM, FINE_TO).
pub(crate) const GROUND_FROM: f64 = 4.0;
pub(crate) const FINE_FROM: f64 = 250.0;
const FINE_TO: f64 = 150.0;

/// Each sky place's cube, by the number it is kept by; the finer one's.
pub type Places<'a> = ([Option<(i32, &'a wgpu::Texture)>; PLANETS], Option<(i32, &'a wgpu::Texture)>);

#[derive(Default)]
pub struct Skyward {
    /// The grounds kept; those the map asked for at its last frame.
    pub afar: Afar,
    pub wanted: Vec<ui::Want>,
    /// Whether the map is open: it draws the world one is on as a ball too.
    pub map: bool,
    /// Its system's map, made once a system.
    bodies: Option<(u32, Arc<SystemBodies>)>,
    /// Whether one the sky asked for at the last frame is still to come.
    owes: bool,
}
impl Skyward {
    /// A frame, its moment told: the sky's places filled as it told them, then what the map and the sky ask for made (`across`: the view's px).
    pub fn beat(&mut self, (device, queue, encoder): (&wgpu::Device, &draw::writes::Queue, &mut wgpu::CommandEncoder), pool: &base::jobs::Pool, scene: &mut draw::scene::Scene, f: &Flown, across: u32) -> Result<(), String> {
        let afar = std::mem::take(&mut self.afar);
        let (places, near) = self.places(&afar, f);
        scene.sky_grounds(device, encoder, &places, near)?;
        let focal = f64::from(across) / (2.0 * f64::from(f.wide()));
        let mut asks: Vec<Ask> = self.wanted.iter().filter_map(|w| which_of(*w)).map(|w| (w, SMALL)).collect();
        let sky = self.asked(&afar, f, focal);
        asks.extend_from_slice(&sky);
        self.afar = afar;
        let (on, shapes) = f.clouded.own();
        self.afar.clouded(shapes.filter(|_| on));
        self.afar.beat((device, queue), pool, scene, &asks, f.when.time);
        if self.map {
            self.afar.home_beat((device, queue), pool, scene, (f.over.place(), f.when.time));
        }
        self.owes = sky.iter().any(|a| self.afar.owes(*a));
        Ok(())
    }
    /// The world a body of the sky is: a planet or a moon of its system, or the world itself from far out.
    fn which(&mut self, f: &Flown, p: &SkyPlanet) -> Option<Which> {
        let facts = &f.over.place().mapped.facts;
        let Some(body) = p.body else { return p.home.then_some(facts.which) };
        Which::of_map(facts.which.seed, &self.bodies(f), body)
    }
    /// Its system's map, made once a system.
    fn bodies(&mut self, f: &Flown) -> Arc<SystemBodies> {
        let facts = &f.over.place().mapped.facts;
        let seed = facts.which.seed;
        match &self.bodies {
            Some((s, b)) if *s == seed => b.clone(),
            _ => self.bodies.insert((seed, Arc::new(facts.bodies_of(&facts.home)))).1.clone(),
        }
    }
    fn whiches(&mut self, f: &Flown) -> Vec<Option<Which>> {
        f.over.light.hour.planets.iter().map(|p| self.which(f, p)).collect()
    }
    /// The sky told the grounds the card keeps of its bodies (as they were last drawn), before its moment.
    pub fn tell(&mut self, f: &mut Flown) {
        let whiches = self.whiches(f);
        let (bodies, own) = (self.bodies(f), f.over.place().mapped.facts.which);
        let afar = &self.afar;
        let mut g = Grounds::default();
        for (p, w) in f.over.light.hour.planets.iter().zip(&whiches) {
            let Some(w) = *w else { continue };
            let body = if p.home { None } else { p.body };
            if let Some(k) = afar.of((w, SMALL)) {
                g.kept.push((body, k.frame));
            }
            if let Some(k) = afar.of((w, SIDE)) {
                g.fine = Some((body, k.frame, k.top));
            }
        }
        // (What each kept of its system reflects, those under the horizon too: the land and the eye are lit by them as they rise.)
        let mean = |w: Which| afar.of((w, SMALL)).and_then(|k| k.mean);
        g.means.extend((0..bodies.bodies.len()).filter_map(|b| Some((Some(b), mean(Which::of_map(own.seed, &bodies, b)?)?))));
        g.means.extend(mean(own).map(|m| (None, m)));
        f.over.light.sky.tell_grounds(g);
        f.others.grounds_owed = self.owes;
        // (And the worlds beside: which of them a ball could stand for, its grounds there.)
        let balls = &mut f.others.balls;
        if balls.capacity() == 0 {
            balls.reserve(PLANETS);
        }
        balls.clear();
        for (p, w) in f.over.light.hour.planets.iter().zip(&whiches) {
            if let (Some(body), Some(w), false) = (p.body, *w, balls.len() == balls.capacity()) {
                balls.push((body as u32, afar.of((w, SMALL)).is_some(), afar.of((w, SIDE)).is_some()));
            }
        }
    }
    /// What the sky asks for, the biggest drawn last (`focal`: px a radian across, at the middle of the view).
    pub fn asked(&mut self, afar: &Afar, f: &Flown, focal: f64) -> Vec<Ask> {
        let whiches = self.whiches(f);
        let mut asks: Vec<(f64, Ask)> = Vec::new();
        let sky = &f.moment.sky;
        let [frame, window] = [sky.u_frame, sky.u_way].map(|m| m.map(|c| [f64::from(c.v.x), f64::from(c.v.y), f64::from(c.v.z)]));
        for (p, w) in f.over.light.hour.planets.iter().zip(whiches) {
            let px = 2.0 * p.wide * focal;
            let Some(w) = w.filter(|_| px >= GROUND_FROM && in_view(frame, window, p.at, p.wide)) else { continue };
            asks.push((px, (w, SMALL)));
            if px >= FINE_FROM || (px >= FINE_TO && afar.of((w, SIDE)).is_some()) {
                asks.push((px, (w, SIDE)));
            }
        }
        asks.sort_by(|a, b| a.0.total_cmp(&b.0));
        asks.into_iter().map(|(_, a)| a).collect()
    }
    /// Each sky place's kept cube, and the finer one's, as the moment told them.
    pub fn places<'a>(&mut self, afar: &'a Afar, f: &Flown) -> Places<'a> {
        let whiches = self.whiches(f);
        let mut out: Places<'a> = ([None; PLANETS], None);
        for (p, w) in f.over.light.hour.planets.iter().zip(whiches) {
            let Some(w) = w else { continue };
            if let Some((slot, _)) = p.ground
                && let Some(k) = afar.of((w, SMALL))
                && slot < PLANETS
            {
                out.0[slot] = Some((k.key, &k.cube));
            }
            if p.near.is_some() {
                out.1 = afar.of((w, SIDE)).map(|k| (k.key, &k.cube));
            }
        }
        out
    }
}

/// Whether any of a body's disc is in the view: its way through the view's window (the sky's `u_way`: its right, its up, as wide as half the window,
/// and its middle), widened by its own radius. The window is as the land lies under the eye, a body's way (`at`) as the gate's: `frame` (`u_frame`) between
/// them, as the sky is drawn (`pass_sky`: the way a pixel looks, its last number turned over). Far round from the gate the two are nothing alike.
fn in_view(frame: [[f64; 3]; 3], window: [[f64; 3]; 3], at: [f64; 3], wide_by: f64) -> bool {
    let turned: [f64; 3] = std::array::from_fn(|k| (0..3).map(|i| at[i] * frame[k][i]).sum::<f64>() * if k == 2 { -1.0 } else { 1.0 });
    let col = |k: usize| window[k];
    let len = |v: [f64; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    let (right, up, ahead) = (col(0), col(1), col(2));
    let (wide, tall, far) = (len(right), len(up), len(ahead));
    let along = |v: [f64; 3], n: f64| (0..3).map(|i| turned[i] * v[i]).sum::<f64>() / n.max(1e-12);
    let (x, y, z) = (along(right, wide), along(up, tall), along(ahead, far));
    // (A body as wide as a radian or so, or behind: in view where its edge comes round.)
    if wide_by > 0.5 {
        return z > -wide_by.sin();
    }
    if z <= 0.0 {
        return false;
    }
    let (sx, sy) = (x / z, y / z);
    let r = wide_by.tan();
    sx.abs() - r * (1.0 + sx * sx) <= wide / far && sy.abs() - r * (1.0 + sy * sy) <= tall / far
}

#[cfg(test)]
mod tests {
    use super::in_view;

    /// (Ticket 24: from a moon, its planet filling the middle of the view was told out of it, and stayed a grey ball.)
    #[test]
    fn a_body_in_the_middle_of_the_view_is_in_it_wherever_one_stands() {
        // (Looking level, half a radian or so each way: its right, its up, and ahead, down the frame's own back.)
        let window = [[0.6, 0.0, 0.0], [0.0, 0.35, 0.0], [0.0, 0.0, -1.0]];
        let gate = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]];
        let far = [[0.0, 0.0, -1.0], [0.6, 0.8, 0.0], [0.8, -0.6, 0.0]];
        for frame in [gate, far] {
            // (What a pixel's way is in the frame the bodies are told in, as `pass_sky` turns it.)
            let seen = |d: [f64; 3]| std::array::from_fn(|i| d[0] * frame[0][i] + d[1] * frame[1][i] - d[2] * frame[2][i]);
            assert!(in_view(frame, window, seen([0.0, 0.0, -1.0]), 0.01), "in its middle");
            assert!(!in_view(frame, window, seen([0.0, 0.0, 1.0]), 0.01), "behind");
            assert!(!in_view(frame, window, seen([1.0, 0.0, 0.0]), 0.01), "aside");
            assert!(in_view(frame, window, seen([0.0, 0.0, -1.0]), 1.0), "wide, before one");
        }
    }
}
