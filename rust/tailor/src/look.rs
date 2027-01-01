//! A quick picture of what is made, with no card: lit by a sun with its shadow and by the sky.
use crate::v::{P, add_k, cross, dot, scale, sub, unit};

pub struct Shown<'a> {
    pub at: &'a [P],
    pub out: &'a [P],
    pub triangles: &'a [[u32; 3]],
    /// Of a triangle and how much of each of its corners: its colour (as the eye sees it) and, if it knows better, which way it looks.
    pub paint: &'a (dyn Fn(usize, [f32; 3], P) -> Seen + Sync),
}
/// Its colour as the eye sees it, which way it looks, how open to the sky it is, how it shines (how much, how sharply).
pub struct Seen {
    pub own: P,
    pub out: P,
    pub open: f32,
    pub shine: [f32; 2],
}
/// Seen from this way round him (0: from ahead), so high; what is in the middle, and how much of it from top to bottom, m.
#[derive(Clone, Copy)]
pub struct From {
    pub turn: f32,
    pub rise: f32,
    pub middle: P,
    pub high: f32,
}
pub const DEEP: f32 = 1e9;
pub struct Plane {
    x: P,
    y: P,
    z: P,
    middle: P,
    each: f32,
    wide: usize,
    high: usize,
}
impl Plane {
    pub fn of(way: P, middle: P, each: f32, wide: usize, high: usize) -> Plane {
        let z = unit(way);
        let x = unit(cross([0.0, 1.0, 0.0], z));
        Plane { x, y: cross(z, x), z, middle, each, wide, high }
    }
    pub fn put(&self, p: P) -> P {
        let d = sub(p, self.middle);
        [dot(d, self.x) / self.each + self.wide as f32 * 0.5, self.high as f32 * 0.5 - dot(d, self.y) / self.each, -dot(d, self.z)]
    }
    /// Every dot a triangle covers, how deep it is there and how much of each corner.
    pub fn cover(&self, p: [P; 3], mut dot_: impl FnMut(usize, f32, [f32; 3])) {
        let q = p.map(|p| self.put(p));
        let all = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[1][1] - q[0][1]) * (q[2][0] - q[0][0]);
        if all.abs() < 1e-9 {
            return;
        }
        let end = |k: usize, most: usize| {
            let lo = q[0][k].min(q[1][k]).min(q[2][k]).max(0.0) as usize;
            let hi = q[0][k].max(q[1][k]).max(q[2][k]).min(most as f32 - 1.0);
            (lo, if hi < 0.0 { 0 } else { hi as usize + 1 })
        };
        let ((x0, x1), (y0, y1)) = (end(0, self.wide), end(1, self.high));
        for y in y0..y1.min(self.high) {
            for x in x0..x1.min(self.wide) {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let e = |a: P, b: P| (b[0] - a[0]) * (fy - a[1]) - (b[1] - a[1]) * (fx - a[0]);
                let by = [e(q[1], q[2]) / all, e(q[2], q[0]) / all, e(q[0], q[1]) / all];
                if by.iter().all(|v| *v >= 0.0) {
                    dot_(y * self.wide + x, by[0] * q[0][2] + by[1] * q[1][2] + by[2] * q[2][2], by);
                }
            }
        }
    }
}
/// The sun's way, over his left shoulder and ahead.
const SUN: P = [0.45, 0.75, 0.62];
pub fn picture(all: &[Shown], from: From, (wide, high): (usize, usize)) -> Vec<u8> {
    let turned = |v: P| {
        let (s, c) = from.turn.sin_cos();
        [v[0] * c + v[2] * s, v[1], v[2] * c - v[0] * s]
    };
    let sun = unit(turned(SUN));
    let light = Plane::of(sun, from.middle, 0.0016, 1500, 1500);
    let mut shade = vec![DEEP; light.wide * light.high];
    for s in all {
        for t in s.triangles {
            light.cover(t.map(|i| s.at[i as usize]), |i, d, _| shade[i] = shade[i].min(d));
        }
    }
    let (w, h) = (wide * 2, high * 2);
    let eye = Plane::of(turned([0.0, from.rise, 1.0]), from.middle, from.high / h as f32, w, h);
    let mut deep = vec![(DEEP, 0u32, 0u32, [0.0f32; 3]); w * h];
    for (k, s) in all.iter().enumerate() {
        for (j, t) in s.triangles.iter().enumerate() {
            eye.cover(t.map(|i| s.at[i as usize]), |i, d, by| {
                if d < deep[i].0 {
                    deep[i] = (d, k as u32, j as u32, by);
                }
            });
        }
    }
    let lit = |(d, k, j, by): (f32, u32, u32, [f32; 3])| {
        if d == DEEP {
            return [0.055, 0.06, 0.07];
        }
        let s = &all[k as usize];
        let t = s.triangles[j as usize];
        let mix3 = |l: &[P]| (0..3).fold([0.0; 3], |v, i| add_k(v, l[t[i] as usize], by[i]));
        let (p, mut n) = (mix3(s.at), unit(mix3(s.out)));
        if dot(n, eye.z) < -0.2 {
            n = scale(n, -1.0);
        }
        let Seen { own, out: n, open: shut, shine } = (s.paint)(j as usize, by, n);
        let q = light.put(add_k(add_k(p, n, 0.004), sun, 0.003));
        let mut open = 0.0;
        for d in 0..9 {
            let (x, y) = (q[0] as i32 + d % 3 - 1, q[1] as i32 + d / 3 - 1);
            let there = if (0..light.wide as i32).contains(&x) && (0..light.high as i32).contains(&y) { shade[y as usize * light.wide + x as usize] } else { DEEP };
            open += if there < q[2] - 0.002 { 0.0 } else { 1.0 / 9.0 };
        }
        let direct = (dot(n, sun).max(0.0) * 0.92 + 0.08 * (0.5 + 0.5 * dot(n, sun))) * open * (0.35 + 0.65 * shut);
        let glint = shine[0] * dot(n, unit(crate::v::add(sun, eye.z))).max(0.0).powf(shine[1]) * open * shut;
        let sky = (0.5 + 0.5 * n[1]) * shut;
        std::array::from_fn(|c| own[c].powf(2.2) * (direct * [2.6, 2.45, 2.2][c] + sky * [0.42, 0.5, 0.62][c] + (0.5 - 0.5 * n[1]) * shut * [0.2, 0.19, 0.16][c]) + glint * 2.0)
    };
    let mut out = Vec::with_capacity(wide * high * 3);
    let rows: Vec<Vec<u8>> = std::thread::scope(|s| {
        let many = 4;
        let parts: Vec<_> = (0..many)
            .map(|m| {
                let (deep, lit) = (&deep, &lit);
                s.spawn(move || {
                    let mut out = Vec::new();
                    for y in high * m / many..high * (m + 1) / many {
                        for x in 0..wide {
                            let c = (0..4).fold([0.0; 3], |v, i| add_k(v, lit(deep[(y * 2 + i / 2) * w + x * 2 + i % 2]), 0.25));
                            out.extend(c.map(|v| (v.min(1.0).powf(1.0 / 2.2) * 255.0) as u8));
                        }
                    }
                    out
                })
            })
            .collect();
        parts.into_iter().map(|p| p.join().expect("a part of the picture")).collect()
    });
    rows.iter().for_each(|r| out.extend(r));
    out
}

/// A picture's file (PNG, not packed): three numbers a dot.
pub fn png(rgb: &[u8], wide: usize) -> Vec<u8> {
    let mut table = [0u32; 256];
    for (i, t) in table.iter_mut().enumerate() {
        *t = (0..8).fold(i as u32, |c, _| if c & 1 == 1 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 });
    }
    let chunk = |out: &mut Vec<u8>, name: &[u8], data: &[u8]| {
        out.extend((data.len() as u32).to_be_bytes());
        let from = out.len();
        out.extend(name);
        out.extend(data);
        let sum = !out[from..].iter().fold(!0u32, |c, b| table[((c ^ u32::from(*b)) & 255) as usize] ^ (c >> 8));
        out.extend(sum.to_be_bytes());
    };
    let mut rows = Vec::new();
    for r in rgb.chunks(wide * 3) {
        rows.push(0);
        rows.extend(r);
    }
    let mut z = vec![0x78, 0x01];
    let last = rows.len().div_ceil(65_535) - 1;
    for (i, b) in rows.chunks(65_535).enumerate() {
        z.push(u8::from(i == last));
        z.extend((b.len() as u16).to_le_bytes());
        z.extend((!(b.len() as u16)).to_le_bytes());
        z.extend(b);
    }
    let (a, b) = rows.iter().fold((1u32, 0u32), |(a, b), v| ((a + u32::from(*v)) % 65_521, (b + (a + u32::from(*v)) % 65_521) % 65_521));
    z.extend(((b << 16) | a).to_be_bytes());
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut head = Vec::new();
    head.extend((wide as u32).to_be_bytes());
    head.extend(((rgb.len() / 3 / wide) as u32).to_be_bytes());
    head.extend([8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &head);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}
