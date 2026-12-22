//! The Planet Viewer's planet drawn in the View (docs/ascended-editor-plan/05-the-planet-viewer.md): its step's picture flat, its longitudes across
//! and scrolled round by the mouse held, or over a globe turned by it, nearer by the wheel; what is under the pointer, found back from where it is drawn.
use egui::epaint::Vertex;
use egui::{Color32, Mesh, Pos2, Rect, TextureId, pos2, vec2};
use world::map::ways::V3;
use world::other_world::{lat_lon_on_planet, way_on_planet};

/// How it is looked at: flat or a globe; the middle looked at (latitude, longitude, degrees: on a flat map its longitude alone); how near (1: whole).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub globe: bool,
    pub middle: [f64; 2],
    pub near: f64,
}
/// How near it may be drawn; the globe's rows and columns of corners.
pub const NEAR: [f64; 2] = [1.0, 8.0];
const ROWS: usize = 64;
const COLS: usize = 128;

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn unit(a: V3) -> V3 {
    let l = dot(a, a).sqrt().max(1e-12);
    a.map(|v| v / l)
}

/// A way's latitude and longitude, degrees.
pub fn degrees(seed: u32, w: V3) -> [f64; 2] {
    lat_lon_on_planet(seed, w).map(f64::to_degrees)
}

/// The flat map's rectangle in `r`: twice as wide as high, as large as fits, times how near.
pub fn flat(r: Rect, near: f64) -> Rect {
    let high = (r.width() / 2.0).min(r.height()) * near as f32;
    Rect::from_center_size(r.center(), vec2(2.0 * high, high))
}
/// The globe's middle and radius in `r`.
pub fn globe(r: Rect, near: f64) -> (Pos2, f32) {
    (r.center(), 0.46 * r.width().min(r.height()) * near as f32)
}
/// The globe's axes at its middle: towards the eye, east, north.
fn axes(seed: u32, [lat, lon]: [f64; 2]) -> [V3; 3] {
    let lat = lat.clamp(-89.0, 89.0);
    let f = way_on_planet(seed, lat, lon);
    let (a, b) = (way_on_planet(seed, lat, lon + 0.5), way_on_planet(seed, lat, lon - 0.5));
    let e = unit([a[0] - b[0], a[1] - b[1], a[2] - b[2]]);
    let (a, b) = (way_on_planet(seed, lat + 0.5, lon), way_on_planet(seed, lat - 0.5, lon));
    let n = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let (nf, ne) = (dot(n, f), dot(n, e));
    [f, e, unit([n[0] - f[0] * nf - e[0] * ne, n[1] - f[1] * nf - e[1] * ne, n[2] - f[2] * nf - e[2] * ne])]
}

/// Its picture drawn in `r` as it is looked at.
pub fn mesh(texture: TextureId, seed: u32, look: Look, r: Rect) -> Mesh {
    let mut mesh = Mesh::with_texture(texture);
    let white = Color32::WHITE;
    if !look.globe {
        // (Its middle's longitude in the middle: two pieces, split where its longitudes go round.)
        let m = flat(r, look.near);
        let at = ((look.middle[1] + 180.0) / 360.0 + 0.5).rem_euclid(1.0) as f32;
        let split = m.left() + (1.0 - at) * m.width();
        mesh.add_rect_with_uv(Rect::from_min_max(m.min, pos2(split, m.bottom())), Rect::from_min_max(pos2(at, 0.0), pos2(1.0, 1.0)), white);
        mesh.add_rect_with_uv(Rect::from_min_max(pos2(split, m.top()), m.max), Rect::from_min_max(pos2(0.0, 0.0), pos2(at, 1.0)), white);
        return mesh;
    }
    let (c, radius) = globe(r, look.near);
    let [f, e, n] = axes(seed, look.middle);
    let mut near = Vec::with_capacity((ROWS + 1) * (COLS + 1));
    for row in 0..=ROWS {
        for col in 0..=COLS {
            let (v, u) = (row as f64 / ROWS as f64, col as f64 / COLS as f64);
            let w = way_on_planet(seed, 90.0 - 180.0 * v, -180.0 + 360.0 * u);
            let [x, y, z] = [dot(w, e), dot(w, n), dot(w, f)];
            mesh.vertices.push(Vertex { pos: c + vec2(x as f32, -y as f32) * radius, uv: pos2(u as f32, v as f32), color: white });
            near.push(z);
        }
    }
    // (Its far side left out: a square is drawn while its corners are all on the near side, or at its very rim.)
    let k = |row: usize, col: usize| (row * (COLS + 1) + col) as u32;
    for row in 0..ROWS {
        for col in 0..COLS {
            let corners = [k(row, col), k(row, col + 1), k(row + 1, col), k(row + 1, col + 1)];
            if corners.iter().all(|i| near[*i as usize] > -0.02) {
                mesh.add_triangle(corners[0], corners[1], corners[2]);
                mesh.add_triangle(corners[1], corners[3], corners[2]);
            }
        }
    }
    mesh
}

/// Where a way on the planet is drawn, if it is seen.
pub fn drawn_at(seed: u32, look: Look, r: Rect, w: V3) -> Option<Pos2> {
    if look.globe {
        let (c, radius) = globe(r, look.near);
        let [f, e, n] = axes(seed, look.middle);
        return (dot(w, f) > 0.0).then(|| c + vec2(dot(w, e) as f32, -dot(w, n) as f32) * radius);
    }
    let m = flat(r, look.near);
    let [lat, lon] = lat_lon_on_planet(seed, w).map(f64::to_degrees);
    let x = ((lon - look.middle[1]) / 360.0 + 0.5).rem_euclid(1.0) as f32;
    Some(pos2(m.left() + x * m.width(), m.top() + (0.5 - lat / 180.0) as f32 * m.height()))
}

/// The way on the planet under a point, if the planet is drawn there.
pub fn under(seed: u32, look: Look, r: Rect, p: Pos2) -> Option<V3> {
    if look.globe {
        let (c, radius) = globe(r, look.near);
        let (x, y) = (f64::from((p.x - c.x) / radius), f64::from(-(p.y - c.y) / radius));
        let z2 = 1.0 - x * x - y * y;
        if z2 < 0.0 {
            return None;
        }
        let [f, e, n] = axes(seed, look.middle);
        let z = z2.sqrt();
        return Some(std::array::from_fn(|k| x * e[k] + y * n[k] + z * f[k]));
    }
    let m = flat(r, look.near);
    if !m.contains(p) {
        return None;
    }
    let lon = look.middle[1] + 360.0 * (f64::from((p.x - m.left()) / m.width()) - 0.5);
    let lat = 90.0 - 180.0 * f64::from((p.y - m.top()) / m.height());
    Some(way_on_planet(seed, lat, lon))
}

/// The middle moved by the mouse held, `by` pixels, the planet following it: on a globe as its surface, on a flat map its longitudes alone.
pub fn turned(look: Look, r: Rect, by: egui::Vec2) -> [f64; 2] {
    let [lat, lon] = look.middle;
    let wrap = |l: f64| (l + 180.0).rem_euclid(360.0) - 180.0;
    if look.globe {
        let (_, radius) = globe(r, look.near);
        let (dx, dy) = (f64::from(by.x / radius).to_degrees(), f64::from(by.y / radius).to_degrees());
        return [(lat + dy).clamp(-85.0, 85.0), wrap(lon - dx)];
    }
    [lat, wrap(lon - 360.0 * f64::from(by.x / flat(r, look.near).width()))]
}
