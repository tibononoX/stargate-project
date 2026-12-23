//! What a display's rows say (rust/docs/systems/the-jumpers-hud-displays.md): the orbit's its path's (its highest and lowest, how fast at the lowest,
//! where and when it meets the ground); the system's its bodies, nearest first; the land's its places nearest the jumper.
use core::fmt::Write;

use sim::space::{Body, Which as Key};

use crate::hud_display::{Kind, Row, Shown, To};
use crate::hud_orbit::Path;
use crate::hud_painter::{AMBER, CYAN, PALE, WHITE, height, speed};
use crate::hud_places::{Places, distance};
use crate::hud_space::{From, time};

/// So many rows that can be picked a display, at most.
const PICKS: usize = 6;
/// The land's places within so far (m).
const NEAR: f64 = 2_000_000.0;

/// What there is to say: its path in space, the land's places and the bodies' names, the sky's bodies, the eye.
pub struct Told<'a> {
    pub path: Option<&'a Path>,
    pub places: &'a Places,
    pub bodies: &'a [Body],
    pub from: &'a From<'a>,
    /// The land under it, for THE LAND's own rows (`hud_land.rs`).
    pub land: Option<(&'a crate::hud_land::Facts, &'a crate::hud_land::Now<'a>)>,
}

/// A display's rows this frame, in `rows`.
pub fn rows(rows: &mut Vec<Row>, shown: Shown, t: &Told<'_>) {
    rows.clear();
    match shown {
        Shown::Orbit => orbit(rows, t.path),
        Shown::System => system(rows, t),
        Shown::Land => land(rows, t),
    }
}

fn orbit(rows: &mut Vec<Row>, path: Option<&Path>) {
    let Some(path) = path else {
        let mut r = Row::of(Kind::Said, PALE);
        let _ = write!(r.name, "No path reckoned here");
        rows.push(r);
        return;
    };
    let [ap, pe] = path.apses;
    let mut pair = |label: &'static str, m: f64, colour: [f32; 3]| {
        let mut r = Row::of(Kind::Pair, colour);
        r.label = label;
        let unit = height(m, &mut r.name);
        let _ = r.far.write_str(unit);
        rows.push(r);
    };
    pair("AP", ap, CYAN);
    // (Its lowest under the ground is a warning only where it comes there: not as it leaves for good, its lowest behind it.)
    let under = pe < 0.0 && path.meets.is_some();
    pair("PE", pe, if under { AMBER } else { CYAN });
    if ap.is_infinite() {
        let mut r = Row::of(Kind::Said, PALE);
        let _ = write!(r.name, "it leaves for good");
        rows.push(r);
    }
    if under {
        let mut r = Row::of(Kind::Said, AMBER);
        let _ = write!(r.name, "under the ground");
        rows.push(r);
    }
    let mut r = Row::of(Kind::Pair, CYAN);
    r.label = "max";
    let unit = speed(path.fastest, &mut r.name);
    let _ = r.far.write_str(unit);
    rows.push(r);
    if let Some(m) = path.meets {
        let mut r = Row::of(Kind::Pick, AMBER);
        let _ = write!(r.name, "Meets the ground");
        let _ = write!(r.far, "in ");
        time(m.after, &mut r.far);
        r.to = Some(To::At(m.at));
        rows.push(r);
    }
}

/// The system's bodies (its moons, its planets, its giant), nearest first.
fn system(rows: &mut Vec<Row>, t: &Told<'_>) {
    let mut near = [(f64::INFINITY, 0usize); 32];
    let mut count = 0;
    for (i, b) in t.bodies.iter().enumerate() {
        let shown = matches!(b.key, Key::Moon(_) | Key::Planet(_) | Key::Giant | Key::GiantMoon(_) | Key::PlanetMoon(..));
        if shown && count < near.len() {
            near[count] = ((length(t.from.way(b.at)) - b.radius).max(0.0), i);
            count += 1;
        }
    }
    let near = &mut near[..count];
    near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    for &(far, i) in near.iter().take(PICKS) {
        let b = &t.bodies[i];
        let mut r = Row::of(Kind::Pick, CYAN);
        let _ = r.name.write_str(b.id.map_or("", |id| t.places.name_of(id)));
        distance(far, &mut r.far);
        r.to = b.id.map(To::Body);
        rows.push(r);
    }
    if rows.is_empty() {
        let mut r = Row::of(Kind::Said, PALE);
        let _ = write!(r.name, "No body near");
        rows.push(r);
    }
}

/// The land's own rows, then its places nearest the jumper, within 2,000 km: what each is and its fact, how far.
fn land(rows: &mut Vec<Row>, t: &Told<'_>) {
    // (With the land's own rows, one place, not a river's mouth: the river nearest is said with them.)
    let own = t.land.is_some();
    if let Some((facts, now)) = t.land {
        crate::hud_land::rows(rows, facts, now);
        // (How far to each place they pick.)
        for r in rows.iter_mut() {
            if let Some(To::At(at)) = r.to {
                distance(length(t.from.way(at)), &mut r.far);
            }
        }
    }
    let r0 = t.from.radius;
    let mut near = [(f64::INFINITY, 0usize); PICKS / 3];
    let near = &mut near[..if own { 1 } else { PICKS / 3 }];
    for (k, q) in t.places.list.iter().enumerate().filter(|(_, q)| !own || q.what != "River mouth") {
        let far = length(t.from.way(scale(q.way, r0 + q.high)));
        if far < NEAR
            && let Some(worst) = near.iter_mut().max_by(|a, b| a.0.total_cmp(&b.0)).filter(|w| w.0 > far)
        {
            *worst = (far, k);
        }
    }
    near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    for &(far, k) in near.iter().filter(|n| n.0.is_finite()) {
        let q = &t.places.list[k];
        let mut r = Row::of(Kind::Pick, CYAN);
        let _ = r.name.write_str(q.what);
        r.fact = q.fact;
        distance(far, &mut r.far);
        r.to = Some(To::At(scale(q.way, r0 + q.high)));
        rows.push(r);
    }
    if rows.is_empty() {
        let mut r = Row::of(Kind::Said, WHITE);
        let _ = write!(r.name, "No place within 2,000 km");
        rows.push(r);
    }
}

fn length(a: [f64; 3]) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
fn scale(a: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud_orbit::Point;

    /// The orbit's rows warn that its lowest is under the ground where its path meets the ground, not as it leaves for good.
    #[test]
    fn it_warns_of_the_ground_only_where_it_comes_to_it() {
        let warned = |path: &Path| {
            let mut rows = Vec::new();
            orbit(&mut rows, Some(path));
            (rows.iter().any(|r| r.name.as_str() == "under the ground"), rows.iter().any(|r| r.colour == AMBER))
        };
        let falls = Path { apses: [111_700.0, -4.0e6], meets: Some(Point { after: 105.0, ..Point::default() }), ..Path::default() };
        let leaves = Path { apses: [f64::INFINITY, -4.0e6], ..Path::default() };
        let stays = Path { apses: [500_000.0, 200_000.0], ..Path::default() };
        assert_eq!([warned(&falls), warned(&leaves), warned(&stays)], [(true, true), (false, false), (false, false)]);
    }
}
