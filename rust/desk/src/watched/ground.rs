//! The ground under one and where one looks, for the developer's panel: read by a job off the frame's thread.
use std::sync::Arc;

use base::jobs::{At, Hand, Need, Pool, Wanted};
use ui::DevLine::Row;
use world::worlds::{Here, Placed};

use super::secs;
use crate::displays::heights::Reads;
use crate::displays::point::{Ray, STEPS, met_along};
use crate::flown::Flown;
use crate::hud_land::cover_name;

/// The ground under one, and what is met where one looks.
#[derive(Clone, Copy, Default)]
struct Met {
    under: Option<Here>,
    /// How far, m; what is there; its latitude and longitude, degrees.
    looks: Option<(f64, Here, [f64; 2])>,
}
#[derive(Default)]
struct Room {
    reads: Reads,
    ask: Option<(Arc<Placed>, Ray)>,
    met: Met,
}
/// Both, read by a job four times a second while the panel is open.
pub struct Looks {
    job: Hand<Room>,
    asked: bool,
    when: Option<web_time::Instant>,
    met: Met,
}
impl Default for Looks {
    fn default() -> Looks {
        Looks { job: Hand::new(Room::default(), read), asked: false, when: None, met: Met::default() }
    }
}
fn read(r: &mut Room, wanted: &Wanted<'_>) {
    let Some((place, (eye, way))) = r.ask.take() else { return };
    let length = eye.iter().map(|v| v * v).sum::<f64>().sqrt();
    r.met.under = r.reads.here(&place, eye.map(|v| v / length));
    r.met.looks = met_along(&mut r.reads, &place, (eye, way), (wanted, STEPS)).map(|(far, d, here)| {
        let on = world::other_world::lat_lon_on_planet(place.mapped.facts.seed, place.globe.to_map(d)).map(f64::to_degrees);
        (far, here, on)
    });
}

pub fn metres(v: f64) -> String {
    let km = v / 1000.0;
    match v.abs() {
        far if far < 10_000.0 => format!("{v:.1} m"),
        far if far < 1e6 => format!("{km:.2} km"),
        far if far < 1e9 => format!("{} {:03} km", km as i64 / 1000, km.abs() as i64 % 1000),
        _ => format!("{:.2} million km", km / 1e6),
    }
}
/// The ground there in few words: its cover, how steep, whether under water.
fn ground_said(g: &Here) -> String {
    let what = if g.sea { "sea" } else { cover_name(g.cover) };
    let wet = if g.water > 0.0 { format!(", {:.1} m of water", g.water) } else { String::new() };
    let more = [(g.cliff, "cliff"), (g.scree, "scree")].into_iter().find(|m| m.0 > 0.5).map_or(String::new(), |m| format!(", {}", m.1));
    format!("{what}, {:.0}\u{b0} steep{wet}{more}", f64::from(g.slope).atan().to_degrees())
}

impl Looks {
    /// A frame, the panel open: the ground under one and where one looks, taken once read, asked again.
    pub fn beat(&mut self, f: &Flown, pool: &Pool) {
        let l = self;
        if l.asked {
            match l.job.take(|room| room.met) {
                At::Working => return,
                At::Done(met) => l.met = met,
                At::Free | At::Failed => l.met = Met::default(),
            }
            l.asked = false;
        }
        // (Not from so high that no ground is read, nor in the tunnel.)
        if f.trip.covers() || f.loading().is_some() || f.high() > crate::displays::point::FAR {
            l.met = Met::default();
        } else if l.when.is_none_or(|w| secs(w) >= 0.25) {
            let r = f.over.radius();
            let frame = f.over.under.chart.frame(f.at.up);
            let l3 = [-f.at.yaw.sin() * f.at.pitch.cos(), -f.at.pitch.sin(), -f.at.yaw.cos() * f.at.pitch.cos()];
            let way = core::array::from_fn(|i| (0..3).map(|k| frame[k][i] * l3[k]).sum());
            let ray = (f.at.up.map(|v| v * (r + f.at.y)), way);
            let place = f.over.place().clone();
            l.when = Some(web_time::Instant::now());
            l.asked = l.job.ask(pool, Need::Ahead, move |room| (room.ask, room.met) = (Some((place, ray)), Met::default()));
        }
    }

    /// What it is told as: what is under one (`stands`: on foot), what one looks at.
    pub fn told(&self, stands: bool, out: &mut Vec<ui::DevLine>) {
        out.extend(self.met.under.map(|g| Row(if stands { "Stands on" } else { "Under it" }, ground_said(&g))));
        out.extend(self.met.looks.map(|(far, g, [lat, lon])| Row("Looks at", format!("{}, {}, at {lat:.5} {lon:.5}", metres(far), ground_said(&g)))));
    }
}
