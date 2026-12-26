//! The numbers as its tab has them, each with the ends of its bar: the tunnel's, in today's four groups, by today's names; those of the lines one is drawn out
//! into, and of the place behind the water.
use desk::saved::Way;
use draw::through::Look;
use sim::trip::{Lines, WormholeParams};

pub struct Row {
    /// Its place among its own: the trip's (`WormholeParams::KEYS`), the lines' (`lines_of`), the place's (`place_of`).
    pub at: usize,
    pub name: &'static str,
    pub ends: [f64; 2],
    pub step: f64,
    pub unit: &'static str,
    /// What it says at 0.
    pub none: Option<&'static str>,
}
const fn row(at: usize, name: &'static str, ends: [f64; 2], step: f64, unit: &'static str) -> Row {
    Row { at, name, ends, step, unit, none: None }
}
const fn none(r: Row, says: &'static str) -> Row {
    Row { none: Some(says), ..r }
}
impl Row {
    /// So far along its bar, on its steps.
    pub fn at_share(&self, share: f64) -> f64 {
        let v = self.ends[0] + share.clamp(0.0, 1.0) * (self.ends[1] - self.ends[0]);
        ((v / self.step).round() * self.step).clamp(self.ends[0], self.ends[1])
    }
    pub fn share(&self, v: f64) -> f64 {
        ((v - self.ends[0]) / (self.ends[1] - self.ends[0])).clamp(0.0, 1.0)
    }
    pub fn said(&self, v: f64) -> String {
        match self.none.filter(|_| v == 0.0) {
            Some(n) => n.into(),
            None => {
                // (No more figures than its steps have.)
                let figures = (0..4).find(|k| (self.step * 10f64.powi(*k)).fract().abs() < 1e-9).unwrap_or(3) as usize;
                format!("{v:.figures$}{}", self.unit)
            }
        }
    }
    /// The same beside its bar, where there is room for no more: its radii left out, told as it is pointed at.
    pub fn short(&self, v: f64) -> String {
        let said = self.said(v);
        said.split_once(" radii").map_or(said.clone(), |(figure, _)| figure.into())
    }
}

pub const GROUPS: [(&str, &[Row]); 4] = [
    (
        "The tube",
        &[
            row(0, "Speed", [4.0, 40.0], 0.5, " radii/s"),
            row(1, "Shortest time in it", [2.0, 20.0], 0.5, " s"),
            row(2, "Longest", [4.0, 40.0], 0.5, " s"),
            row(3, "Sharpest bend", [6.0, 60.0], 1.0, " radii"),
            row(4, "Straight between", [0.0, 400.0], 5.0, " radii"),
            row(5, "Its own sway", [0.0, 3.0], 0.05, " radii"),
            row(6, "Its sway, how long", [15.0, 120.0], 1.0, " radii"),
            row(7, "The eye turns after", [0.05, 1.5], 0.01, " s"),
            row(8, "Leans into a bend", [0.0, 45.0], 1.0, "°"),
            row(9, "Trembles", [0.0, 1.0], 0.05, "°"),
            row(10, "Width of the view", [35.0, 100.0], 1.0, "°"),
        ],
    ),
    (
        "The bands of light",
        &[
            row(11, "Between two, least", [0.67, 4.0], 0.01, " s"),
            row(12, "Between two, most", [0.7, 6.0], 0.05, " s"),
            row(13, "How bright", [0.0, 2.5], 0.05, ""),
            row(14, "How long", [0.3, 5.0], 0.05, " radii"),
            row(15, "Coming at you", [2.0, 30.0], 0.5, " radii/s"),
            row(16, "Overtaking you", [2.0, 30.0], 0.5, " radii/s"),
        ],
    ),
    (
        "The stars and the blue bands",
        &[
            none(row(23, "The first star", [0.0, 20.0], 0.1, " s"), "never"),
            row(24, "How fast they close", [0.5, 2.0], 0.05, " ×"),
            row(25, "How bright they are", [0.0, 2.0], 0.05, ""),
            row(26, "How thick", [0.4, 2.5], 0.05, " ×"),
            none(row(27, "Streaming on", [0.0, 2.0], 0.05, " ×"), "none"),
            row(28, "The bands last", [1.0, 15.0], 0.5, " s"),
            row(29, "Its bends meanwhile", [1.0, 4.0], 0.05, " ×"),
            row(30, "How wide they are", [0.2, 2.5], 0.05, " ×"),
            row(31, "How bright the bands", [0.0, 2.5], 0.05, ""),
            row(32, "How pale a blue", [0.0, 1.0], 0.05, ""),
            row(33, "Once more after", [5.0, 60.0], 1.0, " s"),
            row(34, "Straight round them", [0.0, 1.0], 0.05, ""),
        ],
    ),
    (
        "The wall",
        &[
            row(17, "Its own glow", [0.0, 1.5], 0.01, ""),
            row(18, "How thick it is", [0.1, 1.0], 0.01, ""),
            row(19, "Its folds across", [0.5, 5.0], 0.1, " ×"),
            row(20, "Drawn out by speed", [0.0, 0.12], 0.002, " s"),
            row(21, "The stars outside", [0.0, 2.5], 0.05, ""),
            none(row(22, "Specks rushing past", [0.0, 2.0], 0.05, ""), "none"),
        ],
    ),
];

pub const INTO: (&str, &[Row]) = (
    "Drawn out into lines",
    &[row(0, "They begin at", [-1.0, 0.5], 0.05, " s"), row(1, "All is lines at", [0.3, 3.0], 0.05, " s"), row(2, "They thin from", [0.3, 3.0], 0.05, " s"), row(3, "They are gone at", [0.5, 4.0], 0.05, " s")],
);
pub fn lines_of(l: &Lines) -> [f64; 4] {
    [l.begins, l.all, l.thin, l.gone]
}
pub fn lines_with(l: &Lines, at: usize, v: f64) -> Lines {
    let mut all = lines_of(l);
    all[at] = v;
    let [begins, all, thin, gone] = all;
    Lines { begins, all, thin, gone }
}
pub const PLACE: (&str, &[Row]) = (
    "The place behind the water",
    &[
        row(0, "Its streaks deepen it", [0.0, 1.0], 0.01, ""),
        row(1, "Its light brightens it", [0.0, 1.0], 0.01, ""),
        row(2, "Over whoever is in it", [0.0, 1.0], 0.01, ""),
        row(3, "The water, edge on", [0.0, 3.0], 0.05, ""),
    ],
);
pub fn place_of(l: &Look) -> [f64; 4] {
    // (As they were written, not as a card holds them: 0.62, not 0.6200000047.)
    [l.deepens, l.brightens, l.over_him, l.edge].map(|v| (f64::from(v) * 1e4).round() / 1e4)
}
pub fn place_with(l: &Look, at: usize, v: f64) -> Look {
    let mut l = *l;
    *[&mut l.deepens, &mut l.brightens, &mut l.over_him, &mut l.edge][at] = v as f32;
    l
}
/// Its colours, as the screen shows them.
pub const COLOURS: [&str; 4] = ["Its own", "Its streaks", "Its light", "The water's back"];
pub fn colour_of(l: &Look, at: usize) -> [u8; 3] {
    [l.pale, l.streak, l.bright, l.back][at].map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
}
pub fn colour_with(l: &Look, at: usize, to: [u8; 3]) -> Look {
    let mut l = *l;
    *[&mut l.pale, &mut l.streak, &mut l.bright, &mut l.back][at] = to.map(|v| f32::from(v) / 255.0);
    l
}

/// The numbers with one of them so.
pub fn with(p: &WormholeParams, at: usize, v: f64) -> WormholeParams {
    let mut all = p.values();
    all[at] = v;
    WormholeParams::from_values(&all).unwrap_or(*p)
}

/// Each of them between the ends of its bar.
pub fn within(way: Way) -> Way {
    let on = |r: &Row, v: f64| v.clamp(r.ends[0], r.ends[1]);
    let tunnel = GROUPS.iter().flat_map(|g| g.1);
    Way {
        numbers: tunnel.fold(way.numbers, |p, r| with(&p, r.at, on(r, p.values()[r.at]))),
        lines: INTO.1.iter().fold(way.lines, |l, r| lines_with(&l, r.at, on(r, lines_of(&l)[r.at]))),
        look: PLACE.1.iter().fold(way.look, |l, r| if on(r, place_of(&l)[r.at]) == place_of(&l)[r.at] { l } else { place_with(&l, r.at, on(r, place_of(&l)[r.at])) }),
    }
}

#[cfg(test)]
mod tests {
    use sim::trip::WORMHOLE;

    use super::*;

    /// What the owner saved is on its bars: a file written by hand past an end is caught here.
    #[test]
    fn what_is_saved_is_within_its_bars() {
        let game = desk::saved::way();
        assert_eq!(within(game), game);
        let mut past = game;
        (past.numbers.speed, past.lines.all, past.look.edge) = (400.0, 0.0, 9.0);
        let on = within(past);
        assert_eq!((on.numbers.speed, on.lines.all, on.look.edge, on.look.pale), (40.0, 0.3, 3.0, game.look.pale));
    }

    /// Every number of the trip has its row, once; the game's own lie on its bar.
    #[test]
    fn each_number_has_its_row() {
        let all = WORMHOLE.values();
        let mut rows: Vec<&Row> = GROUPS.iter().flat_map(|g| g.1).collect();
        rows.sort_by_key(|r| r.at);
        assert_eq!(rows.iter().map(|r| r.at).collect::<Vec<_>>(), (0..WormholeParams::KEYS.len()).collect::<Vec<_>>());
        for r in rows {
            let v = all[r.at];
            assert!((r.at_share(r.share(v)) - v).abs() < 1e-9, "{} {v}", r.name);
            assert!([v, r.ends[0], r.ends[1]].iter().all(|v| r.short(*v).len() <= 7), "{}: too long to be told beside its bar", r.name);
            let to = r.at_share(0.8);
            let other = with(&WORMHOLE, r.at, to).values();
            assert!(other[r.at] == to && (0..all.len()).all(|k| k == r.at || other[k] == all[k]), "{}", r.name);
        }
        // (The lines' and the place's own: each where its bar has it, and moved alone.)
        let (lines, look) = (sim::trip::LINES, draw::through::LOOK);
        for (rows, now) in [(INTO.1, lines_of(&lines)), (PLACE.1, place_of(&look))] {
            assert_eq!(rows.iter().map(|r| r.at).collect::<Vec<_>>(), [0, 1, 2, 3]);
            rows.iter().for_each(|r| assert!((r.at_share(r.share(now[r.at])) - now[r.at]).abs() < 1e-6, "{} {}", r.name, now[r.at]));
        }
        let (l, p) = (lines_with(&lines, 1, 2.0), place_with(&look, 2, 0.5));
        assert_eq!((l.all, l.begins, l.gone, p.over_him, p.edge, p.pale), (2.0, lines.begins, lines.gone, 0.5, look.edge, look.pale));
        let c = colour_with(&look, 3, [10, 20, 30]);
        assert_eq!((colour_of(&c, 3), c.pale, c.bright), ([10, 20, 30], look.pale, look.bright));
        assert_eq!((GROUPS[2].1[0].said(0.0), GROUPS[2].1[0].said(5.0), GROUPS[3].1[3].said(0.018)), ("never".into(), "5.0 s".into(), "0.018 s".to_string()));
    }
}
