//! What stands by the gate of a world driven by orders: the gate, its DHD and its keys, the jumper: how to turn to each, where a key is pressed on the
//! view (in what state each is: `round.rs`).
use sim::dhd_use::{Eye, Size, Spot, Using, part_at};
use sim::craft::ALL;
use ui::told::Control;

use super::over::way;
use crate::flown::Flown;

/// The view searched for the DHD's keys at so many places across and down.
const ACROSS: [u32; 2] = [160, 90];

/// What one may go to by the gate, by its name, each its middle on the chart: the gate, its DHD (its dome), the ships one is not in.
pub(super) fn stands(f: &Flown) -> Vec<(&'static str, [f64; 3])> {
    if !f.over.under.chart.at_gate || f.over.place().mapped.facts.which.body != world::other_world::Body::Gate {
        return Vec::new();
    }
    let dhd = forms::dhd::told::place_at(f.gated.as_ref().and_then(|g| g.dhd_high).unwrap_or(0.0));
    let ships = ALL.into_iter().filter(|c| !(f.seated && f.craft() == *c)).filter_map(|c| Some((c.spec().name, f.vessel(c)?.0.flying.ship.at)));
    [("the gate", [0.0, forms::gate::told::centre_for(forms::gate::told::Footing::Buried), 0.0]), ("its DHD", forms::dhd::place::to_world(&dhd, [0.0; 3]))]
        .into_iter()
        .chain(ships)
        .collect()
}
/// How far right and up, degrees, one turns to look at one of them.
pub fn toward(f: &Flown, name: &str) -> Result<[f64; 2], String> {
    if let Some(by) = (f.flies_free() || f.seated && !name.to_lowercase().ends_with("sun")).then(|| super::skies::toward(f, name)).flatten() {
        return Ok(by);
    }
    let all = stands(f);
    let want = name.to_lowercase();
    // (As he is reckoned, on foot aboard: the mouse turns him in it, however it is tilted. Sat in it, his eye is told on the chart, its tilt in it already.)
    let own = |v| if f.seated { v } else { f.walking.own_way(v) };
    if want.ends_with("sun") {
        // (As the land lies, the sky's third way is its other way round.)
        let hour = &f.over.light.hour;
        let [x, y, z] = if want.contains("other") { hour.suns.first().ok_or("no other sun")?.at } else { hour.sun.at };
        let d = own([x, y, -z]);
        let (far, right) = aside([0.0; 2], f.at.yaw, [d[0], d[2]]);
        return Ok([right, d[1].atan2(far).to_degrees() - way(f)[1]]);
    }
    // (Those that stand there; else a part of the jumper, its ramp, a seat.)
    let to = match all.iter().find(|(n, _)| n.to_lowercase().ends_with(&want)) {
        Some((_, to)) => *to,
        None => super::things::middle(f, name)?,
    };
    // (Seen from outside, from the ship: the eye swings round it as it turns.)
    let ship = f.ship.as_ref().filter(|_| f.seated && f.chased.is_some()).map(|p| p.flying.ship.at);
    let [x, y, z] = ship.unwrap_or_else(|| {
        let [x, z] = f.over.under.chart.flat(f.at.up, f.over.radius());
        [x, f.at.y, z]
    });
    let d = own([to[0] - x, to[1] - y, to[2] - z]);
    let eye = super::sat::eye(f);
    let (far, right) = aside([0.0; 2], eye.yaw, [d[0], d[2]]);
    Ok([right, (d[1].atan2(far) + eye.pitch).to_degrees()])
}

/// How far a place of the chart is from another, m, and how much one looking that way (`yaw`) turns right to face it, degrees.
pub(super) fn aside([x, z]: [f64; 2], yaw: f64, to: [f64; 2]) -> (f64, f64) {
    let (dx, dz) = (to[0] - x, to[1] - z);
    let (ahead, right) = (-yaw.sin() * dx - yaw.cos() * dz, yaw.cos() * dx - yaw.sin() * dz);
    (dx.hypot(dz), right.atan2(ahead).to_degrees())
}

/// The DHD's keys and its dome while they can be pressed, each where it is on the view: found as a press is, by what is under a place of it. The one
/// the address lit in the book has next says so: `click "next"`.
pub fn dhd_keys(f: &Flown, [w, h]: [u32; 2]) -> Vec<Control> {
    let Some(g) = f.gated.as_ref().filter(|g| g.hand.using() != Using::No) else { return Vec::new() };
    let (Some(dhd), Some(high)) = (&g.dhd, g.dhd_high) else { return Vec::new() };
    // (By the eye it is drawn from and pressed by, which leans after the mouse: not by where he looks.)
    let at = f.eye_on_foot().unwrap_or(f.at);
    let [x, z] = f.over.under.chart.flat(at.up, f.over.radius());
    let eye = Eye { x, y: at.y, z, pitch: at.pitch, yaw: at.yaw, level: 0.5, roll: at.roll };
    let (size, focal) = (Size { w: f64::from(w), h: f64::from(h) }, f64::from(w) / (2.0 * f64::from(f.wide())));
    let place = forms::dhd::told::place_at(high);
    // (Each part's places found, their middle: the last of the list, the dome.)
    let mut found = vec![(0u32, [0.0f64; 2]); dhd.keys.len() + 1];
    for (i, j) in (0..ACROSS[1]).flat_map(|j| (0..ACROSS[0]).map(move |i| (i, j))) {
        let at = [(f64::from(i) + 0.5) / f64::from(ACROSS[0]) * size.w, (f64::from(j) + 0.5) / f64::from(ACROSS[1]) * size.h];
        let k = match part_at(&eye, focal, size, &place, &dhd.keys, at[0], at[1]) {
            Some(Spot::Key(k)) => k,
            Some(Spot::Dome) => dhd.keys.len(),
            None => continue,
        };
        found[k] = (found[k].0 + 1, [found[k].1[0] + at[0], found[k].1[1] + at[1]]);
    }
    let control = |(k, (many, sum)): (usize, (u32, [f64; 2]))| {
        let at = sum.map(|s| (s / f64::from(many.max(1))) as f32);
        let (name, value) = match dhd.keys.get(k) {
            Some(key) => (format!("DHD {}", key.glyph.letter), format!("{:?}", dhd.look.keys[k]).to_lowercase()),
            None => ("DHD dome".to_string(), format!("{:?}", dhd.look.dome).to_lowercase()),
        };
        let at = (many > 0).then_some([at[0] - 1.0, at[1] - 1.0, 2.0, 2.0]);
        Control { id: u64::MAX - k as u64, what: "key".into(), name, value, row: String::new(), at, clicks: true, dimmed: false }
    };
    found.into_iter().enumerate().map(control).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn what_is_to_the_right_is_said_so() {
        // (Looking north, -z: what stands east, +x, is a quarter turn to the right; turned left a quarter, `yaw` up, it is behind.)
        let (far, right) = super::aside([0.0, 0.0], 0.0, [10.0, 0.0]);
        assert!((far - 10.0).abs() < 1e-9 && (right - 90.0).abs() < 1e-9, "{far} {right}");
        assert!(super::aside([0.0, 0.0], 0.0, [0.0, -5.0]).1.abs() < 1e-9);
        assert!((super::aside([0.0, 0.0], std::f64::consts::FRAC_PI_2, [10.0, 0.0]).1.abs() - 180.0).abs() < 1e-9);
    }
}
