//! The signs of the book's best known worlds, each of what the show tells of it (`canon`): ours, picked by hand, where the show never shows its own. Those
//! it does show are signs of the ring, and P7J-989's, here (docs/GATE_PLAN.md, "Each gate's own point of origin").
use super::P;
use super::pen::{Mark, Pen, arc_at, at};
use super::places::{fish, vault, wavy};

const C: P = [50.0, 50.0];
const SIDES: [f64; 2] = [-1.0, 1.0];

pub(super) type Draw = fn(&mut Pen);
/// By the address, as the book has it.
pub(super) const SHOWN: [(&str, Draw); 40] = [
    ("BkRFWX", stripes),
    ("KiVQFZ", hammer),
    ("kdaDXW", icarus),
    ("PbCHgD", dakara),
    ("bmiIOC", fire_rain),
    ("figJdh", khonsu),
    ("DXMOej", hathor),
    ("ZBWXJf", land_of_light),
    ("PhbLDG", sentinel),
    ("afhjIc", touchstone),
    ("KNYSjb", fireflies),
    ("ISZQVE", nox),
    ("TUESDY", ziggurat),
    ("SHDkZP", drawn_sun),
    ("TRKmJf", symbiote),
    ("DIbLUP", time_loop),
    ("BSdYLO", sodan),
    ("TBiHZO", sword),
    ("iCehEQ", lost_in_fire),
    ("KIRSTY", domes),
    ("CORKNJ", arch_to_the_moon),
    ("cEjFWf", burst_sun),
    ("CJNDIE", airship),
    ("gbWZPe", chasm),
    ("diamUP", unfinished_city),
    ("ZiFHWN", kheb),
    ("hCagbN", delmak),
    ("eIfDmg", prison),
    ("cGESPU", four_races),
    ("dfVkXe", sun_shield),
    ("ifPXJZ", nem),
    ("GfXiQh", bio_dome),
    ("DZgQfR", repository),
    ("LdiBCb", colonnade),
    ("VkXjdL", statues),
    ("RdmDVN", crystal_skull),
    ("hTYkRP", rider),
    ("ChGEkD", drowned_gate),
    ("deULcb", palace),
    ("JgMYVm", greek_temple),
];

/// P7J-989's, as the show has it: a leaning cone of slanted stripes, broad at its top.
fn stripes(b: &mut Pen) {
    for i in 0..6 {
        let t = f64::from(i) / 5.0;
        let y = 8.0 + 84.0 * t;
        let h = 34.0 - 25.0 * t;
        let x = 46.0 + 10.0 * t;
        let rise = h * 0.14;
        b.area(&[[x - h, y - 4.9 + rise], [x + h, y - 4.9 - rise], [x + h * 0.93, y + 4.9 - rise], [x - h * 0.93, y + 4.9 + rise]]);
    }
    b.lean = Some(10.0);
}
/// Cimmeria: Thor's Hammer guards its gate.
fn hammer(b: &mut Pen) {
    b.area(&[[14.0, 52.0], [86.0, 52.0], [86.0, 74.0], [62.0, 82.0], [50.0, 96.0], [38.0, 82.0], [14.0, 74.0]]);
    b.area(&[[42.0, 54.0], [44.0, 22.0], [56.0, 22.0], [58.0, 54.0]]);
    b.hoop([50.0, 10.0], 10.0, 8.0);
}
/// The Icarus planet: a wing, and the sun too near.
fn icarus(b: &mut Pen) {
    for (a, long) in [(-100.0, 86.0), (-60.0, 98.0), (-20.0, 80.0)] {
        let foot = at([12.0, 96.0], 28.0, a);
        let tip = at([12.0, 96.0], long, a);
        b.area(&[at(foot, 6.5, a - 90.0), at(tip, 12.0, a - 90.0), at(tip, 12.0, a + 90.0), at(foot, 6.5, a + 90.0)]);
    }
    b.disc([12.0, 96.0], 12.0);
    b.disc([92.0, -12.0], 15.0);
}
/// Dakara: the temple that holds the Ancients' weapon.
fn dakara(b: &mut Pen) {
    b.area(&[[0.0, 104.0], [12.0, 84.0], [88.0, 84.0], [100.0, 104.0]]);
    b.area(&[[26.0, 73.0], [34.0, 54.0], [66.0, 54.0], [74.0, 73.0]]);
    b.disc([50.0, 32.0], 10.0);
    b.arc([50.0, 40.0], 42.0, -165.0, -15.0);
}
/// Edora: the fire rain.
fn fire_rain(b: &mut Pen) {
    b.line(&[[2.0, 94.0], [98.0, 94.0]]);
    for p in [[22.0, 68.0], [56.0, 50.0], [84.0, 72.0]] {
        b.disc(p, 9.0);
        b.put(vec![at(p, 6.0, -62.0), at(p, 44.0, -62.0)], 0, [11.0, 8.0]);
    }
}
/// Khonsu's planet: the moon's god, his pyramid.
fn khonsu(b: &mut Pen) {
    b.crescent([50.0, 60.0], 46.0, -90.0, 0.3);
    b.area(&[[30.0, 58.0], [50.0, 22.0], [70.0, 58.0]]);
}
/// Hathor's planet: her horns and the disc between them, over her ship.
fn hathor(b: &mut Pen) {
    b.area(&[[16.0, 98.0], [36.0, 70.0], [64.0, 70.0], [84.0, 98.0]]);
    b.disc([50.0, 30.0], 12.0);
    b.curve_of(&[[16.0, 2.0], [22.0, 38.0], [50.0, 56.0], [78.0, 38.0], [84.0, 2.0]], 0, [8.5, 8.5]);
}
/// The Land of Light: half of it dark, half light.
fn land_of_light(b: &mut Pen) {
    b.area(&arc_at([44.0, 50.0], 34.0, 90.0, 270.0, 16));
    b.arc_of([55.0, 50.0], 30.0, [-90.0, 90.0], 0, 8.5);
    for a in [-45.0, 0.0, 45.0] {
        b.ray([55.0, 50.0], 42.0, 60.0, a);
    }
}
/// Latona: the Sentinel.
fn sentinel(b: &mut Pen) {
    b.area(&[[40.0, 46.0], [60.0, 46.0], [68.0, 92.0], [32.0, 92.0]]);
    b.hoop([50.0, 18.0], 14.0, 9.0);
    b.line(&[[6.0, 108.0], [94.0, 108.0]]);
    for s in SIDES {
        b.line(&[[50.0 + s * 42.0, 86.0], [50.0 + s * 42.0, 40.0]]);
    }
}
/// Madrona: the Touchstone, which keeps its weather fair.
fn touchstone(b: &mut Pen) {
    b.area(&[[50.0, 2.0], [70.0, 26.0], [50.0, 52.0], [30.0, 26.0]]);
    b.arc([50.0, 26.0], 42.0, 20.0, 160.0);
    b.line(&[[12.0, 104.0], [50.0, 94.0], [88.0, 104.0]]);
}
/// M4C-862: the beings of light over its moon.
fn fireflies(b: &mut Pen) {
    b.half([50.0, 100.0], 34.0, true);
    b.disc([22.0, 44.0], 7.0);
    b.disc([78.0, 50.0], 7.0);
    b.disc(C, 8.0);
    b.disc([36.0, 18.0], 7.5);
    b.disc([66.0, 20.0], 9.0);
}
/// The Nox: their wood, and what flies over it.
fn nox(b: &mut Pen) {
    b.area(&[[50.0, 20.0], [72.0, 50.0], [28.0, 50.0]]);
    b.area(&[[36.0, 61.0], [64.0, 61.0], [84.0, 90.0], [16.0, 90.0]]);
    b.line_of(&[[50.0, 100.0], [50.0, 120.0]], 0, 11.0);
    b.line(&[[62.0, -6.0], [78.0, -8.0], [88.0, 6.0], [98.0, -8.0], [114.0, -6.0]]);
}
/// P2X-338: the ziggurat in the heat.
fn ziggurat(b: &mut Pen) {
    b.area(&[[4.0, 96.0], [4.0, 78.0], [20.0, 78.0], [20.0, 62.0], [36.0, 62.0], [36.0, 46.0], [64.0, 46.0], [64.0, 62.0], [80.0, 62.0], [80.0, 78.0], [96.0, 78.0], [96.0, 96.0]]);
    b.disc([50.0, 22.0], 11.0);
    for s in SIDES {
        b.line_of(&[[50.0 + s * 20.0, 22.0], [50.0 + s * 38.0, 22.0]], 0, 8.0);
    }
}
/// P3W-451: the black hole that draws the other sun in.
fn drawn_sun(b: &mut Pen) {
    b.disc([20.0, 26.0], 17.0);
    b.hoop([71.0, 66.0], 12.0, 8.5);
    b.curve_of(&[[34.0, 30.0], [66.0, 28.0], [96.0, 44.0], [104.0, 72.0], [86.0, 100.0], [56.0, 96.0]], 0, [14.0, 8.0]);
}
/// P3X-888: where the Goa'uld come from, in its waters.
fn symbiote(b: &mut Pen) {
    b.put(vec![[14.0, 58.0], [22.0, 44.0], [34.0, 40.0], [46.0, 48.0], [56.0, 56.0], [68.0, 52.0], [76.0, 38.0], [74.0, 24.0]], 0, [8.0, 12.0]);
    b.tri([71.0, 18.0], 15.0, -110.0);
    b.curve(&wavy(88.0, 5.0));
}
/// P4X-639: its sun flares up over the pillars that turn time back.
fn time_loop(b: &mut Pen) {
    b.disc([50.0, 46.0], 13.0);
    for s in SIDES {
        b.curve_of(&[[50.0 + s * 22.0, 40.0], [50.0 + s * 34.0, 22.0], [50.0 + s * 22.0, 8.0], [50.0 + s * 8.0, 18.0]], 0, [8.0, 11.0]);
        b.area(&[[50.0 + s * 28.0, 62.0], [50.0 + s * 44.0, 62.0], [50.0 + s * 46.0, 100.0], [50.0 + s * 26.0, 100.0]]);
    }
}
/// P9G-844: the Sodan's gate in their mountains.
fn sodan(b: &mut Pen) {
    b.area(&[[2.0, 96.0], [26.0, 34.0], [44.0, 96.0]]);
    b.area(&[[56.0, 96.0], [74.0, 34.0], [98.0, 96.0]]);
    b.hoop([50.0, 22.0], 14.0, 9.0);
}
/// Camelot: the sword in its stone.
fn sword(b: &mut Pen) {
    b.area(&[[2.0, 104.0], [16.0, 76.0], [40.0, 70.0], [82.0, 78.0], [98.0, 104.0]]);
    b.area(&[[41.0, 26.0], [59.0, 26.0], [55.0, 80.0], [45.0, 80.0]]);
    b.curve(&[[18.0, 12.0], [32.0, 24.0], [50.0, 28.0], [68.0, 24.0], [82.0, 12.0]]);
    b.disc([50.0, 0.0], 10.0);
    b.lean = Some(9.0);
}
/// Proclarush Taonas, lost in fire.
fn lost_in_fire(b: &mut Pen) {
    b.area(&[[0.0, 104.0], [34.0, 60.0], [50.0, 70.0], [66.0, 60.0], [100.0, 104.0]]);
    b.hoop([50.0, 32.0], 13.0, 9.0);
    for s in SIDES {
        b.line(&[[50.0 + s * 28.0, 44.0], [50.0 + s * 40.0, 24.0], [50.0 + s * 28.0, 0.0]]);
    }
}
/// PJ2-445: its round houses and the plant they live by.
fn domes(b: &mut Pen) {
    b.half([14.0, 92.0], 30.0, true);
    b.half([92.0, 92.0], 24.0, true);
    b.line(&[[56.0, 92.0], [56.0, 30.0]]);
    b.hoop([56.0, 12.0], 13.0, 9.0);
}
/// The utopian planet: the arch on the precipice, to the moon.
fn arch_to_the_moon(b: &mut Pen) {
    b.area(&[[-4.0, 78.0], [66.0, 78.0], [48.0, 108.0], [-4.0, 108.0]]);
    b.line(&[[10.0, 66.0], [10.0, 36.0], [30.0, 18.0], [50.0, 36.0], [50.0, 66.0]]);
    b.disc([88.0, 14.0], 15.0);
}
/// Vorash, gone with its sun.
fn burst_sun(b: &mut Pen) {
    b.disc(C, 9.0);
    for i in 0..7 {
        let a = -90.0 + f64::from(i) * 51.43;
        let p = at(C, 36.0, a);
        b.area(&[at(p, 16.0, a), at(p, 9.0, a + 95.0), at(p, 15.0, a + 180.0), at(p, 7.5, a - 90.0)]);
    }
}
/// Vyus: an airship over the town.
fn airship(b: &mut Pen) {
    b.oval([50.0, 20.0], [36.0, 14.0]);
    b.area(&[[40.0, 42.0], [60.0, 42.0], [57.0, 50.0], [43.0, 50.0]]);
    for (x, top) in [(18.0, 72.0), (50.0, 62.0), (82.0, 78.0)] {
        b.area(&[[x - 10.0, 100.0], [x - 10.0, top], [x + 10.0, top], [x + 10.0, 100.0]]);
    }
}
/// Tartarus: its chasms, and what Anubis made below.
fn chasm(b: &mut Pen) {
    b.area(&[[0.0, 34.0], [38.0, 34.0], [26.0, 54.0], [42.0, 72.0], [32.0, 100.0], [0.0, 100.0]]);
    b.area(&[[54.0, 34.0], [100.0, 34.0], [100.0, 100.0], [48.0, 100.0], [58.0, 72.0], [42.0, 54.0]]);
    b.mark(Mark::Peak, [46.0, 14.0], 1.2);
}
/// Vis Uban: the last city of the Ancients, never finished.
fn unfinished_city(b: &mut Pen) {
    b.area(&[[32.0, 96.0], [32.0, 52.0], [41.0, 52.0], [41.0, 14.0], [59.0, 20.0], [59.0, 52.0], [68.0, 52.0], [68.0, 96.0]]);
    b.area(&[[2.0, 96.0], [2.0, 58.0], [21.0, 66.0], [21.0, 96.0]]);
    b.area(&[[79.0, 96.0], [79.0, 82.0], [98.0, 74.0], [98.0, 96.0]]);
    b.block([84.0, 34.0], 9.5);
}
/// Kheb: the temple's flame.
fn kheb(b: &mut Pen) {
    b.half([50.0, 64.0], 34.0, false);
    b.area(&[[50.0, 0.0], [62.0, 24.0], [60.0, 42.0], [50.0, 50.0], [40.0, 42.0], [38.0, 24.0]]);
    for s in SIDES {
        b.line(&[[50.0 + s * 52.0, 100.0], [50.0 + s * 52.0, 30.0]]);
    }
}
/// Delmak, and Ne'tu, the burning moon.
fn delmak(b: &mut Pen) {
    b.disc([36.0, 62.0], 32.0);
    b.hoop([82.0, 20.0], 11.0, 8.5);
    for a in [-120.0, -60.0, 0.0] {
        b.ray([82.0, 20.0], 30.0, 46.0, a);
    }
}
/// Hadante: the prison, under its stone.
fn prison(b: &mut Pen) {
    vault(b);
    for x in [35.0, 50.0, 65.0] {
        b.line_of(&[[x, 50.0], [x, 92.0]], 0, 8.0);
    }
}
/// Heliopolis: where four races met.
fn four_races(b: &mut Pen) {
    b.hoop(C, 19.0, 9.0);
    b.tri([50.0, 8.0], 13.0, -90.0);
    b.disc([92.0, 50.0], 10.0);
    b.half([50.0, 90.0], 14.0, false);
    b.block([8.0, 50.0], 9.0);
}
/// Jamala's planet: the shield under its sun.
fn sun_shield(b: &mut Pen) {
    b.disc([50.0, 12.0], 12.0);
    b.arc([50.0, 92.0], 54.0, -150.0, -30.0);
    b.line(&[[10.0, 84.0], [34.0, 104.0], [50.0, 72.0], [66.0, 104.0], [90.0, 84.0]]);
}
/// Nem's planet: he who lives in its sea.
fn nem(b: &mut Pen) {
    fish(b, [50.0, 36.0], 1.0);
    b.curve(&wavy(69.0, 5.0));
    b.curve(&wavy(96.0, 5.0));
}
/// P3R-118: a town under a dome, in the ice.
fn bio_dome(b: &mut Pen) {
    b.arc([50.0, 80.0], 46.0, -180.0, 0.0);
    b.line(&[[0.0, 106.0], [100.0, 106.0]]);
    for (x, top) in [(29.0, 64.0), (50.0, 54.0), (71.0, 68.0)] {
        b.area(&[[x - 6.5, 84.0], [x - 6.5, top], [x + 6.5, top], [x + 6.5, 84.0]]);
    }
    b.tri([50.0, 6.0], 12.0, 90.0);
}
/// P3R-272: the room that holds the knowledge of the Ancients.
fn repository(b: &mut Pen) {
    b.looped(&[[14.0, 6.0], [86.0, 6.0], [94.0, 94.0], [6.0, 94.0]], 9.0);
    b.hoop([50.0, 46.0], 17.0, 9.0);
    b.line_of(&[[34.0, 78.0], [66.0, 78.0]], 0, 8.0);
}
/// P3X-439: a colonnade of the Ancients, its heads gone.
fn colonnade(b: &mut Pen) {
    for (x, top) in [(10.0, 40.0), (36.0, 22.0), (62.0, 34.0), (88.0, 12.0)] {
        b.area(&[[x - 8.0, 90.0], [x - 8.0, top + 7.0], [x + 8.0, top - 5.0], [x + 8.0, 90.0]]);
    }
    b.line(&[[0.0, 110.0], [98.0, 110.0]]);
}
/// P4X-347: the great statues along its sea.
fn statues(b: &mut Pen) {
    for (x, y) in [(16.0, 20.0), (50.0, 12.0), (84.0, 20.0)] {
        b.disc([x, y], 8.5);
        b.area(&[[x - 7.0, y + 14.0], [x + 7.0, y + 14.0], [x + 11.0, 76.0], [x - 11.0, 76.0]]);
    }
    b.curve(&wavy(95.0, 5.0));
}
/// P7X-377: the crystal skull in its great pyramid.
fn crystal_skull(b: &mut Pen) {
    b.looped(&[[50.0, 2.0], [98.0, 92.0], [2.0, 92.0]], 9.0);
    b.area(&[[50.0, 42.0], [61.0, 53.0], [57.0, 74.0], [43.0, 74.0], [39.0, 53.0]]);
}
/// The Shavadai: their riders.
fn rider(b: &mut Pen) {
    b.line_of(&[[14.0, 58.0], [78.0, 54.0], [94.0, 28.0], [112.0, 37.0]], 0, 11.0);
    b.ended(&[[20.0, 58.0], [6.0, 94.0]], 2);
    b.ended(&[[26.0, 58.0], [33.0, 94.0]], 2);
    b.ended(&[[74.0, 56.0], [68.0, 94.0]], 2);
    b.ended(&[[78.0, 54.0], [100.0, 90.0]], 2);
    b.line_of(&[[52.0, 56.0], [49.0, 24.0]], 0, 11.0);
    b.disc([48.0, 6.0], 10.0);
}
/// The water that lives: its gate lies under it.
fn drowned_gate(b: &mut Pen) {
    b.curve(&wavy(8.0, 5.0));
    b.hoop([50.0, 64.0], 28.0, 10.0);
    b.disc([50.0, 64.0], 8.0);
}
/// Yu's homeworld: his palace.
fn palace(b: &mut Pen) {
    b.area(&[[0.0, 34.0], [18.0, 32.0], [40.0, 10.0], [60.0, 10.0], [82.0, 32.0], [100.0, 34.0], [84.0, 46.0], [16.0, 46.0]]);
    b.area(&[[10.0, 72.0], [26.0, 58.0], [74.0, 58.0], [90.0, 72.0]]);
    b.disc([50.0, -8.0], 8.0);
    for x in [20.0, 50.0, 80.0] {
        b.line_of(&[[x, 82.0], [x, 108.0]], 0, 10.0);
    }
}
/// Argos: they build as the Greeks did.
fn greek_temple(b: &mut Pen) {
    b.area(&[[2.0, 30.0], [50.0, 4.0], [98.0, 30.0]]);
    for x in [14.0, 38.0, 62.0, 86.0] {
        b.line_of(&[[x, 40.0], [x, 80.0]], 0, 9.0);
    }
    b.line(&[[0.0, 94.0], [100.0, 94.0]]);
}
