//! A patch's measures in the Nature Viewer (docs/ascended-editor-plan/01-the-tree-viewer.md §2, "later"; the web's tree maker's standMeasures.ts):
//! how the world's own trees stand in the patch shown, in numbers: how many a hectare, by their ages; how evenly (Clark and Evans's R: the mean way
//! to the nearest tree over what chance gives, 1 by chance, over 1 evenly apart, under 1 in clumps); how many stand under a taller one's crown; how
//! many have their crown mostly in another's; how many have their own kind for nearest; and each species' count. The Rust woods have one storey:
//! "under others" is measured, not a storey of their own.
use ui::look;

/// A tree standing in the patch: where (m, from its middle), how far its crown reaches round it and how high its top is (m), its kind, its age (of
/// `forms::age::AGES`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    pub at: [f64; 2],
    pub reach: f64,
    pub top: f64,
    pub kind: usize,
    pub age: usize,
}

/// What is measured: trees a hectare, all, grown or older, ancient, dead; R of them all and of the living; of a hundred trees, those under a taller
/// one's crown, those whose crown is mostly in another's; of a hundred living, those whose nearest is their own kind, and what chance would give;
/// each kind's count, the most first; the hectares measured.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Measures {
    pub many: f64,
    pub grown: f64,
    pub ancient: f64,
    pub dead: f64,
    pub r: f64,
    pub living_r: f64,
    pub under: f64,
    pub stacked: f64,
    pub kin: f64,
    pub chance: f64,
    pub kinds: Vec<(usize, usize)>,
    pub hectares: f64,
}

/// The ages: grown is `AGES[2]`, ancient the fifth, the dead the last two.
const GROWN: usize = 2;
const ANCIENT: usize = 4;
fn dead(age: usize) -> bool {
    age >= 5
}
/// A crown so much in another's stands mostly in it.
const MOSTLY: f64 = 0.7;

/// How much of a smaller crown lies under a wider one, seen from above, their trunks so far apart, 0 to 1 (the web's `lapOf`).
pub fn lap_of(wide: f64, small: f64, d: f64) -> f64 {
    if d >= wide + small {
        return 0.0;
    }
    if d <= wide - small {
        return 1.0;
    }
    let a = ((d * d + small * small - wide * wide) / (2.0 * d * small)).clamp(-1.0, 1.0).acos();
    let b = ((d * d + wide * wide - small * small) / (2.0 * d * wide)).clamp(-1.0, 1.0).acos();
    (small * small * (a - (2.0 * a).sin() / 2.0) + wide * wide * (b - (2.0 * b).sin() / 2.0)) / (std::f64::consts::PI * small * small)
}

/// Each tree's nearest among `of` (its index there, how far), for those at least `rim` m inside the circle of `radius` (past it is not known).
fn nearest(of: &[Stand], radius: f64, rim: f64) -> Vec<(usize, Option<usize>, f64)> {
    let cell = 10.0;
    let key = |p: [f64; 2]| ((p[0] / cell).floor() as i64, (p[1] / cell).floor() as i64);
    let mut bins: std::collections::HashMap<(i64, i64), Vec<usize>> = std::collections::HashMap::new();
    for (k, s) in of.iter().enumerate() {
        bins.entry(key(s.at)).or_default().push(k);
    }
    let inner = |s: &Stand| s.at[0].hypot(s.at[1]) < radius - rim;
    of.iter()
        .enumerate()
        .filter(|(_, s)| inner(s))
        .map(|(k, s)| {
            let (i, j) = key(s.at);
            let (mut best, mut far) = (None, 25.0_f64);
            for a in -2..=2 {
                for b in -2..=2 {
                    for &o in bins.get(&(i + a, j + b)).map_or(&[][..], |v| &v[..]) {
                        let d = if o == k { f64::INFINITY } else { (of[o].at[0] - s.at[0]).hypot(of[o].at[1] - s.at[1]) };
                        if d < far {
                            (best, far) = (Some(o), d);
                        }
                    }
                }
            }
            (k, best, far)
        })
        .collect()
}

/// The measures of the trees standing in a circle of `radius` m.
pub fn measured(stands: &[Stand], radius: f64) -> Measures {
    let area = std::f64::consts::PI * radius * radius;
    let hectares = area / 1e4;
    let a_hectare = |n: usize| n as f64 / hectares.max(1e-9);
    let living: Vec<Stand> = stands.iter().filter(|s| !dead(s.age)).copied().collect();
    let evenness = |of: &[Stand]| {
        let near = nearest(of, radius, 15.0);
        if near.is_empty() { 0.0 } else { near.iter().map(|n| n.2).sum::<f64>() / near.len() as f64 * 2.0 * (of.len() as f64 / area).sqrt() }
    };
    let close = |s: &Stand, o: &Stand| (o.at[0] - s.at[0]).hypot(o.at[1] - s.at[1]);
    // (Within a crown's reach of the farthest, at most so many m.)
    let mut by: std::collections::HashMap<(i64, i64), Vec<usize>> = std::collections::HashMap::new();
    for (k, s) in stands.iter().enumerate() {
        by.entry(((s.at[0] / 20.0).floor() as i64, (s.at[1] / 20.0).floor() as i64)).or_default().push(k);
    }
    let round = |s: &Stand| {
        let (i, j) = ((s.at[0] / 20.0).floor() as i64, (s.at[1] / 20.0).floor() as i64);
        (-1..=1).flat_map(move |a| (-1..=1).map(move |b| (i + a, j + b))).flat_map(|c| by.get(&c).map_or(&[][..], |v| &v[..]).iter().copied())
    };
    let (mut under, mut stacked) = (0, 0);
    for (k, s) in stands.iter().enumerate() {
        let others = || round(s).filter(move |o| *o != k).map(|o| &stands[o]);
        under += usize::from(others().any(|o| o.top > s.top && close(s, o) < o.reach));
        stacked += usize::from(others().any(|o| o.reach >= s.reach && lap_of(o.reach, s.reach, close(s, o)) > MOSTLY));
    }
    let near = nearest(&living, radius, 15.0);
    let kin = near.iter().filter(|(k, best, _)| best.is_some_and(|b| living[b].kind == living[*k].kind)).count();
    let mut kinds: Vec<(usize, usize)> = Vec::new();
    for s in stands {
        match kinds.iter_mut().find(|(k, _)| *k == s.kind) {
            Some(c) => c.1 += 1,
            None => kinds.push((s.kind, 1)),
        }
    }
    kinds.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let shares = kinds.iter().map(|(kind, _)| living.iter().filter(|s| s.kind == *kind).count() as f64 / living.len().max(1) as f64);
    let per = |n: usize, of: usize| 100.0 * n as f64 / of.max(1) as f64;
    Measures {
        many: a_hectare(stands.len()),
        grown: a_hectare(stands.iter().filter(|s| s.age >= GROWN && !dead(s.age)).count()),
        ancient: a_hectare(stands.iter().filter(|s| s.age == ANCIENT).count()),
        dead: a_hectare(stands.iter().filter(|s| dead(s.age)).count()),
        r: evenness(stands),
        living_r: evenness(&living),
        under: per(under, stands.len()),
        stacked: per(stacked, stands.len()),
        kin: per(kin, near.len()),
        chance: 100.0 * shares.map(|v| v * v).sum::<f64>(),
        kinds,
        hectares,
    }
}

/// The trees of the world's own standing in a viewer's patch, as the forest stands them (`Flown::forest`): those within its reach of its middle,
/// whose models are grown; and how many wait for theirs.
pub fn stands_of(view: &crate::view::View) -> (Vec<Stand>, usize) {
    let (Some(o), Some(reach)) = (&view.orbit, view.reach) else { return (Vec::new(), 0) };
    let (place, chart) = (view.flown.over.place(), &view.flown.over.under.chart);
    let forest = view.flown.forest();
    let (mut out, mut waits) = (Vec::new(), 0);
    for (_, tile) in forest.tiles() {
        for t in tile {
            let ([x, z], _) = t.on(place, chart);
            let at = [x - o.middle[0], z - o.middle[1]];
            if at[0].hypot(at[1]) > reach {
                continue;
            }
            match forest.model(t.tree) {
                Some((_, m, _)) => out.push(Stand {
                    at,
                    reach: m.crown_size[0].max(m.crown_size[2]).max(0.0) * t.shape()[2] * t.size,
                    top: m.top * t.shape()[1] * t.size,
                    kind: t.tree / world::woods::AGES,
                    age: t.tree % world::woods::AGES,
                }),
                None => waits += 1,
            }
        }
    }
    (out, waits)
}

/// Its measures shown: each a row, its "?" from the tab's help; each kind's count, named by `named`.
pub fn ui(ui: &mut egui::Ui, m: &Measures, waits: usize, named: &dyn Fn(usize) -> String) {
    use crate::families::rows::fact;
    fact(ui, "Measured", &format!("{:.1} ha, {} trees", m.hectares, m.kinds.iter().map(|k| k.1).sum::<usize>()), look::TEXT);
    if waits > 0 {
        fact(ui, "Not yet grown", &format!("{waits} trees, measured once they are"), look::AMBER);
    }
    fact(ui, "Trees a hectare", &format!("{:.0}: {:.0} grown or older, {:.1} ancient, {:.1} dead", m.many, m.grown, m.ancient, m.dead), look::TEXT);
    fact(ui, "How evenly", &format!("R {:.2}, the living {:.2} (1 by chance, over it apart, under it in clumps)", m.r, m.living_r), look::TEXT);
    fact(ui, "Under a taller one", &format!("{:.0} of 100", m.under), look::TEXT);
    fact(ui, "Crown in another's", &format!("{:.0} of 100", m.stacked), look::TEXT);
    fact(ui, "Its own kind nearest", &format!("{:.0} of 100, by chance {:.0}", m.kin, m.chance), look::TEXT);
    for (kind, n) in &m.kinds {
        fact(ui, &named(*kind), &format!("{n} · {:.0} a hectare", *n as f64 / m.hectares.max(1e-9)), look::SECOND);
    }
}
