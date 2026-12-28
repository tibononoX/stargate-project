//! What a frame is drawn from, between the last two beats of play (ticket 136): play goes by whole beats of 1/120 s and a frame comes when it comes, so
//! that one frame was a beat on from the last and the next two or three, 0.83 m each at 100 m/s: the flight went by jerks. Each frame is drawn where all
//! was at its own moment less a beat, by the time the beats are still owed (`Beats::share`); play itself is put back as it was, and never knows.
use sim::ship::{Q, V3, unit};
use sim::views::eye_between;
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
    craft: sim::craft::Craft,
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
fn eye(a: &At, b: &At, k: f64) -> At {
    let up = if a.up == b.up { b.up } else { unit3(place(a.up, b.up, k)) };
    // (Not each of its three angles by itself: they go half round at once as it passes straight up or down, and a frame looked aside there.)
    let [yaw, pitch, roll] = eye_between([a.yaw, a.pitch, a.roll], [b.yaw, b.pitch, b.roll], k);
    At { up, y: mixed(a.y, b.y, k), yaw, pitch, roll }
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
            craft: self.craft(),
            ship: flying.map(|f| (f.ship.at, f.ship.q)),
            aloft: flying.and_then(|f| f.aloft.as_ref()).map(|a| (a.p, a.q)),
        }
    }
    /// All that moves by beats put between the last two, to be drawn: as it was, for `put_back` once it is. None: nothing was changed (no beat was
    /// played by the clock, or one was put elsewhere since).
    pub fn evened(&mut self) -> Option<Stands> {
        let Between { last, share: k } = self.paced.between;
        let (was, now) = last.filter(|(was, now)| was != now && was.gone == now.gone && was.craft == now.craft && *now == self.stands())?;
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
        let round = eye_between([3.1, 0.2, 0.0], [-3.1, 0.2, 0.0], 0.5);
        assert!((round[0].rem_euclid(core::f64::consts::TAU) - core::f64::consts::PI).abs() < 1e-9 && (round[1] - 0.2).abs() < 1e-3, "{round:?}");
        let (a, b) = ([1.0, 0.0, 0.0, 0.0], [-(0.02f64.cos()), -(0.02f64.sin()), 0.0, 0.0]);
        let q = turn(a, b, 0.5);
        assert!((q[1].abs() - 0.01f64.sin()).abs() < 1e-7 && q[0].abs() > 0.99, "{q:?}");
        assert_eq!((turn(b, b, 0.3), place([0.1; 3], [0.1; 3], 0.3), eye_between([0.7; 3], [0.7; 3], 0.3)), (b, [0.1; 3], [0.7; 3]));
    }
    /// Over the top of a loop, and straight up, banked: every frame between two beats looks between where they do, none aside.
    #[test]
    fn a_loop_is_drawn_with_no_frame_aside() {
        use sim::views::{eye_turn, ways_in};
        let way = |[yaw, pitch, _]: V3| [-yaw.sin() * pitch.cos(), -pitch.sin(), -yaw.cos() * pitch.cos()];
        let apart = |a: V3, b: V3| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt();
        for bank in [0.0f64, 0.7] {
            let at = |k: i32| {
                let nose_up = f64::from(k) * 0.0061;
                let q = sim::ship::times(
                    sim::ship::times(sim::ship::round_up(0.3), [(bank / 2.0).cos(), 0.0, 0.0, (bank / 2.0).sin()]),
                    [(nose_up / 2.0).cos(), -(nose_up / 2.0).sin(), 0.0, 0.0],
                );
                let [port, _, nose] = ways_in(q);
                eye_turn(nose, port.map(|c| -c))
            };
            for k in 0..1100 {
                let (a, b) = (at(k), at(k + 1));
                let m = eye_between(a, b, 0.5);
                assert!(apart(way(m), way(a)) < 0.0035 && apart(way(m), way(b)) < 0.0035, "{k}: {a:?} {m:?} {b:?}");
                // (Its right too: not rolled over.)
                let half = eye_between(a, m, 1.0);
                let rolls = |e: V3| [e[2].cos() * e[0].cos() + e[2].sin() * e[0].sin() * e[1].sin(), -e[2].sin() * e[1].cos()];
                assert!((0..2).all(|i| (rolls(half)[i] - rolls(a)[i]).abs() < 0.0065), "{k}: rolled {a:?} {m:?}");
            }
        }
    }
    /// From a view of the jumper's face back to the one from its seat, all but the other way round: at an even pace, no snap in its middle.
    #[test]
    fn a_view_the_other_way_round_is_come_to_evenly() {
        let way = |[yaw, pitch, _]: V3| [-yaw.sin() * pitch.cos(), -pitch.sin(), -yaw.cos() * pitch.cos()];
        let (seat, out) = ([0.3, 0.05, 0.1], [0.3 + 178f64.to_radians(), 0.4, -0.2]);
        let all: Vec<V3> = (0..=60).map(|k| way(eye_between(seat, out, f64::from(k) / 60.0))).collect();
        let most = all.windows(2).map(|w| (0..3).map(|i| w[0][i] * w[1][i]).sum::<f64>().min(1.0).acos().to_degrees()).fold(0.0, f64::max);
        assert!(most < 5.0, "{most} degrees in one of 60 steps");
        for (got, want) in [(all[0], way(seat)), (all[60], way(out))] {
            assert!((0..3).all(|i| (got[i] - want[i]).abs() < 1e-9), "{got:?} {want:?}");
        }
    }
    /// A chart laid anew between the two: the same place, the same way looked, the same turn of the jumper over the land.
    #[test]
    fn a_chart_laid_anew_changes_nothing_seen() {
        let r = 6.0e6;
        let (gate, mut at) = (Chart::default(), At { up: Chart::default().way([3500.0, 900.0], 6.0e6), y: 40.0, yaw: 0.6, pitch: 0.1, roll: 0.0 });
        let s = Stands { chart: gate, gone: 0, at, drawn: None, feet: None, ship: Some(([3500.0, 38.0, 900.0], sim::ship::round_up(0.6))), craft: sim::craft::Craft::Jumper, aloft: None };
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
