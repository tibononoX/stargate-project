//! Many pictures from one start (`--views=<file>`; docs/WORKFLOW.md, 5, the owner's rule, 2026-12-23: never the game opened again to look at its next
//! view): each view of a list seen in its turn, all of it there first, as `--shot` waits for its one.
use base::jobs::Pool;
use draw::scene::Scene;
use world::moment::At;
use world::other_world::way_on_planet;

use crate::bench;
use crate::card::Card;
use crate::flown::Flown;

/// A view: its name, where (latitude and longitude, degrees; none: by the gate), the hour its gate's clock shows, how high over its ground (m), turned
/// left and down (degrees); `stone` in the place of left: 2.5 m from the sunk stone near there whose soil shows best, looking at it (`lips.rs`).
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub name: String,
    pub on: Option<[f64; 2]>,
    pub hour: f64,
    pub high: f64,
    pub turned: [f64; 2],
    pub stone: bool,
}

/// The views a list holds, one a line: `name latitude,longitude hour metres,left,down`, or `name gate hour metres,left,down`. A line begun by # says nothing.
pub fn listed(text: &str) -> Result<Vec<View>, String> {
    let lines = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
    lines.map(|l| view(l).ok_or_else(|| format!("not a view (name latitude,longitude hour metres,left,down): {l}"))).collect()
}
fn view(line: &str) -> Option<View> {
    let [name, on, hour, from] = line.split_whitespace().collect::<Vec<_>>().try_into().ok()?;
    let numbers = |v: &str| v.split(',').map(str::parse).collect::<Result<Vec<f64>, _>>().ok();
    let stone = from.contains(",stone,");
    let [high, left, down] = numbers(&from.replace(",stone,", ",0,"))?.try_into().ok()?;
    let on = if on == "gate" { None } else { Some(numbers(on)?.try_into().ok()?) };
    Some(View { name: name.into(), on, hour: hour.parse().ok()?, high, turned: [left, down], stone })
}

/// Each seen and written to `to`-name.rgba.
pub fn seen(card: &Card, pool: &Pool, f: &mut Flown, scene: &mut Scene, views: &[View], to: &str) -> Result<(), String> {
    for v in views {
        let from = std::time::Instant::now();
        let place = f.over.place().clone();
        let up = v.on.map_or([0.0, 1.0, 0.0], |[latitude, longitude]| place.globe.from_map(way_on_planet(place.mapped.facts.seed, latitude, longitude)));
        f.at = At { up, y: v.high, yaw: v.turned[0].to_radians(), pitch: v.turned[1].to_radians(), roll: 0.0 };
        f.over.follow(&mut f.at);
        // (On the day it is there.)
        f.when.time = rules::environment::time_at(&place.gate.env.day, v.hour, 0.0, f.when.time);
        // (Put at its height over its ground once that is read there, as a start by `--at` is; then again, by its finest squares.)
        for _ in 0..2 {
            f.landing = Some(v.high);
            f.settled(card, pool, scene)?;
        }
        if v.stone {
            let (chart, r) = (f.over.under.chart, f.over.radius());
            let eye = chart.flat(f.at.up, r);
            match f.forest.things().lips.best(eye) {
                Some(at) => {
                    let (x, z) = (at[0] - eye[0], at[1] - eye[1]);
                    let off = 2.5 / x.hypot(z).max(1e-6);
                    f.at = At::on_chart(&chart, [at[0] - x * off, at[1] - z * off], f.at.y, (-x).atan2(-z), f.at.pitch, r);
                    f.landing = Some(v.high);
                    f.settled(card, pool, scene)?;
                }
                None => println!("{}: no sunk stone near", v.name),
            }
        }
        let name = format!("{to}-{}.rgba", v.name);
        std::fs::write(&name, bench::picture(card, scene)?).map_err(|e| format!("{name}: {e}"))?;
        println!("{name}: {:.1} m over its ground, {:.1} s", f.high(), from.elapsed().as_secs_f64());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_s_views_are_read_and_a_wrong_line_refused() {
        let views = listed("# the shelf\nshelf-100 1.16,41.2 14 100000,0,90\n\n river 5.0829,29.9374 15.5 1.7,-20,10 \nhome gate 14 30,0,90");
        let river = View { name: "river".into(), on: Some([5.0829, 29.9374]), hour: 15.5, high: 1.7, turned: [-20.0, 10.0], stone: false };
        assert!(views.is_ok_and(|v| v.len() == 3 && v[1] == river && v[0].high == 100_000.0 && v[2].on.is_none()));
        assert!(listed("by-a-stone gate 14 1.7,stone,30").is_ok_and(|v| v[0].stone && v[0].turned == [0.0, 30.0]));
        assert!(listed("shelf 1.16,41.2 14 100000,0").is_err() && listed("shelf 1.16 14 1,0,90").is_err());
    }
}
