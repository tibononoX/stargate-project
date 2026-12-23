//! What stands by the gate of a world driven by orders: the gate, its DHD and its keys, the jumper: how far each is, how to turn to it, where a key is
//! pressed on the view.
use sim::dhd_use::{Eye, Size, Spot, Using, part_at};
use ui::told::Control;

use super::over::way;
use crate::flown::Flown;

/// The view searched for the DHD's keys at so many places across and down.
const ACROSS: [u32; 2] = [160, 90];

/// Each of them by where one looks, then what the gate does.
pub fn told(f: &Flown) -> String {
    let mut out = String::new();
    for (name, to) in stands(f) {
        let (far, right) = aside(f.over.under.chart.flat(f.at.up, f.over.radius()), f.at.yaw, [to[0], to[2]]);
        out += &format!("\n{name}: {far:.1} m, {right:.0}\u{b0} to the right of where one looks");
    }
    if let Some(d) = f.gated.as_ref().and_then(|g| g.dialled.as_ref()) {
        let gate = d.machine.gate(d.here);
        let phase = gate.as_ref().map_or("Idle".into(), |g| format!("{:?}, {} symbols, {} chevrons lit", g.phase, g.dialed.len(), g.chevrons));
        let leads = d.leads().map_or(String::new(), |l| format!(", to world {}{}", l.seed, if l.ready { ", ready to go through" } else { "" }));
        out += &format!("\nthe gate is {phase}{leads}");
    }
    out
}
/// What one may go to by the gate, by its name, each its middle on the chart: the gate, its DHD (its dome), the jumper one is not in.
fn stands(f: &Flown) -> Vec<(&'static str, [f64; 3])> {
    if !f.over.under.chart.at_gate || f.over.place().mapped.facts.which.body != world::other_world::Body::Gate {
        return Vec::new();
    }
    let dhd = forms::dhd::told::place_at(f.gated.as_ref().and_then(|g| g.dhd_high).unwrap_or(0.0));
    let ship = f.ship.as_ref().filter(|_| !f.seated).map(|s| ("the jumper", s.flying.ship.at));
    [("the gate", [0.0, forms::gate::told::centre_for(forms::gate::told::Footing::Buried), 0.0]), ("its DHD", forms::dhd::place::to_world(&dhd, [0.0; 3]))]
        .into_iter()
        .chain(ship)
        .collect()
}
/// How far right and up, degrees, one turns to look at one of them.
pub fn toward(f: &Flown, name: &str) -> Result<[f64; 2], String> {
    let all = stands(f);
    let want = name.to_lowercase();
    let Some((_, to)) = all.iter().find(|(n, _)| n.to_lowercase().ends_with(&want)) else {
        let names: Vec<&str> = all.iter().map(|a| a.0).collect();
        return Err(format!("no \"{name}\" to face here{}{}", if names.is_empty() { "" } else { ": " }, names.join(", ")));
    };
    let (far, right) = aside(f.over.under.chart.flat(f.at.up, f.over.radius()), f.at.yaw, [to[0], to[2]]);
    Ok([right, (to[1] - f.at.y).atan2(far).to_degrees() - way(f)[1]])
}

/// How far a place of the chart is from another, m, and how much one looking that way (`yaw`) turns right to face it, degrees.
fn aside([x, z]: [f64; 2], yaw: f64, to: [f64; 2]) -> (f64, f64) {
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
