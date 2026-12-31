//! Each tree's bend as the card is told it (docs/seeded-trees-plan/10, phase 4; its rules: `world::bend`): worked out a tile at a time where its trees
//! are made, the same for its near models and its far pictures, then kept with them; turned as they are when the chart is laid anew. With them where each
//! near tree stands on the chart, which a beat asks of thousands of them.
use world::bend::Bend;
use world::moment::Chart;
use world::patch::trees::Tile;
use world::woods::Standing;

/// A bend on the card (`draw::trees::BEND`): its tip's offset over its height along x and z; the way its wind blows to, whole degrees, and how much
/// its windward side is shorn, under 1, as one number (none: 0); its height, m, put in as it is drawn (`tall`).
pub fn told(b: &Bend) -> [f32; 4] {
    let shorn = if b.shorn > 0.0 && b.lee != [0.0; 2] {
        let degrees = b.lee[1].atan2(b.lee[0]).to_degrees().rem_euclid(360.0).floor() % 360.0;
        degrees + b.shorn.clamp(0.001, 0.99)
    } else {
        0.0
    };
    [(b.way[0] * b.tan) as f32, (b.way[1] * b.tan) as f32, shorn as f32, 0.0]
}
/// As it is drawn: its height, m; upright where it lies (a fallen one is laid, not bent).
pub fn tall(b: [f32; 4], height: f64, lies: bool) -> [f32; 4] {
    if lies { draw::trees::BEND } else { [b[0], b[1], b[2], height as f32] }
}
/// Turned by `m` (`Chart::moved`: its cos and sin; its move does nothing to a way).
pub fn turned(b: [f32; 4], m: [f64; 4]) -> [f32; 4] {
    if m[..2] == [1.0, 0.0] {
        return b;
    }
    let [c, s] = [m[0] as f32, m[1] as f32];
    let shorn = if b[2] > 0.0 {
        let by = (m[1].atan2(m[0]).to_degrees() as f32).round();
        (b[2].floor() + by).rem_euclid(360.0) + b[2].fract()
    } else {
        0.0
    };
    [c * b[0] - s * b[1], s * b[0] + c * b[1], shorn, b[3]]
}

/// A near tile's trees on a chart, each in its tile's order: its bend, told; where its foot is (x, z, m) and its ground's slope along them
/// (`Standing::on`).
#[derive(Default)]
pub struct Stands {
    pub bends: Vec<[f32; 4]>,
    pub on: Vec<[f64; 4]>,
}
/// Where its `k`th tree `t` stands on `chart` and its ground's slope: as kept, or worked out where nothing is.
pub fn at(kept: Option<&Stands>, (k, t): (usize, &Standing), p: &world::worlds::Placed, chart: &Chart) -> ([f64; 2], [f64; 2]) {
    kept.and_then(|s| s.on.get(k)).map_or_else(|| t.on(p, chart), |o| ([o[0], o[1]], [o[2], o[3]]))
}
/// And its bend, as tall as it stands, m; none where it lies.
pub fn bend(kept: Option<&Stands>, k: usize, height: f64, lies: bool) -> [f32; 4] {
    kept.and_then(|s| s.bends.get(k)).map_or(draw::trees::BEND, |b| tall(*b, height, lies))
}
/// The near tiles', each with the chart it was worked out on; room from the start for as many as the woods keep, so that no frame asks for it.
pub struct Bent {
    kept: Vec<(Tile, Chart, [f64; 2], Stands)>,
}
impl Default for Bent {
    fn default() -> Bent {
        Bent { kept: Vec::with_capacity(world::woods::KEPT + 1) }
    }
}
/// A tile's trees on `chart` (`world::bend::tile`), told; the tile's middle on it.
pub fn of_tile(p: &world::worlds::Placed, chart: &Chart, t: Tile, trees: &[Standing]) -> (Stands, [f64; 2]) {
    use world::patch::trees::TILE;
    let bends = world::bend::tile(&world::bend::Here::of(p), p, chart, t, trees, |_| false).iter().map(told).collect();
    let on = trees.iter().map(|s| s.on(p, chart)).map(|([x, z], [a, b])| [x, z, a, b]).collect();
    let mid = |v: i32| f64::from(v * TILE + TILE / 2);
    (Stands { bends, on }, chart.flat(p.globe.from_map(p.lattice.way(t.face, mid(t.i), mid(t.j))), p.globe.radius))
}

/// A tree's place and its ground's slope (`Stands::on`), moved by `m`.
fn moved([x, z, a, b]: [f64; 4], m: [f64; 4]) -> [f64; 4] {
    let [x, z] = world::moment::moved_by(&m, [x, z]);
    [x, z, m[0] * a - m[1] * b, m[1] * a + m[0] * b]
}

impl Bent {
    /// A tile's, worked out on `chart`, round `middle` (x, z on it, m).
    pub fn put(&mut self, t: Tile, chart: Chart, middle: [f64; 2], stands: Stands) {
        self.kept.retain(|k| k.0 != t);
        self.kept.push((t, chart, middle, stands));
    }
    pub fn has(&self, t: Tile) -> bool {
        self.kept.iter().any(|k| k.0 == t)
    }
    /// Those of tiles not among `held` forgotten.
    pub fn keep(&mut self, held: impl Fn(Tile) -> bool) {
        self.kept.retain(|k| held(k.0));
    }
    /// A tile's, on the chart now (turned once if it was laid anew since: `turn`), or none.
    pub fn of(&mut self, t: Tile, now: &Chart, radius: f64) -> Option<&Stands> {
        let (_, chart, middle, stands) = self.kept.iter_mut().find(|k| k.0 == t)?;
        if chart != now {
            let m = now.moved(chart, *middle, radius);
            stands.bends.iter_mut().for_each(|b| *b = turned(*b, m));
            stands.on.iter_mut().for_each(|o| *o = moved(*o, m));
            *middle = world::moment::moved_by(&m, *middle);
            *chart = *now;
        }
        Some(stands)
    }
}
/// The young tree a dead one `t` bears (`lain::nursed`: which, where, how big), its share of the dither (from, to): upright, its slope none.
pub(crate) fn nursling(t: &Standing, (young, at, big): (usize, [f64; 3], f64), from: f64, to: f64) -> draw::trees::Stood {
    let how2 = [0.0, if t.south { 1.0 } else { 0.0 }, 0.0, 0.0];
    let (place, how) = ([at[0] as f32, at[1] as f32, at[2] as f32, big as f32], [t.turn as f32, t.light as f32, from as f32, to as f32]);
    draw::trees::Stood { place, how, how2, which: young as u32, bend: draw::trees::BEND }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bend told keeps its way, its wind's and its shorn share; turned a quarter round, all of it turns.
    #[test]
    fn a_bend_is_told_and_turned() {
        let b = Bend { way: [0.6, 0.8], tan: 0.5, shorn: 0.42, lee: [0.0, 1.0] };
        let t = told(&b);
        assert!((t[0] - 0.3).abs() < 1e-6 && (t[1] - 0.4).abs() < 1e-6, "{t:?}");
        assert!((t[2].floor() - 90.0).abs() < 0.5 && (t[2].fract() - 0.42).abs() < 1e-3, "{t:?}");
        let q = turned(t, [0.0, 1.0, 5.0, 5.0]);
        assert!((q[0] + 0.4).abs() < 1e-6 && (q[1] - 0.3).abs() < 1e-6, "{q:?}");
        assert!((q[2].floor() - 180.0).abs() < 0.5 && (q[2].fract() - 0.42).abs() < 1e-3, "{q:?}");
        // (Its place and its slope with it.)
        assert_eq!(moved([2.0, 1.0, 0.1, 0.3], [0.0, 1.0, 5.0, 5.0]), [4.0, 7.0, -0.3, 0.1]);
        assert_eq!(told(&Bend { shorn: 0.0, ..b })[2], 0.0);
        assert_eq!(tall(t, 20.0, true), draw::trees::BEND);
        assert_eq!(tall(t, 20.0, false)[3], 20.0);
    }
}
