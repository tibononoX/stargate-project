//! What crossed the ground near the eye (`sim::tracks`), told to what paints it (draw/shaders/ground/tracked.wgsl, which says how the list lies): each print by its
//! place on the chart, found by the square of it one paints. Told where a print comes, never each frame; painted into the rings again there (`Rings::again`).
use base::bytemuck;

use crate::data::Data;

/// The list, as the shaders name it.
pub const LIST: &str = "tracks_";
/// How wide a square of the chart is, m; how many each way, wrapped round; how many prints one names.
const SQUARE: f64 = 2.0;
const ACROSS: usize = 128;
const NAMED: usize = 16;
/// How many are told.
pub const ROOM: usize = 4096;
/// Where each part begins, in fours of numbers.
const SQUARES_AT: usize = 1;
const EACH_AT: usize = SQUARES_AT + ACROSS * ACROSS * NAMED / 4;
pub const BYTES: usize = 16 * (EACH_AT + 2 * ROOM);
/// How far the eye goes before they are told anew round it, m; as far round it as all of them are surely told: past the last ring that shows any.
pub const AWAY: f64 = 16.0;
pub const REACH: f64 = 0.5 * SQUARE * ACROSS as f64 - AWAY;

/// A print on the chart: its middle, m; the way its front points, one long; what it is (`sim::tracks::What`); how hard pressed (a ship's: how far across it goes either way, m, and `to` as long as it goes along); how much is left of it, 0 to 1;
/// how far it reaches, m; when it was left and how long it lasts, as who tells it has them (`Scene::tracks_fade`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Told {
    pub at: [f64; 2],
    pub to: [f64; 2],
    pub what: u8,
    pub press: f32,
    pub left: f32,
    pub reach: f64,
    pub kept: (f64, f32),
}
/// Painted again once so much of it has gone since it was told.
const GONE: f32 = 0.25;
/// Less left than this is nothing.
pub const NONE_LEFT: f32 = 0.03;

/// What the card was told.
pub struct Tracked {
    each: Vec<Told>,
    squares: Vec<[u32; NAMED]>,
    /// Where each square puts the next once it is full.
    next: Vec<u8>,
    /// Where the eye was as all were told, on the chart, m. None: nothing is told yet.
    round: Option<[f64; 2]>,
    /// Whether their world was told as one with no air.
    airless: bool,
}
impl Default for Tracked {
    fn default() -> Tracked {
        Tracked { each: Vec::with_capacity(ROOM), squares: vec![[0; NAMED]; ACROSS * ACROSS], next: vec![0; ACROSS * ACROSS], round: None, airless: false }
    }
}
impl Tracked {
    /// Which squares a print lies in, some of it.
    fn under(m: &Told) -> impl Iterator<Item = usize> + use<> {
        let ends = |c: usize| (((m.at[c] - m.reach) / SQUARE).floor() as i64, ((m.at[c] + m.reach) / SQUARE).floor() as i64);
        let ((x0, x1), (z0, z1)) = (ends(0), ends(1));
        let side = ACROSS as i64;
        (z0..=z1).flat_map(move |z| (x0..=x1).map(move |x| (z.rem_euclid(side) * side + x.rem_euclid(side)) as usize))
    }
    fn four(m: &Told) -> [[f32; 4]; 2] {
        // (Its own chance, by its place: its edges are no other's.)
        let own = (m.at[0] * 12.9898 + m.at[1] * 78.233).sin().abs().fract();
        [[m.at[0] as f32, m.at[1] as f32, m.to[0] as f32, m.to[1] as f32], [f32::from(m.what), m.press, m.left, own as f32]]
    }
    /// Put in its squares. One that is full lets one of its own go, the oldest first.
    fn named(&mut self, m: &Told, name: usize) {
        for s in Tracked::under(m) {
            let k = usize::from(self.next[s]) % NAMED;
            self.squares[s][k] = name as u32 + 1;
            self.next[s] = (k + 1) as u8;
        }
    }
    /// Whether they are all to be told anew, the eye there on the chart, m.
    pub fn lacks(&self, eye: [f64; 2]) -> bool {
        self.round.is_none_or(|r| (eye[0] - r[0]).hypot(eye[1] - r[1]) > AWAY)
    }
    /// To be told anew, all of them: another world's, another chart's.
    pub fn forget(&mut self) {
        self.round = None;
    }
    /// All of them told anew round the eye, the latest first (those past the room left out). `airless`: whether their world has no air.
    pub fn anew(&mut self, queue: &crate::writes::Queue, data: &Data, eye: [f64; 2], airless: bool, all: impl Iterator<Item = Told>) {
        let mut all = all.peekable();
        if all.peek().is_none() && self.none(airless) {
            self.round = Some(eye);
            return;
        }
        let list = self.listed(airless, all);
        (self.round, self.airless) = (Some(eye), airless);
        if let Some(b) = data.buffers.get(LIST) {
            queue.put(b, 0, bytemuck::cast_slice(&list));
        }
    }
    /// Whether the card was told there are none, on a world like that: a whole list told each 16 m flown, a megabyte, else, to say so again.
    fn none(&self, airless: bool) -> bool {
        self.round.is_some() && self.each.is_empty() && self.airless == airless
    }
    fn listed(&mut self, airless: bool, all: impl Iterator<Item = Told>) -> Vec<[u32; 4]> {
        self.each.clear();
        self.squares.fill([0; NAMED]);
        self.next.fill(0);
        // (Half of the room is left for those to come.)
        let mut lately: Vec<Told> = all.take(ROOM / 2).collect();
        lately.reverse();
        let mut list = vec![[0u32; 4]; EACH_AT + 2 * lately.len()];
        for (name, m) in lately.iter().enumerate() {
            self.named(m, name);
            list[EACH_AT + 2 * name..][..2].copy_from_slice(&Tracked::four(m).map(|f| f.map(f32::to_bits)));
        }
        self.each.append(&mut lately);
        list[0][0] = u32::from(airless);
        list[SQUARES_AT..EACH_AT].copy_from_slice(bytemuck::cast_slice(&self.squares));
        list
    }
    /// One more told. False: there is no room left, and all are to be told anew.
    pub fn one(&mut self, queue: &crate::writes::Queue, data: &Data, m: &Told) -> bool {
        if self.each.len() == ROOM {
            return false;
        }
        let Some(b) = data.buffers.get(LIST) else { return true };
        let write = |at: usize, what: &[u8]| queue.put(b, 16 * at as u64, what);
        write(EACH_AT + 2 * self.each.len(), bytemuck::bytes_of(&Tracked::four(m)));
        self.named(m, self.each.len());
        self.each.push(*m);
        for s in Tracked::under(m) {
            write(SQUARES_AT + s * NAMED / 4, bytemuck::bytes_of(&self.squares[s]));
        }
        true
    }
    /// The one within `reach` m of the eye that has lost the most since it was told, if that is a quarter, told as it is now (`left`). Which.
    fn faded(&mut self, eye: [f64; 2], reach: f64, left: impl Fn(&Told) -> f32) -> Option<usize> {
        let near = |m: &Told| (m.at[0] - eye[0]).hypot(m.at[1] - eye[1]) < reach;
        // (One all but gone before any other.)
        let lost = |m: &Told| match left(m) {
            now if now < NONE_LEFT => (m.left > 0.0).then_some(1.0 + m.left),
            now => Some(m.left - now).filter(|l| *l >= GONE),
        };
        let (k, _) = self.each.iter().enumerate().filter(|(_, m)| near(m)).filter_map(|(k, m)| Some((k, lost(m)?))).max_by(|a, b| a.1.total_cmp(&b.1))?;
        self.each[k].left = Some(left(&self.each[k])).filter(|l| *l >= NONE_LEFT).unwrap_or(0.0);
        Some(k)
    }
}

impl crate::scene::Scene {
    /// Whether all the prints near the eye are to be told anew (`tracks_told`), the eye there on the chart, m.
    pub fn tracks_lack(&self, eye: [f64; 2]) -> bool {
        self.tracked.lacks(eye)
    }
    pub fn tracks_forgotten(&mut self) {
        self.tracked.forget();
    }
    /// The prints within `REACH` of the eye, the latest first.
    pub fn tracks_told(&mut self, queue: &crate::writes::Queue, eye: [f64; 2], airless: bool, all: impl Iterator<Item = Told>) {
        self.tracked.anew(queue, &self.data, eye, airless, all);
    }
    /// One more, and the ground there painted again.
    pub fn track_left(&mut self, queue: &crate::writes::Queue, m: &Told) {
        if !self.tracked.one(queue, &self.data, m) {
            self.tracked.forget();
        }
        self.ground_again(m.at, m.reach);
    }
    /// One of those within `reach` m of the eye that has faded since it was told, told as it is now (`left`: how much of it is), the ground there painted again: to be
    /// asked once a second. Whether there was one.
    pub fn tracks_fade(&mut self, queue: &crate::writes::Queue, eye: [f64; 2], reach: f64, left: impl Fn(&Told) -> f32) -> bool {
        let Some(k) = self.tracked.faded(eye, reach, left) else { return false };
        let m = self.tracked.each[k];
        if let Some(b) = self.data.buffers.get(LIST) {
            queue.put(b, 16 * (EACH_AT + 2 * k) as u64, bytemuck::bytes_of(&Tracked::four(&m)));
        }
        self.ground_again(m.at, m.reach);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(v: f64) -> usize {
        (v / SQUARE).floor().rem_euclid(ACROSS as f64) as usize
    }
    fn boot(x: f64, z: f64) -> Told {
        Told { at: [x, z], to: [0.0, 1.0], what: 0, press: 1.0, left: 0.5, reach: 0.44, kept: (0.0, 1.0) }
    }

    /// Every square a print lies in names it, on either side of a square's edge and of the chart's middle; none other does.
    #[test]
    fn a_print_is_named_by_each_square_it_lies_in() {
        for (x, z, many) in [(1.0, 1.0, 1), (2.1, 1.0, 2), (0.0, 0.0, 4), (-2.0, -5.0, 2), (255.9, 3.0, 2)] {
            let mut m = Tracked::default();
            let list = m.listed(true, [boot(x, z)].into_iter());
            let named = m.squares.iter().filter(|s| s[0] == 1).count();
            assert_eq!(named, many, "at {x}, {z}");
            assert_eq!(m.squares[square(z) * ACROSS + square(x)][0], 1);
            assert_eq!(list[EACH_AT].map(f32::from_bits), [x as f32, z as f32, 0.0, 1.0]);
            assert_eq!((list[0][0], f32::from_bits(list[EACH_AT + 1][2])), (1, 0.5));
        }
    }

    /// A square trodden over and over names the latest; no more are told than there is room for; the shader's own numbers are these.
    #[test]
    fn a_square_keeps_the_latest() {
        let mut m = Tracked::default();
        for k in 0..40 {
            m.named(&boot(1.0, 1.0), k);
        }
        let mut has = m.squares[square(1.0) * ACROSS + square(1.0)];
        has.sort_unstable();
        assert_eq!(has.to_vec(), (25..=40).collect::<Vec<u32>>());
        // (Told all at once, the latest first: the same are kept.)
        let list = m.listed(false, (0..9000).map(|k| boot(1.0 + f64::from(k) * 1e-6, 1.0)));
        assert_eq!((m.each.len(), list.len()), (ROOM / 2, EACH_AT + ROOM));
        let latest = m.squares[square(1.0) * ACROSS + square(1.0)].iter().map(|n| f32::from_bits(list[EACH_AT + 2 * (*n as usize - 1)][0]));
        assert!(latest.fold(0.0, f32::max) < 1.00002);
        let text = include_str!("../shaders/ground/tracked.wgsl");
        assert!(text.contains(&format!("SQUARES_AT_: u32 = {SQUARES_AT}u")) && text.contains(&format!("EACH_AT_: u32 = {EACH_AT}u")));
    }

    /// Those near that have lost a quarter are told again, the most faded first, one at a time; one all but gone is told gone, once.
    #[test]
    fn the_faded_are_told_again() {
        let mut m = Tracked::default();
        m.listed(false, [(0.0, 1.0), (1.0, 0.9), (2.0, 0.2), (3.0, 0.1), (40.0, 0.1)].into_iter().map(|(x, l)| Told { left: 1.0, kept: (0.0, l), ..boot(x, 0.0) }));
        let mut told = Vec::new();
        while let Some(k) = m.faded([0.0, 0.0], 16.0, |m| m.kept.1) {
            told.push((m.each[k].at[0], m.each[k].left));
            assert!(told.len() < 9, "{told:?}");
        }
        assert_eq!(told, [(3.0, 0.1), (2.0, 0.2)]);
        assert_eq!(m.faded([0.0, 0.0], 16.0, |m| m.kept.1 * 0.1).map(|k| m.each[k].left), Some(0.0));
    }

    /// None told, and none to tell: said once a world, and again where one has air and the other not.
    #[test]
    fn none_is_told_once() {
        let mut m = Tracked::default();
        assert!(!m.none(false), "nothing told yet");
        m.round = Some([0.0; 2]);
        assert!(m.none(false) && !m.none(true));
        m.listed(false, [boot(1.0, 1.0)].into_iter());
        assert!(!m.none(false), "one to take away");
        m.listed(false, [].into_iter());
        m.forget();
        assert!(!m.none(false), "another card's, another world's");
    }

    /// Each of the ground's looks says how it takes a print; those of stone and of ice take none, all others some, none deeper than a decimetre.
    #[test]
    fn stone_and_ice_take_none() {
        let text = include_str!("../shaders/ground/tracked.wgsl");
        let from = text.find("const TAKES_").expect("its cards");
        let cards = &text[from..from + text[from..].find(");\n").expect("their end")];
        let cards = &cards[cards.find("28>(").expect("the first")..];
        let deep: Vec<f64> = cards.split("vec4f(").skip(1).map(|c| c.split([',', ')']).next().and_then(|v| v.trim().parse().ok()).expect("a depth")).collect();
        assert_eq!(deep.len(), 28);
        let none: Vec<usize> = (0..28).filter(|k| deep[*k] == 0.0).collect();
        assert_eq!(none, [3, 4, 8, 11, 12, 13, 18, 19, 20, 21], "rock, scree, gravel, the ices");
        assert!(deep.iter().all(|d| *d < 0.1));
    }
}
