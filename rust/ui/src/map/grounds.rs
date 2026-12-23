//! The other worlds' grounds on their balls (today's StarMap.tsx `neighbourGrounds`, glMap.ts `groundShown`): which the map asks the game for, and
//! how each it has is drawn, faded in as it comes.
use egui::Pos2;
use rules::bodies::Role;

use super::system::{Sys, Told};

/// A ball drawn so many px round its middle, or more, its ground asked for (today's StarMap.tsx GROUND_SEEN); fading in over so many s (glMap.ts GROUND_FADE).
const GROUND_SEEN: f32 = 6.0;
const GROUND_FADE: f64 = 0.8;

/// A world whose ground the map asks for (today's `neighbourGroundOf`): of a system's gate's seed, one of its planets (its place among them) or, none,
/// its gate's world (that of a system one is not in).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Want {
    pub seed: u32,
    pub planet: Option<usize>,
}
/// One kept on the card: which world, the number its draws name its cube by (`cube`: never 0, the world one is on's), and how it lies on its ball
/// (its ground frame, by columns, as `Chart::ground`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kept {
    pub want: Want,
    pub key: i32,
    pub frame: [f64; 9],
}

impl Sys {
    /// Each body's ground, if the card has it (today's glMap.ts `wanted` and `others`, `groundShown`): the world one is on's, its own (`cube` 0),
    /// once baked; another's as kept. Faded in from nothing over 0.8 s if its ball was drawn without it just before, else all there at once. And those
    /// asked for (today's StarMap.tsx `neighbourGrounds`): another rocky planet, or another system's gate's world, its ball 6 px or more round its middle.
    pub(super) fn grounds(&mut self, shown: &[Option<(Pos2, f64, f32)>], t: &Told) -> Vec<Option<(i32, [f64; 9], f64)>> {
        let b = self.b.clone();
        let n = b.bodies.len();
        self.came.resize(n, None);
        self.without.resize(n, f64::NEG_INFINITY);
        self.wanted.clear();
        let mut out = vec![None; n];
        // (None of the Solar System's but Earth's own picture: Play in 3D has none of its worlds.)
        let none = self.seed == super::EARTH && !self.own;
        let mut asked: Vec<(f32, Want)> = Vec::new();
        for (i, x) in b.bodies.iter().enumerate() {
            let want = if none {
                None
            } else if x.gate {
                (!self.own).then_some(Want { seed: self.seed, planet: None })
            } else {
                let rocky = x.planet.as_ref().filter(|p| x.role == Role::Planet && !p.gate && !matches!(p.kind, rules::system::PlanetKind::GasGiant | rules::system::PlanetKind::IceGiant));
                rocky.and_then(|p| b.system.planets.iter().position(|q| q.id == p.id)).map(|k| Want { seed: self.seed, planet: Some(k) })
            };
            let had = if x.gate && self.own {
                t.chart.and_then(|c| c.ground).map(|g| (0, g))
            } else {
                want.and_then(|w| t.grounds.iter().find(|k| k.want == w)).map(|k| (k.key, k.frame))
            };
            if let (Some(w), None, Some((_, _, px))) = (want, had, shown[i])
                && px >= GROUND_SEEN
            {
                asked.push((px, w));
            }
            let Some((key, frame)) = had else {
                (self.came[i], self.without[i]) = (None, self.seconds);
                continue;
            };
            let came = *self.came[i].get_or_insert(if self.seconds - self.without[i] < 0.5 { self.seconds } else { f64::NEG_INFINITY });
            let k = ((self.seconds - came) / GROUND_FADE).clamp(0.0, 1.0);
            out[i] = Some((key, frame, k * k * (3.0 - 2.0 * k)));
        }
        asked.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.wanted = asked.into_iter().map(|(_, w)| w).collect();
        out
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use egui::Rect;
    use packet::map::Draw;

    use super::super::system::{Sys, Told};

    /// The other worlds' grounds (today's StarMap.tsx `neighbourGrounds`, glMap.ts `groundShown`): its rocky neighbours asked for once their balls
    /// are big enough, the biggest last; one the card keeps drawn with its cube, named by its number, faded in over 0.8 s as it comes.
    #[test]
    fn other_worlds_grounds_are_asked_for_and_fade_in() {
        let b = Arc::new(rules::bodies::system_bodies(&rules::system::star_system(&rules::environment::seeded_planet(3000), 3000), &rules::environment::seeded_planet(3000), 3000));
        let mut x = Sys::new(3000, b.clone(), true);
        // (Framed on a rocky neighbour of the gate's world, its ball big.)
        let rocky = b.system.planets.iter().find(|p| !p.gate && p.kind == rules::system::PlanetKind::Rocky).expect("a rocky neighbour");
        x.pick(b.bodies.iter().position(|y| y.id == rocky.id).expect("its body"));
        x.cam.now = x.cam.to;
        let ctx = egui::Context::default();
        let frame = |x: &mut Sys, grounds: &[super::Kept]| {
            let mut draws = Vec::new();
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 720.0))), ..Default::default() };
            let mut o = ctx.run_ui(input, |ui| {
                let t = Told { world: "", now: 1.765e12, on: None, chart: None, keys: &[], shift: false, ctrl: false, dt: 0.1, still: true, lit: None, grounds };
                let r = ui.max_rect();
                x.drawn(ui, (r, r), &t, &mut draws);
            });
            o.textures_delta.clear();
            draws
        };
        frame(&mut x, &[]);
        let want = *x.wanted.last().expect("a neighbour asked for");
        let rocky = |w: &super::Want| w.seed == 3000 && w.planet.is_some_and(|k| !b.system.planets[k].gate && !matches!(b.system.planets[k].kind, rules::system::PlanetKind::GasGiant | rules::system::PlanetKind::IceGiant));
        assert!(x.wanted.iter().all(rocky), "{:?}", x.wanted);
        let kept = [super::Kept { want, key: 7, frame: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] }];
        let cubed = |draws: &[Draw]| -> Vec<f32> {
            draws
                .iter()
                .filter_map(|d| match d {
                    Draw::Quad { program: packet::map::Program::World, told, .. } if told.iter().any(|(n, v)| *n == "cube" && *v == packet::map::Value::I(7)) => {
                        told.iter().find(|(n, _)| *n == "u_cubed").and_then(|(_, v)| if let packet::map::Value::F(f) = v { f.first().copied() } else { None })
                    }
                    _ => None,
                })
                .collect()
        };
        let firsts: Vec<f32> = (0..10).map(|_| cubed(&frame(&mut x, &kept)).first().copied().unwrap_or(-1.0)).collect();
        println!("{firsts:?}");
        assert!(firsts[0] < 0.2 && firsts.windows(2).all(|w| w[1] >= w[0]) && firsts[9] == 1.0, "{firsts:?}");
        assert!(!x.wanted.contains(&want), "kept, no longer asked for");
    }
}
