use glam::{DQuat, DVec2, DVec3, IVec2};

use crate::sums;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    System(u32),
    Body(u32),
    /// A body's ground, which turns with it.
    Turning(u32),
    Ship(u32),
    Room(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FrameId(u16);

/// A place, m, in the frame it is told in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pos {
    pub frame: FrameId,
    pub p: DVec3,
}

/// A thing's place and turn, and how both change, in its frame: m/s, rad/s.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    pub pos: Pos,
    pub v: DVec3,
    pub q: DQuat,
    pub w: DVec3,
}

/// A frame in the one that carries it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Carried {
    pub p: DVec3,
    pub q: DQuat,
    pub v: DVec3,
    pub w: DVec3,
}
impl Carried {
    pub const STILL: Carried = Carried { p: DVec3::ZERO, q: DQuat::IDENTITY, v: DVec3::ZERO, w: DVec3::ZERO };
}

/// How a frame goes with time, s.
#[derive(Clone, Copy, Debug)]
pub enum Way {
    /// As it was last told: a ship, a room, a body whose orbit its own rule works out.
    Told(Carried),
    /// Turning about its middle, so many radians a second from so far round.
    Turns { p: DVec3, axis: DVec3, from: f64, rate: f64 },
}

struct Frame {
    kind: Kind,
    by: Option<FrameId>,
    deep: u16,
    way: Way,
    now: Carried,
}

/// The frames' tree, at one moment.
pub struct Frames {
    list: Vec<Frame>,
    time: f64,
}

/// A turn about an axis, by our own sums.
pub fn turn(axis: DVec3, by: f64) -> DQuat {
    let (s, c) = sums::sin_cos(0.5 * by);
    let a = axis * s;
    DQuat::from_xyzw(a.x, a.y, a.z, c)
}

impl Way {
    fn at(&self, time: f64) -> Carried {
        match *self {
            Way::Told(c) => c,
            Way::Turns { p, axis, from, rate } => Carried { p, q: turn(axis, from + rate * time), v: DVec3::ZERO, w: axis * rate },
        }
    }
}

impl Carried {
    fn out_of(&self, m: Motion, frame: FrameId) -> Motion {
        let arm = self.q * m.pos.p;
        Motion { pos: Pos { frame, p: self.p + arm }, v: self.v + self.w.cross(arm) + self.q * m.v, q: self.q * m.q, w: self.w + self.q * m.w }
    }
    fn within(&self, m: Motion, frame: FrameId) -> Motion {
        let (back, arm) = (self.q.conjugate(), m.pos.p - self.p);
        Motion { pos: Pos { frame, p: back * arm }, v: back * (m.v - self.v - self.w.cross(arm)), q: back * m.q, w: back * (m.w - self.w) }
    }
}

impl Frames {
    pub fn new(kind: Kind) -> (Frames, FrameId) {
        let root = Frame { kind, by: None, deep: 0, way: Way::Told(Carried::STILL), now: Carried::STILL };
        (Frames { list: vec![root], time: 0.0 }, FrameId(0))
    }
    pub fn add(&mut self, kind: Kind, by: FrameId, way: Way) -> FrameId {
        let id = FrameId(self.list.len() as u16);
        let deep = self.list[usize::from(by.0)].deep + 1;
        self.list.push(Frame { kind, by: Some(by), deep, way, now: way.at(self.time) });
        id
    }
    pub fn kind(&self, f: FrameId) -> Kind {
        self.list[usize::from(f.0)].kind
    }
    pub fn now(&self, f: FrameId) -> Carried {
        self.list[usize::from(f.0)].now
    }
    pub fn tell(&mut self, f: FrameId, way: Way) {
        let f = &mut self.list[usize::from(f.0)];
        f.way = way;
        f.now = way.at(self.time);
    }
    pub fn set_time(&mut self, time: f64) {
        self.time = time;
        for f in &mut self.list {
            f.now = f.way.at(time);
        }
    }

    fn shared(&self, mut a: FrameId, mut b: FrameId) -> FrameId {
        let of = |f: FrameId| &self.list[usize::from(f.0)];
        while a != b {
            let up = if of(a).deep >= of(b).deep { &mut a } else { &mut b };
            *up = of(*up).by.unwrap_or(FrameId(0));
        }
        a
    }

    /// The same thing as another frame has it: the one way from one to another.
    pub fn to(&self, m: Motion, frame: FrameId) -> Motion {
        let meet = self.shared(m.pos.frame, frame);
        let mut m = m;
        while m.pos.frame != meet {
            let f = &self.list[usize::from(m.pos.frame.0)];
            m = f.now.out_of(m, f.by.unwrap_or(meet));
        }
        self.down(m, meet, frame)
    }
    fn down(&self, m: Motion, from: FrameId, to: FrameId) -> Motion {
        if from == to {
            return m;
        }
        let f = &self.list[usize::from(to.0)];
        f.now.within(self.down(m, from, f.by.unwrap_or(from)), to)
    }
    pub fn place(&self, p: Pos, frame: FrameId) -> DVec3 {
        self.to(Motion { pos: p, v: DVec3::ZERO, q: DQuat::IDENTITY, w: DVec3::ZERO }, frame).pos.p
    }
}

/// A place on a ball, by the cube round it: its face, its cell there, and what is left, from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    pub face: u8,
    pub cell: IVec2,
    pub within: DVec2,
}

/// The cube's faces as the cards lay them out: +x, -x, +y, -y, +z, -z. Not brought onto the ball.
pub fn face_point(face: u8, at: DVec2) -> DVec3 {
    let (a, b) = (2.0 * at.x - 1.0, 2.0 * at.y - 1.0);
    match face {
        0 => DVec3::new(1.0, -b, -a),
        1 => DVec3::new(-1.0, -b, a),
        2 => DVec3::new(a, 1.0, b),
        3 => DVec3::new(a, -1.0, -b),
        4 => DVec3::new(a, -b, 1.0),
        _ => DVec3::new(-a, -b, -1.0),
    }
}
pub fn face_of(d: DVec3) -> (u8, DVec2) {
    let a = d.abs();
    let (face, s, t, m) = if a.x >= a.y && a.x >= a.z {
        if d.x > 0.0 { (0, -d.z, -d.y, a.x) } else { (1, d.z, -d.y, a.x) }
    } else if a.y >= a.z {
        if d.y > 0.0 { (2, d.x, d.z, a.y) } else { (3, d.x, -d.z, a.y) }
    } else if d.z > 0.0 {
        (4, d.x, -d.y, a.z)
    } else {
        (5, -d.x, -d.y, a.z)
    };
    (face, DVec2::new((s / m + 1.0) / 2.0, (t / m + 1.0) / 2.0))
}

impl Ground {
    /// Where a way from the middle meets the ground, a face cut in so many cells a side.
    pub fn of(way: DVec3, cells: i32) -> Ground {
        let (face, at) = face_of(way);
        let at = at * f64::from(cells);
        let cell = at.floor().clamp(DVec2::ZERO, DVec2::splat(f64::from(cells - 1)));
        Ground { face, cell: cell.as_ivec2(), within: at - cell }
    }
    pub fn way(&self, cells: i32) -> DVec3 {
        face_point(self.face, (self.cell.as_dvec2() + self.within) / f64::from(cells)).normalize()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> (Frames, [FrameId; 4]) {
        let (mut f, system) = Frames::new(Kind::System(3000));
        let body = f.add(Kind::Body(3), system, Way::Told(Carried { p: DVec3::new(1.5e11, 2e10, -3e10), v: DVec3::new(0.0, 3e4, 0.0), ..Carried::STILL }));
        let ground = f.add(Kind::Turning(3), body, Way::Turns { p: DVec3::ZERO, axis: DVec3::new(0.0, 0.6, 0.8), from: 0.3, rate: 7.3e-5 });
        let ship = f.add(
            Kind::Ship(0),
            ground,
            Way::Told(Carried { p: DVec3::new(0.0, 6.4e6, 10.0), q: turn(DVec3::X, 0.4), v: DVec3::new(100.0, 0.0, 0.0), w: DVec3::new(0.0, 0.1, 0.0) }),
        );
        f.set_time(12_345.6);
        (f, [system, body, ground, ship])
    }

    #[test]
    fn there_and_back_is_where_one_was() {
        let (f, [system, _, ground, ship]) = world();
        let m = Motion { pos: Pos { frame: ship, p: DVec3::new(1.0, 2.0, 3.0) }, v: DVec3::new(0.5, 0.0, -1.0), q: turn(DVec3::Y, 1.0), w: DVec3::X };
        let near = |a: Motion, b: Motion, by: f64| {
            a.pos.frame == b.pos.frame && a.pos.p.distance(b.pos.p) < by && a.v.distance(b.v) < by && a.q.angle_between(b.q) < 1e-7 && a.w.distance(b.w) < 1e-12
        };
        assert!(near(f.to(f.to(m, ground), ship), m, 1e-8));
        assert!(near(f.to(f.to(m, system), ship), m, 1e-4), "a star's distance off, still a tenth of a millimetre");
    }

    #[test]
    fn what_stands_on_the_ground_goes_with_it() {
        let (mut f, [_, body, ground, _]) = world();
        let stood = Motion { pos: Pos { frame: ground, p: DVec3::new(6.4e6, 0.0, 0.0) }, v: DVec3::ZERO, q: DQuat::IDENTITY, w: DVec3::ZERO };
        let (a, t) = (f.to(stood, body), 0.01);
        f.set_time(12_345.6 + t);
        let b = f.to(stood, body);
        assert!(((b.pos.p - a.pos.p) / t).distance(a.v) < 1e-3 && a.v.length() > 100.0);
    }

    #[test]
    fn the_ground_is_held_to_under_a_hundredth_of_a_micron() {
        let (radius, cells) = (6.4e6, 1 << 20);
        for k in 0..1000 {
            let way = DVec3::new(sums::sin(f64::from(k)), sums::cos(f64::from(3 * k)), sums::sin(f64::from(7 * k) + 1.0)).normalize();
            let g = Ground::of(way, cells);
            assert!(g.within.min_element() >= 0.0 && g.within.max_element() <= 1.0);
            assert!((g.way(cells) * radius).distance(way * radius) < 1e-8, "{g:?}");
        }
    }
}
