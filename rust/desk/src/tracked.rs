//! What crossed the ground (`sim::tracks`), told to the card round the eye: all of it as one comes to a place, then each print as it is left
//! (`draw::tracked`), the ground there painted again.
use draw::scene::Scene;
use draw::tracked::{NONE_LEFT, REACH, Told};
use sim::ship::{matrix_of, out_of};
use sim::tracks::{Soft, Track, What, lasts};
use sound::foley::Ground;
use world::moment::Chart;
use world::other_world::Which;
use world::sky::seasons::Year;

use crate::flown::Flown;
use crate::ringed::chart_laid;

/// Which world's and on which chart the card was told them; how many were ever left there by then.
pub(crate) struct Shown {
    on: (Which, Chart),
    had: u64,
    /// The worlds' clock then, s.
    now: f64,
}

/// How often one that has faded is looked for, s, and how near the eye, m: farther off it is painted as it was till one comes there again.
const FADES: f64 = 1.0;
const NEAR: f64 = 16.0;
/// So near a print, m, one steps in it; while so much of it is left.
const TRODDEN: f64 = 0.2;
const PRESSED: f32 = 0.3;
/// The clock set back by more than so much, s, is no beat of it.
const BACK: f64 = 1.0;
/// A ship leaves its mark anew once it slid so far, m, on the ground; come to rest, so far. So high over it, m, it has left it.
const SLID: f64 = 1.5;
const RESTS: f64 = 0.5;
const LEFT_IT: f64 = 1.0;
const NONE: Track = Track { way: [0.0, 1.0, 0.0], to: [1.0, 0.0, 0.0], what: What::Left, press: 0.0, at: 0.0, lasts: 1.0 };

/// What the boots meet, by how it loses a print.
fn soft(g: Ground) -> Soft {
    match g {
        Ground::Snow | Ground::HardSnow | Ground::Slush => Soft::Snow,
        Ground::Sand => Soft::Sand,
        Ground::DampSand => Soft::DampSand,
        Ground::Mud => Soft::Mud,
        Ground::Grass | Ground::Litter | Ground::WetLitter => Soft::Grown,
        Ground::Salt => Soft::Crust,
        _ => Soft::Earth,
    }
}
/// A print on the chart: a boot's one; a ship's, one for each place it bears on (`Spec::marks`).
fn on_chart(m: &Track, chart: &Chart, r: f64, now: f64) -> impl Iterator<Item = Told> + use<> {
    let at = chart.flat(m.way, r);
    let ahead = chart.flat([0, 1, 2].map(|k| m.way[k] + f64::from(m.to[k]) / r), r);
    let to = [ahead[0] - at[0], ahead[1] - at[1]];
    let long = to[0].hypot(to[1]).max(1e-9);
    let one = Told { at, to: to.map(|v| v / long), what: m.what.number(), press: m.press, left: m.left(now), reach: What::BOOT, kept: (m.at, m.lasts) };
    let marks: &[[f64; 4]] = if let What::Hull(craft) = m.what { craft.spec().marks } else { &[[0.0; 4]] };
    marks.iter().map(move |&[port, nose, across, along]| {
        if one.what < 2 {
            return one;
        }
        // (The card is told how far across it goes in the place of how hard it was pressed, how far along by how long its way is. Port is a quarter round from its nose.)
        let [x, z] = one.to;
        Told { at: [one.at[0] + port * z + nose * x, one.at[1] - port * x + nose * z], to: [x * along, z * along], press: across as f32, reach: What::swept([across, along]), ..one }
    })
}

impl Flown {
    /// How long a print lasts at a place, hours, by what lies there and its mean wind.
    pub(crate) fn lasts_there(&self, way: [f64; 3]) -> f32 {
        let (place, time) = (self.over.place(), self.when.time);
        let clock = place.clock();
        let on = crate::lay::underfoot(&self.over.under.here(way), Year::now(place, self.over.light.hour.season), false);
        lasts(soft(on), place.wind(place.globe.to_map(way), clock.lean(time)).speed, self.over.light.sky.airless())
    }
    /// A ship's mark, where it is set down and along what it slides on (`What::Hull`): on whatever ground gives, none on rock, ice or water.
    pub(crate) fn hull_lies(&mut self) {
        let r = self.over.radius();
        let Some(p) = &mut self.ship else { return };
        let b = &p.flying.ship;
        let craft = b.craft;
        if p.flying.aloft.is_some() || !b.touching {
            p.lain = p.lain.filter(|_| p.flying.aloft.is_none() && p.high.is_some_and(|h| h < LEFT_IT));
            return;
        }
        let (nose, at) = (out_of(&matrix_of(b.q), [0.0, 0.0, 1.0]), [b.at[0], b.at[2]]);
        let [way, ahead] = [0.0, 1.0].map(|s| p.chart.way([at[0] + s * nose[0], at[1] + s * nose[2]], r));
        let slid = p.lain.map_or(f64::INFINITY, |l| [0, 1, 2].map(|k| (way[k] - l[k]) * r).iter().map(|v| v * v).sum::<f64>().sqrt());
        if slid < if b.asleep { RESTS } else { SLID } {
            return;
        }
        p.lain = Some(way);
        let on = crate::lay::underfoot(&self.over.under.here(way), Year::now(self.over.place(), self.over.light.hour.season), false);
        if matches!(on, Ground::Rock | Ground::Ice | Ground::Water | Ground::Seabed) {
            return;
        }
        let to = [0, 1, 2].map(|k| ((ahead[k] - way[k]) * r) as f32);
        let mark = Track { way, to, what: What::Hull(craft), press: 1.0, at: self.when.time / 1000.0, lasts: self.lasts_there(way) };
        self.tracks.of(self.over.place().mapped.facts.which).leave(mark, r);
    }
    /// Whether something was pressed there before, at a place on the chart, and is still.
    pub(crate) fn trodden(&self, at: [f64; 3]) -> bool {
        let (r, now) = (self.over.radius(), self.when.time / 1000.0);
        let way = self.over.under.chart.way([at[0], at[2]], r);
        self.tracks.on(&self.over.place().mapped.facts.which).is_some_and(|t| t.near(way, TRODDEN, r).any(|m| m.left(now) > PRESSED))
    }
    /// A beat: the ground to be painted again on a new chart; the prints near the eye told, before it is.
    pub(crate) fn tracks_beat(&mut self, scene: &mut Scene, queue: &draw::writes::Queue, s: f64) {
        if chart_laid(&mut self.kept_on, self.over.under.chart) {
            scene.ground_anew();
        }
        // (Those of another time, read as one comes: the ground painted by then has none of them.)
        if self.tracks.beat(self.over.place().mapped.facts.which, s) {
            self.shown = None;
            scene.ground_anew();
        }
        let now = self.when.time / 1000.0;
        let place = self.over.place();
        let (on, r) = ((place.mapped.facts.which, self.over.under.chart), self.over.radius());
        let eye = on.1.flat(self.at.up, r);
        let (all, left) = (self.tracks.on(&on.0), self.tracks.on(&on.0).map_or(0, |t| t.left()));
        // (Those left since the last telling. On another chart, or in a scene told none yet, the ground is painted with them from the first.)
        let was = self.shown.replace(Shown { on, had: left, now }).filter(|s| s.on == on);
        // (The clock set back: what had faded by then is there again.)
        let back = was.as_ref().is_some_and(|s| now < s.now - BACK);
        if back {
            scene.ground_anew();
        }
        let since = was.filter(|_| !back).map(|s| s.had);
        let new = || all.into_iter().flat_map(|t| t.since(since.unwrap_or(left))).flat_map(|m| on_chart(m, &on.1, r, now));
        if since.is_some() && !scene.tracks_lack(eye) {
            new().for_each(|m| scene.track_left(queue, &m));
            self.fade += s;
            if self.fade > FADES {
                self.fade = 0.0;
                scene.tracks_fade(queue, eye, NEAR, |m| Track { at: m.kept.0, lasts: m.kept.1, ..NONE }.left(now));
            }
            return;
        }
        let near = all.into_iter().flat_map(|t| t.near(self.at.up, REACH, r)).flat_map(|m| on_chart(m, &on.1, r, now)).filter(|m| m.left > NONE_LEFT);
        scene.tracks_told(queue, eye, self.over.light.sky.airless(), near);
        new().for_each(|m| scene.ground_again(m.at, m.reach));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A print lies on the chart where it was left, pointing the way it was walked, anywhere on the chart.
    #[test]
    fn a_print_lies_on_the_chart_as_it_was_left() {
        let r = 6.1e6;
        let chart = Chart::default();
        for (at, a) in [([0.0, 0.0], 0.3f64), ([812.0, -390.0], 2.0), ([-3.0, 1200.0], -1.1)] {
            let [way, ahead] = [0.0, 0.5].map(|s| chart.way([at[0] + s * a.sin(), at[1] + s * a.cos()], r));
            let to = [0, 1, 2].map(|k| ((ahead[k] - way[k]) * r / 0.5) as f32);
            let m = on_chart(&Track { way, to, what: sim::tracks::What::Left, press: 1.0, at: 0.0, lasts: 40.0 }, &chart, r, 0.0).next().expect("one");
            assert!((m.at[0] - at[0]).hypot(m.at[1] - at[1]) < 1e-3, "{:?} for {at:?}", m.at);
            assert!((m.to[0] - a.sin()).hypot(m.to[1] - a.cos()) < 1e-3, "{:?} for {a}", m.to);
        }
    }
}
