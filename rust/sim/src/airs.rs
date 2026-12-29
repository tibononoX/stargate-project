//! The air in the rooms of a place, a ship or a base (docs/rust-plan/16-flying-better/09-the-air-in-a-ship.md): each room one body of it, the same everywhere in it, and an opening a hole it goes
//! through, from the higher pressure to the lower, no faster than sound. Nothing of it is lost or made but by the place itself, which keeps its rooms at an air of its own. Pure; asks for no memory.
use base::sums::{exp, pow, sqrt};
use rules::environment::{Atmosphere, MOLAR_MASS, normalized_gases};

/// So many rooms, and so many openings, at the most.
pub const ROOMS: usize = 4;
pub const HOLES: usize = 4;
/// The gas constant, J/(mol·K); of a hole's size, what the air going through it takes up.
const R: f64 = 8.314;
const NARROWS: f64 = 0.65;
/// Through an open door with as much air on either side, it goes so fast both ways, m/s: what the two rooms hold is mixed.
const STIRS: f64 = 0.15;
/// A place makes a room's air again, or lets out what is too much, by two thirds in so long, s.
const MAKES: f64 = 15.0;
/// Each gas's heat capacity ratio, in the order of `GASES`.
const GAMMA: [f64; 7] = [1.4, 1.4, 1.67, 1.29, 1.31, 1.33, 1.29];

/// A room as its place tells it: its name, how much it holds, m³.
#[derive(Clone, Copy, Debug)]
pub struct Room {
    pub name: &'static str,
    pub holds: f64,
}
/// An opening: the room it is in, the one it gives on (none: outside); how big it is, m²; what shuts it from where on its way it begins to open to where all of it is, 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Hole {
    pub of: usize,
    pub to: Option<usize>,
    pub wide: f64,
    pub by: [f64; 2],
}
impl Hole {
    /// How big it is, m², what shuts it so far on its way; how much of it is open, 0 to 1.
    pub fn open(&self, at: f64) -> f64 {
        self.wide * self.opens(at)
    }
    fn opens(&self, at: f64) -> f64 {
        ((at - self.by[0]) / (self.by[1] - self.by[0])).clamp(0.0, 1.0)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Airs {
    pub rooms: &'static [Room],
    pub holes: &'static [Hole],
}
/// Under the first of these, hPa, an air is too thin to do much in (some 5,000 m up, where the highest towns are); under the second one faints in it in a minute or two (some 9,000 m up).
const THIN: [f64; 2] = [540.0, 300.0];
/// How much too thin an air of such a pressure is, hPa: 0, one lives in it; 1, one faints in it.
pub fn thin(hpa: f64) -> f64 {
    ((THIN[0] - hpa) / (THIN[0] - THIN[1])).clamp(0.0, 1.0)
}
/// An air: so much of each gas, mol/m³, in the order of `GASES`; how warm, K.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gas {
    pub of: [f64; 7],
    pub kelvin: f64,
}
/// None at all.
pub const VOID: Gas = Gas { of: [0.0; 7], kelvin: 293.15 };
/// What a ship keeps its rooms at: the Earth's at its sea, 20 °C (nitrogen, oxygen, argon).
pub const KEPT: Gas = Gas { of: [32.46, 8.71, 0.39, 0.0, 0.0, 0.0, 0.0], kelvin: 293.15 };
impl Gas {
    /// A world's, at such a pressure, hPa, so warm, °C.
    pub fn at(of: &Atmosphere, hpa: f64, celsius: f64) -> Gas {
        let kelvin = (celsius + 273.15).max(30.0);
        let all = hpa.max(0.0) * 100.0 / (R * kelvin);
        Gas { of: normalized_gases(of).list().map(|s| s * all), kelvin }
    }
    /// All its gases together, mol/m³; its pressure, hPa; its density, kg/m³; how fast sound goes in it, m/s.
    pub fn all(&self) -> f64 {
        self.of.iter().sum()
    }
    pub fn hpa(&self) -> f64 {
        self.all() * R * self.kelvin / 100.0
    }
    pub fn density(&self) -> f64 {
        self.of.iter().zip(MOLAR_MASS).map(|(n, m)| n * m / 1000.0).sum()
    }
    pub fn sound(&self) -> f64 {
        match self.density() {
            d if d > 0.0 => sqrt(self.gamma() * self.hpa() * 100.0 / d),
            _ => 0.0,
        }
    }
    fn gamma(&self) -> f64 {
        match self.all() {
            all if all > 0.0 => self.of.iter().zip(GAMMA).map(|(n, g)| n * g).sum::<f64>() / all,
            _ => 1.4,
        }
    }
    /// How much of it goes through a square metre of hole to where the pressure is so much of its own (0 to 1), mol/s: at the speed of sound under some half of it, slower as the two come near.
    fn pours(&self, to: f64) -> f64 {
        let g = self.gamma();
        let r = to.clamp(pow(2.0 / (g + 1.0), g / (g - 1.0)), 1.0);
        let fast = sqrt((2.0 / (g - 1.0) * (pow(r, 2.0 / g) - pow(r, (g + 1.0) / g))).max(0.0));
        NARROWS * self.all() * self.sound() * fast
    }
    /// So much of another, mol/m³ of this room, come into it.
    fn takes(&mut self, more: f64, from: &Gas) {
        let (was, share) = (self.all(), more / from.all().max(1e-300));
        if more > 0.0 {
            self.kelvin = (was * self.kelvin + more * from.kelvin) / (was + more);
            self.of.iter_mut().zip(from.of).for_each(|(n, f)| *n += f * share);
        }
    }
    /// So much of all it has gone, mol/m³.
    fn gives(&mut self, less: f64) {
        let left = 1.0 - (less / self.all().max(1e-300)).min(1.0);
        self.of.iter_mut().for_each(|n| *n *= left);
    }
}
/// What its rooms hold now, and what goes through each opening, kg/s, out of the room it is in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    pub rooms: [Gas; ROOMS],
    pub goes: [f64; HOLES],
}
impl Default for Held {
    fn default() -> Held {
        Held { rooms: [KEPT; ROOMS], goes: [0.0; HOLES] }
    }
}
impl Held {
    /// `dt` s on: what shuts each opening so far on its way (`open`); the air outside (none: nothing goes in or out there, as under water); whether the place makes its air (its power up): in a room
    /// that nothing opens on the outside.
    pub fn beat(&mut self, place: &Airs, open: &[f64], outside: Option<&Gas>, makes: bool, dt: f64) {
        self.goes = [0.0; HOLES];
        for (k, (h, at)) in place.holes.iter().zip(open).enumerate() {
            let wide = h.open(*at);
            if wide > 0.0 && (h.to.is_some() || outside.is_some()) {
                let was = self.rooms[h.of].density();
                self.through(place, h, wide, outside.unwrap_or(&VOID), dt);
                self.goes[k] = (was - self.rooms[h.of].density()) * place.rooms[h.of].holds / dt.max(1e-9);
            }
        }
        if makes {
            let shut = if outside.is_some() { place.ways(open, None) } else { [0.0; ROOMS] };
            let by = 1.0 - exp(-dt / MAKES);
            for (r, _) in self.rooms.iter_mut().zip(shut).take(place.rooms.len()).filter(|(_, way)| *way <= 0.0) {
                r.of.iter_mut().zip(KEPT.of).for_each(|(n, k)| *n += (k - *n) * by);
                r.kelvin += (KEPT.kelvin - r.kelvin) * by;
            }
        }
    }
    /// Through one opening, so wide: from the higher pressure to the lower, never past where the two are as one; then what goes both ways.
    fn through(&mut self, place: &Airs, h: &Hole, wide: f64, outside: &Gas, dt: f64) {
        let holds = |r: Option<usize>| r.map_or(f64::INFINITY, |r| place.rooms[r].holds);
        let of = |air: &Held, r: Option<usize>| r.map_or(*outside, |r| air.rooms[r]);
        let ends = [Some(h.of), h.to];
        let [a, b] = ends.map(|r| of(self, r));
        let ([high, low], [from, to]) = if a.hpa() >= b.hpa() { ([a, b], ends) } else { ([b, a], [ends[1], ends[0]]) };
        if high.all() <= 0.0 {
            return;
        }
        // (What would make the two as one, mol; the rest of the way there is a slowing one: however wide the hole and long the beat, they never pass each other.)
        let even = (high.hpa() - low.hpa()) * 100.0 / (R * high.kelvin) / (1.0 / holds(from) + 1.0 / holds(to));
        if even > 0.0 {
            let went = even * (1.0 - exp(-high.pours(low.hpa() / high.hpa()) * wide * dt / even));
            self.moves(place, went, (from, to), &high);
        }
        let [a, b] = ends.map(|r| of(self, r));
        // (As much one way as the other by its pressure, fewer moles of the warmer: neither side's changes.)
        let [pa, pb] = [&a, &b].map(|g| g.all() * g.kelvin);
        let least = (pa * holds(ends[0])).min(pb * holds(ends[1]));
        if least > 0.0 {
            let both = 0.5 * least * (1.0 - exp(-2.0 * STIRS * wide * dt * pa.min(pb) / least));
            self.moves(place, both / a.kelvin, (ends[0], ends[1]), &a);
            self.moves(place, both / b.kelvin, (ends[1], ends[0]), &b);
        }
    }
    /// What each room's pressure comes to, hPa, what shuts its openings left so far on its way: that outside where there is a way there, else one for all the rooms it is open to.
    pub fn settles(&self, place: &Airs, open: &[f64], outside: Option<&Gas>) -> [f64; ROOMS] {
        let out = if outside.is_some() { place.ways(open, None) } else { [0.0; ROOMS] };
        core::array::from_fn(|r| {
            if out[r] > 0.0 {
                return outside.map_or(0.0, Gas::hpa);
            }
            let ways = place.ways(open, Some(r));
            let of = |k: usize| if ways[k] > 0.0 { place.rooms[k].holds } else { 0.0 };
            let (had, holds) = (0..place.rooms.len()).fold((0.0, 0.0), |(had, holds), k| (had + of(k) * self.rooms[k].hpa(), holds + of(k)));
            if holds > 0.0 { had / holds } else { 0.0 }
        })
    }
    /// Which rooms, one lives in now, one would faint in were that opening open whole.
    pub fn empties(&self, place: &Airs, open: &[f64], hole: usize, outside: Option<&Gas>) -> [bool; ROOMS] {
        let mut then = [0.0; HOLES];
        then.iter_mut().zip(open).for_each(|(t, o)| *t = *o);
        then[hole] = 1.0;
        let to = self.settles(place, &then[..open.len()], outside);
        core::array::from_fn(|r| r < place.rooms.len() && thin(self.rooms[r].hpa()) < 1.0 && thin(to[r]) >= 1.0)
    }
    /// So many moles of an air gone from one room to another.
    fn moves(&mut self, place: &Airs, went: f64, (from, to): (Option<usize>, Option<usize>), air: &Gas) {
        if let Some(r) = from {
            self.rooms[r].gives(went / place.rooms[r].holds);
        }
        if let Some(r) = to {
            self.rooms[r].takes(went / place.rooms[r].holds, air);
        }
    }
}
impl Airs {
    /// How open the way is from each room to that one (none: outside), 0 (shut) to 1, by the least open door on the most open way there; one's own: 1.
    pub fn ways(&self, open: &[f64], to: Option<usize>) -> [f64; ROOMS] {
        let mut ways = [0.0; ROOMS];
        if let Some(r) = to {
            ways[r] = 1.0;
        }
        for _ in 0..ROOMS {
            for (h, at) in self.holes.iter().zip(open) {
                let opens = h.opens(*at);
                match h.to {
                    None if to.is_none() => ways[h.of] = f64::max(ways[h.of], opens),
                    None => {}
                    Some(t) => {
                        let (a, b) = (ways[h.of], ways[t]);
                        ways[h.of] = a.max(b.min(opens));
                        ways[t] = b.max(a.min(opens));
                    }
                }
            }
        }
        ways
    }
}

#[cfg(test)]
#[path = "airs/tests.rs"]
mod tests;
