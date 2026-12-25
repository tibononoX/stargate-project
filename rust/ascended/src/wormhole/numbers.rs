//! The tunnel's numbers as its tab has them: in today's four groups, by today's names, each with the ends of its bar.
use sim::trip::WormholeParams;

pub struct Row {
    /// Its place among the trip's numbers (`WormholeParams::KEYS`).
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
            row(29, "Its bends meanwhile", [1.0, 4.0], 0.05, " × wider"),
            row(30, "How wide they are", [0.2, 2.5], 0.05, " ×"),
            row(31, "How bright the bands", [0.0, 2.5], 0.05, ""),
            row(32, "How pale a blue", [0.0, 1.0], 0.05, ""),
            row(33, "Once more after", [5.0, 60.0], 1.0, " s"),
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

/// The numbers with one of them so.
pub fn with(p: &WormholeParams, at: usize, v: f64) -> WormholeParams {
    let mut all = p.values();
    all[at] = v;
    WormholeParams::from_values(&all).unwrap_or(*p)
}

#[cfg(test)]
mod tests {
    use sim::trip::WORMHOLE;

    use super::*;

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
        assert_eq!((GROUPS[2].1[0].said(0.0), GROUPS[2].1[0].said(5.0), GROUPS[3].1[3].said(0.018)), ("never".into(), "5.0 s".into(), "0.018 s".to_string()));
    }
}
