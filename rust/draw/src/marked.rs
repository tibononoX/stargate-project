//! What crossed the ground near the eye (`sim::marks`), told to what paints it (draw/shaders/ground/marked.wgsl, which says how the list lies): each mark by its
//! place on the chart, found by the square of it one paints. Written where a mark comes, never each frame; painted into the rings again there (`Rings::again`).
use crate::data::Data;

/// The list, as the shaders name it.
pub const LIST: &str = "marks_";
/// How wide a square of the chart is, m; how many each way, wrapped round; how many marks one names.
const SQUARE: f64 = 2.0;
const ACROSS: usize = 128;
const NAMED: usize = 16;
/// How many are told, boots' and slides'; how many broad ones, found wherever they are.
pub const ROOM: usize = 4096;
pub const BROAD: usize = 24;
/// Where each part begins, in fours of numbers.
const SQUARES_AT: usize = 1 + 2 * BROAD;
const EACH_AT: usize = SQUARES_AT + ACROSS * ACROSS * NAMED / 4;
pub const BYTES: usize = 16 * (EACH_AT + 2 * ROOM);
/// As far round the eye as all of them are surely told, m.
pub const REACH: f64 = 0.5 * SQUARE * ACROSS as f64 - AWAY;
/// How far the eye goes before they are told anew round it, m.
pub const AWAY: f64 = 16.0;

/// A mark on the chart: its middle, m; the way its front points, one long; what it is (`sim::marks::What`); how hard pressed; when, s; how far it reaches, m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Told {
    pub at: [f64; 2],
    pub to: [f64; 2],
    pub what: u8,
    pub press: f32,
    pub left: f64,
    pub reach: f64,
    /// Found wherever it is, not by its square.
    pub broad: bool,
}

/// What the card was told.
pub struct Marked {
    /// Its times are told from then, s.
    from: f64,
    broad: usize,
    each: usize,
    squares: Vec<[u32; NAMED]>,
    /// Where each square puts the next once it is full.
    next: Vec<u8>,
}
impl Default for Marked {
    fn default() -> Marked {
        Marked { from: 0.0, broad: 0, each: 0, squares: vec![[0; NAMED]; ACROSS * ACROSS], next: vec![0; ACROSS * ACROSS] }
    }
}
fn square(v: f64) -> usize {
    (v / SQUARE).floor().rem_euclid(ACROSS as f64) as usize
}
impl Marked {
    /// Which squares a mark lies in, some of it.
    fn under(m: &Told) -> impl Iterator<Item = usize> + use<> {
        let ends = |c: usize| (((m.at[c] - m.reach) / SQUARE).floor() as i64, ((m.at[c] + m.reach) / SQUARE).floor() as i64);
        let ((x0, x1), (z0, z1)) = (ends(0), ends(1));
        let side = ACROSS as i64;
        (z0..=z1).flat_map(move |z| (x0..=x1).map(move |x| (z.rem_euclid(side) * side + x.rem_euclid(side)) as usize))
    }
    fn four(&self, m: &Told) -> [[f32; 4]; 2] {
        // (Its own chance, by its place: its edges are no other's.)
        let own = (m.at[0] * 12.9898 + m.at[1] * 78.233).sin().abs().fract();
        [[m.at[0] as f32, m.at[1] as f32, m.to[0] as f32, m.to[1] as f32], [f32::from(m.what), m.press, (m.left - self.from) as f32, own as f32]]
    }
    fn head(&self, now: f64) -> [u32; 4] {
        [((now - self.from) as f32).to_bits(), self.broad as u32, self.each as u32, 0]
    }
    /// Put in its squares: which. A square that is full lets one of its own go.
    fn named(&mut self, m: &Told, name: usize) {
        for s in Marked::under(m) {
            let k = usize::from(self.next[s]) % NAMED;
            self.squares[s][k] = name as u32 + 1;
            self.next[s] = (k + 1) as u8;
        }
    }
    /// All of them told anew, the latest first (those past the room left out), at such a moment, s.
    pub fn anew(&mut self, queue: &wgpu::Queue, data: &Data, now: f64, all: impl Iterator<Item = Told>) {
        let list = self.listed(now, all);
        if let Some(b) = data.buffers.get(LIST) {
            queue.write_buffer(b, 0, bytemuck::cast_slice(&list));
        }
    }
    fn listed(&mut self, now: f64, all: impl Iterator<Item = Told>) -> Vec<[u32; 4]> {
        *self = Marked { from: now, ..Marked::default() };
        let mut list = vec![[0u32; 4]; EACH_AT + 2 * ROOM];
        for m in all {
            let at = if m.broad {
                if self.broad == BROAD {
                    continue;
                }
                self.broad += 1;
                1 + 2 * (self.broad - 1)
            } else {
                // (Half of the room is left for those to come; the latest first, so a full square has its latest already.)
                if self.each == ROOM / 2 {
                    continue;
                }
                let name = self.each;
                self.each += 1;
                for s in Marked::under(&m) {
                    if let Some(k) = self.squares[s].iter().position(|n| *n == 0) {
                        self.squares[s][k] = name as u32 + 1;
                        self.next[s] = (k + 1) as u8;
                    }
                }
                EACH_AT + 2 * name
            };
            let four = self.four(&m).map(|f| f.map(f32::to_bits));
            list[at..at + 2].copy_from_slice(&four);
        }
        list[0] = self.head(now);
        list[SQUARES_AT..EACH_AT].copy_from_slice(bytemuck::cast_slice(&self.squares));
        list
    }
    /// One more told. False: there is no room left, and all are to be told anew.
    pub fn one(&mut self, queue: &wgpu::Queue, data: &Data, now: f64, m: &Told) -> bool {
        if (m.broad && self.broad == BROAD) || (!m.broad && self.each == ROOM) {
            return false;
        }
        let Some(b) = data.buffers.get(LIST) else { return true };
        let write = |at: usize, what: &[u8]| queue.write_buffer(b, 16 * at as u64, what);
        let four = self.four(m);
        if m.broad {
            write(1 + 2 * self.broad, bytemuck::bytes_of(&four));
            self.broad += 1;
        } else {
            let name = self.each;
            self.each += 1;
            write(EACH_AT + 2 * name, bytemuck::bytes_of(&four));
            self.named(m, name);
            for s in Marked::under(m) {
                write(SQUARES_AT + s * NAMED / 4, bytemuck::bytes_of(&self.squares[s]));
            }
        }
        write(0, bytemuck::bytes_of(&self.head(now)));
        true
    }
    /// What time it is, for how old each is as it is painted.
    pub fn now(&self, queue: &wgpu::Queue, data: &Data, now: f64) {
        if let Some(b) = data.buffers.get(LIST) {
            queue.write_buffer(b, 0, bytemuck::bytes_of(&self.head(now)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boot(x: f64, z: f64, left: f64) -> Told {
        Told { at: [x, z], to: [0.0, 1.0], what: 0, press: 1.0, left, reach: 0.24, broad: false }
    }

    /// Every square a mark lies in names it, on either side of a square's edge and of the chart's middle; none other does.
    #[test]
    fn a_mark_is_named_by_each_square_it_lies_in() {
        for (x, z, many) in [(1.0, 1.0, 1), (2.1, 1.0, 2), (0.0, 0.0, 4), (-2.0, -5.0, 2), (255.9, 3.0, 2)] {
            let mut m = Marked::default();
            let list = m.listed(10.0, [boot(x, z, 4.0)].into_iter());
            let named = m.squares.iter().filter(|s| s[0] == 1).count();
            assert_eq!(named, many, "at {x}, {z}");
            assert_eq!(m.squares[square(z) * ACROSS + square(x)][0], 1);
            assert_eq!(list[EACH_AT].map(f32::from_bits), [x as f32, z as f32, 0.0, 1.0]);
            assert_eq!(f32::from_bits(list[EACH_AT + 1][2]), -6.0, "left six seconds before");
            assert_eq!(list.len() * 16, BYTES);
        }
    }

    /// A square trodden over and over names the latest; no more are told than there is room for; the shader's own numbers are these.
    #[test]
    fn a_square_keeps_the_latest() {
        let mut m = Marked::default();
        for k in 0..40 {
            m.named(&boot(1.0, 1.0, 0.0), k);
        }
        let mut has = m.squares[square(1.0) * ACROSS + square(1.0)];
        has.sort_unstable();
        assert_eq!(has.to_vec(), (25..=40).collect::<Vec<u32>>());
        m.listed(0.0, (0..9000).map(|k| boot(f64::from(k) * 0.02, 1.0, 0.0)));
        assert_eq!(m.each, ROOM / 2);
        let text = include_str!("../shaders/ground/marked.wgsl");
        assert!(text.contains(&format!("BROAD_: u32 = {BROAD}u")) && text.contains(&format!("SQUARES_AT_: u32 = {SQUARES_AT}u")) && text.contains(&format!("EACH_AT_: u32 = {EACH_AT}u")));
    }
}
