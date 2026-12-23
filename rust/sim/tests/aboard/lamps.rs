//! Its lamps' rules over grids of cases (`aboardLooks.ts` `lampsCases`).
use crate::{Held, frames};
use forms::jumper::V3;
use forms::jumper::cabin::{bulkhead_at, floor};
use forms::jumper::ramp::hinge;
use forms::jumper::told::{Parked, out_of_ship};
use sim::aboard::lamps::*;
use sim::ship::STANDS;

fn on_chart(p: &Parked, q: V3) -> V3 {
    let [x, y, z] = out_of_ship(p, q);
    [x, y + STANDS, z]
}
fn bits_of(l: Lamps) -> f64 {
    f64::from(u8::from(l.aft) + 2 * u8::from(l.cockpit) + 4 * u8::from(l.sides) + 8 * u8::from(l.dash))
}
fn asked_at(k: usize) -> Lamps {
    if k % 37 < 15 { Lamps { aft: true, cockpit: k % 5 < 3, sides: k.is_multiple_of(3), dash: false } } else { LAMPS_OUT }
}
fn asked_grid(p: &Parked, rows: &mut Vec<f64>) {
    let was = [LAMPS_OUT, Lamps { aft: true, ..LAMPS_OUT }, Lamps { aft: true, cockpit: true, ..LAMPS_OUT }, LAMPS_ALL];
    let fl = floor();
    for x in [-1.3, -1.19, -1.1, 0.0, 0.5, 1.21] {
        for y in [fl - 0.2, fl, fl + 0.99, fl + 1.01] {
            for i in 0..=60 {
                let feet = on_chart(p, [x, y, hinge()[1] - 1.2 + f64::from(i) * 0.1]);
                for w in was {
                    for seated in [false, true] {
                        rows.push(bits_of(lamps_asked(w, p, feet, seated)));
                    }
                }
            }
        }
    }
}
fn runs(rows: &mut Vec<f64>) {
    let (mut kept, mut way, mut flown) = (LampsKept { lamps: LAMPS_OUT, away: 0.0 }, LAMPS_DARK, 0.0);
    for k in 0..300 {
        let dt = 0.05 + (k % 4) as f64 * 0.1;
        kept = lamps_kept(kept, asked_at(k), dt);
        way = lamps_on(way, asked_at(k), dt);
        flown = flown_on(flown, k % 23 < 9, dt);
        let (soon, shown, (power, panels)) = (lamps_soon(asked_at(k)), lamps_shown(way), lamps_look(way));
        rows.extend([bits_of(kept.lamps), kept.away, way.aft, way.cockpit, way.sides, way.dash, flown, soon.aft, soon.cockpit, soon.sides, soon.dash]);
        rows.extend([shown.aft, shown.cockpit, shown.sides, shown.dash, power[0], power[1], panels[0], panels[1]]);
    }
    for o in [-1.0, 0.0, 0.1, 1.0, 10.0, 100.0, 333.0, 999.0, 1000.0, 5000.0] {
        rows.extend([lamps_dim(o, false), lamps_dim(o, true), panels_dim(o)]);
    }
    for p in [0.1, 1.0] {
        for f in [0.0, 0.3] {
            for w in [0.0, 0.25, 0.5, 1.0] {
                rows.push(dim_flown(p, f, w));
            }
        }
    }
    for set in [None, Some(-0.2), Some(0.0), Some(0.35), Some(1.0), Some(1.4)] {
        rows.extend([dimmer_share(set, 0.0), dimmer_share(set, 0.05), hud_seen(set)]);
    }
    for set in [0.0, 0.33, 0.5, 1.0] {
        for n in [-3.0, -1.0, 0.0, 1.0, 2.5, 12.0] {
            rows.push(dimmer_turned(set, n));
        }
    }
}
fn cabins(p: &Parked, rows: &mut Vec<f64>) {
    let (fl, h, b) = (floor(), hinge()[1], bulkhead_at());
    for x in [0.0, 0.9, 1.05, 1.2] {
        for y in [fl - 0.4, fl, fl + 1.6, fl + 2.1, fl + 2.4] {
            for z in [h - 0.6, h - 0.2, h + 0.5, b - 0.5, b + 0.5, 3.9, 4.3] {
                let eye = on_chart(p, [x, y, z]);
                for power in [[0.0, 0.0], [1.0, 0.5]] {
                    for panels in [None, Some(0.7)] {
                        for f in [0.0, 0.5] {
                            let c = cabin_for(p, power, eye, panels, f);
                            rows.extend([c.share, c.lux, c.day]);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn its_lamps_are_todays() {
    let Some(theirs) = today::list::<f64>("aboard/lamps.f64") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let (parked, _) = frames();
    let mut ours = Vec::new();
    asked_grid(&parked, &mut ours);
    let asked = ours.len();
    runs(&mut ours);
    cabins(&parked, &mut ours);
    let mut held = Held::default();
    held.all(&theirs, &ours);
    let lit = ours[..asked].iter().filter(|v| **v > 0.0).count();
    held.told(&format!("its lamps' rules ({asked} cases asked, {lit} of them lit), kept, on their way, dimmed, its cabin"));
    assert_eq!(held.off, 0);
}
