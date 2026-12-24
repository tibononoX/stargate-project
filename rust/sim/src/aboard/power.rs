//! The jumper's own power (the owner, 2026-12-24: "keep a power on/off state for the jumper tho but it's automatically controlled by the jumper itself"):
//! up by itself while anyone is in a seat it is flown from or its engine runs, kept a few seconds after, then down. Its HUD, its headlight and its
//! dashboard go by it. The engine is the player's (`ship::Body::on`); how long ago it came on or went off is kept here, for what shows it.

/// Kept up so long after nobody needs it; how long it takes to come up, to go down, s.
const KEPT: f64 = 4.0;
const COMES: f64 = 0.5;
const GOES: f64 = 0.8;

/// Whether it is on, and how far up, 0 to 1; what is left of it once nobody needs it, s; whether the engine runs, and for how long it has or has not, s.
#[derive(Clone, Copy, Debug)]
pub struct Power {
    pub on: bool,
    pub up: f64,
    left: f64,
    pub engine: bool,
    pub since: f64,
}
impl Default for Power {
    fn default() -> Power {
        Power { on: false, up: 0.0, left: 0.0, engine: false, since: 1e9 }
    }
}
impl Power {
    /// `dt` s on: whether anyone is at its controls, whether its engine runs.
    pub fn beat(self, (held, engine): (bool, bool), dt: f64) -> Power {
        let left = if held || engine { KEPT } else { (self.left - dt).max(0.0) };
        let on = left > 0.0;
        let up = if on { (self.up + dt / COMES).min(1.0) } else { (self.up - dt / GOES).max(0.0) };
        Power { on, up, left, engine, since: if engine == self.engine { self.since + dt } else { 0.0 } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Up as one sits down, its engine off; kept while the engine runs with nobody there; down a few seconds after both.
    #[test]
    fn it_holds_itself_up_while_it_is_needed() {
        let on = |mut p: Power, needs: (bool, bool), s: f64| {
            for _ in 0..(s * 120.0) as usize {
                p = p.beat(needs, 1.0 / 120.0);
            }
            p
        };
        let p = on(Power::default(), (false, false), 1.0);
        assert!(!p.on && p.up == 0.0 && p.since > 1e3);
        let p = on(p, (true, false), 1.0);
        assert!(p.on && p.up == 1.0 && !p.engine);
        let p = on(p, (true, true), 0.5);
        assert!(p.engine && (0.4..0.6).contains(&p.since));
        let p = on(on(p, (false, true), 60.0), (false, false), 3.0);
        assert!(p.on && p.up == 1.0, "up yet, 3 s after: {p:?}");
        let p = on(p, (false, false), 2.0);
        assert!(!p.on && p.up == 0.0, "down after: {p:?}");
    }
}
