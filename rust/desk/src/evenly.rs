//! What a frame is drawn from, between the last two beats of play (ticket 136): play goes by whole beats of 1/120 s and a frame comes when it comes, so
//! that one frame was a beat on from the last and the next two or three, 0.83 m each at 100 m/s: the flight went by jerks. Each frame is drawn where all
//! was at its own moment less a beat, by the time the beats are still owed (`Beats::share`); play itself is put back as it was, and never knows.
use sim::ship::{Q, V3, unit};
use world::moment::{At, Chart};

use crate::boarding::parked_of;
use crate::flown::Flown;

/// Where what moves by beats was after one of them, on its chart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stands {
    chart: Chart,
    /// How many times one had gone over to another world.
    gone: u32,
    at: At,
    /// On foot: the eye the view is drawn from, where his feet are reckoned, whether aboard the jumper.
    drawn: Option<At>,
    feet: Option<(V3, bool)>,
    ship: Option<(V3, Q)>,
    aloft: Option<(V3, Q)>,
}
/// The last beat's and the one before it, and how far between them the frame is, 0 to 1.
#[derive(Clone, Copy, Debug, Default)]
pub struct Between {
    pub(crate) last: Option<(Stands, Stands)>,
    pub(crate) share: f64,
}

fn mixed(a: f64, b: f64, k: f64) -> f64 {
    a + (b - a) * k
}
fn place(a: V3, b: V3, k: f64) -> V3 {
    [0, 1, 2].map(|i| mixed(a[i], b[i], k))
}
/// A turn between two that are a beat apart, the short way.
fn turn(a: Q, b: Q, k: f64) -> Q {
    if a == b {
        return b;
    }
    let same = if (0..4).map(|i| a[i] * b[i]).sum::<f64>() < 0.0 { -1.0 } else { 1.0 };
    unit([0, 1, 2, 3].map(|i| mixed(same * a[i], b[i], k)))
}
fn angle(a: f64, b: f64, k: f64) -> f64 {
    let by = (b - a + core::f64::consts::PI).rem_euclid(core::f64::consts::TAU) - core::f64::consts::PI;
    if a == b { b } else { b - by * (1.0 - k) }
}
fn eye(a: &At, b: &At, k: f64) -> At {
    let up = if a.up == b.up { b.up } else { unit3(place(a.up, b.up, k)) };
    At { up, y: mixed(a.y, b.y, k), yaw: angle(a.yaw, b.yaw, k), pitch: angle(a.pitch, b.pitch, k), roll: angle(a.roll, b.roll, k) }
}
fn unit3(v: V3) -> V3 {
    let long = v.iter().map(|c| c * c).sum::<f64>().sqrt();
    v.map(|c| c / long)
}
impl Stands {
    /// The same told on another chart, laid since (`Chart::follow`: yaws are told by the chart's axes).
    fn on(self, chart: &Chart, r: f64) -> Stands {
        if self.chart == *chart {
            return self;
        }
        let dot = |a: V3, b: V3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let turned = |up: V3| {
            let (was, now) = (self.chart.frame(up), chart.frame(up));
            (-dot(now[2], was[0])).atan2(dot(now[0], was[0]))
        };
        let told = |a: At| At { yaw: a.yaw + turned(a.up), ..a };
        let ship = self.ship.map(|(at, q)| {
            let up = self.chart.way([at[0], at[2]], r);
            let b = sim::aloft::carried(&sim::ship::Body { at, q, ..sim::ship::Body::parked(at, 0.0) }, chart.flat(up, r), -turned(up));
            (b.at, b.q)
        });
        Stands { chart: *chart, at: told(self.at), drawn: self.drawn.map(told), feet: self.feet.filter(|f| f.1), ship, ..self }
    }
}
impl Flown {
    pub(crate) fn stands(&self) -> Stands {
        let flying = self.ship.as_ref().map(|s| &s.flying);
        Stands {
            chart: self.over.under.chart,
            gone: self.others.gone,
            at: self.at,
            drawn: self.walking.drawn.filter(|_| self.walks && !self.seated),
            feet: self.walking.reckoned(),
            ship: flying.map(|f| (f.ship.at, f.ship.q)),
            aloft: flying.and_then(|f| f.aloft.as_ref()).map(|a| (a.p, a.q)),
        }
    }
    /// All that moves by beats put between the last two, to be drawn: as it was, for `put_back` once it is. None: nothing was changed (no beat was
    /// played by the clock, or one was put elsewhere since).
    pub fn evened(&mut self) -> Option<Stands> {
        let Between { last, share: k } = self.paced.between;
        let (was, now) = last.filter(|(was, now)| was != now && was.gone == now.gone && *now == self.stands())?;
        let was = was.on(&now.chart, self.over.radius());
        let or = |a: Option<(V3, Q)>, b: Option<(V3, Q)>| b.map(|b| a.map_or(b, |a| (place(a.0, b.0, k), turn(a.1, b.1, k))));
        // (Where his feet are reckoned moves by his own steps alone aboard; come aboard or ashore between the two, they are left.)
        let by = was.feet.zip(now.feet).filter(|(a, b)| a.1 == b.1).map_or([0.0; 3], |(a, b)| [0, 1, 2].map(|i| (a.0[i] - b.0[i]) * (1.0 - k)));
        let drawn = now.drawn.map(|b| was.drawn.map_or(b, |a| eye(&a, &b, k)));
        self.stands_so(&Stands { at: eye(&was.at, &now.at, k), drawn, ship: or(was.ship, now.ship), aloft: or(was.aloft, now.aloft), ..now }, by);
        Some(now)
    }
    /// Play as it was again, the frame drawn.
    pub fn put_back(&mut self, was: Option<Stands>) {
        if let Some(s) = was {
            self.stands_so(&s, [0.0; 3]);
        }
    }
    fn stands_so(&mut self, s: &Stands, by: V3) {
        self.at = s.at;
        if s.drawn.is_some() {
            self.walking.drawn = s.drawn;
        }
        if let (Some(p), Some((at, q))) = (&mut self.ship, s.ship) {
            (p.flying.ship.at, p.flying.ship.q) = (at, q);
            p.up = s.chart.way([at[0], at[2]], self.over.radius());
            if let (Some(a), Some((at, q))) = (&mut p.flying.aloft, s.aloft) {
                (a.p, a.q) = (at, q);
            }
            self.walking.drawn_with(&parked_of(&p.flying.ship), by);
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// Between two beats by the share asked, the short way round; the same twice, the same to the bit.
    #[test]
    fn what_moves_is_put_between() {
        assert!((angle(3.1, -3.1, 0.5).rem_euclid(core::f64::consts::TAU) - core::f64::consts::PI).abs() < 1e-12);
        let (a, b) = ([1.0, 0.0, 0.0, 0.0], [-(0.02f64.cos()), -(0.02f64.sin()), 0.0, 0.0]);
        let q = turn(a, b, 0.5);
        assert!((q[1].abs() - 0.01f64.sin()).abs() < 1e-7 && q[0].abs() > 0.99, "{q:?}");
        assert_eq!((turn(b, b, 0.3), place([0.1; 3], [0.1; 3], 0.3), angle(0.7, 0.7, 0.3)), (b, [0.1; 3], 0.7));
    }
    /// A chart laid anew between the two: the same place, the same way looked, the same turn of the jumper over the land.
    #[test]
    fn a_chart_laid_anew_changes_nothing_seen() {
        let r = 6.0e6;
        let (gate, mut at) = (Chart::default(), At { up: Chart::default().way([3500.0, 900.0], 6.0e6), y: 40.0, yaw: 0.6, pitch: 0.1, roll: 0.0 });
        let s = Stands { chart: gate, gone: 0, at, drawn: None, feet: None, ship: Some(([3500.0, 38.0, 900.0], sim::ship::round_up(0.6))), aloft: None };
        let mut chart = gate;
        assert!(chart.follow(&mut at, r), "laid anew there");
        let t = s.on(&chart, r);
        assert!((t.at.yaw - at.yaw).abs() < 1e-9, "{} against {}", t.at.yaw, at.yaw);
        let (p, q) = t.ship.unwrap();
        let ways = |c: &Chart, p: V3, q: Q| {
            let (up, m) = (c.way([p[0], p[2]], r), sim::ship::matrix_of(q));
            let f = c.frame(up);
            (up, [0, 1, 2].map(|i| f[0][i] * m[6] + f[1][i] * m[7] + f[2][i] * m[8]))
        };
        let (a, b) = (ways(&gate, s.ship.unwrap().0, s.ship.unwrap().1), ways(&chart, p, q));
        assert!((0..3).all(|i| (a.0[i] - b.0[i]).abs() < 1e-9 && (a.1[i] - b.1[i]).abs() < 1e-9), "{a:?} {b:?}");
    }
}
