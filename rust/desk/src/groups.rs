//! The far trees gathered (today's `forestGroups.ts`): past where a tree's dot is some 7 px from the next the trees thin out, and those left stand for
//! their neighbours, each drawn as a picture of a group of its wood's trees. Here: which trees each picture holds, and where each is drawn in it.
use base::stream::Stream;

/// How many trees a group stands for, by its size; its pictures from so many heights over the level, so many of each; a square's side of the pictures'
/// pages; trees so far apart in a thick wood, m; how high over its foot a picture's middle is, m; how many of its trees are its leader's sort.
const SIDES: [usize; 3] = [2, 4, 8];
const VIEWS: usize = 4;
const VARIANTS: usize = 2;
pub const PAGE: usize = 6;
const APART: f64 = 7.7;
const UP: f64 = 8.0;
const LED: f64 = 0.6;
/// A tree's own size: from so much, so much more by its chance (today's `SIZES`).
const SIZES: [f64; 2] = [0.75, 0.45];
/// The ages of a group's trees, each as likely: half-grown, grown, old.
const ITS_AGES: [usize; 6] = [1, 2, 2, 2, 3, 3];
/// The kinds that are conifers (today's `CONIFERS`).
pub const CONIFERS: [usize; 7] = [0, 4, 5, 6, 24, 25, 29];
/// Each crown cover's trees, by kind, and how often each stands there (today's `CROWN_SHARES`): taiga, woods, savanna, jungle, evergreen forest,
/// mediterranean, heath and moor, temperate rainforest, swamp forest, green ribbon.
pub const SHARES: [&[(usize, f64)]; 10] = [
    &[(0, 0.87), (3, 0.13)],
    &[(2, 0.44), (3, 0.32), (1, 0.19), (0, 0.05)],
    &[(9, 0.86), (10, 0.14)],
    &[(13, 0.47), (15, 0.38), (16, 0.13), (14, 0.02)],
    &[(20, 0.75), (21, 0.25)],
    &[(22, 0.36), (20, 0.3), (23, 0.24), (24, 0.1)],
    &[(8, 0.4), (3, 0.3), (24, 0.3)],
    &[(0, 0.6), (25, 0.34), (26, 0.06)],
    &[(29, 0.7), (13, 0.2), (15, 0.1)],
    &[(28, 0.45), (27, 0.25), (15, 0.28), (9, 0.02)],
];
/// The desert's, after them: its column cacti are no wood, and are gathered with their own alone (made/dots.wgsl `GROUP_COVER`, their kind's in every
/// grove). They stood for a taiga's, a wood's or a savanna's trees: big leafy crowns seen over a desert from high up, gone nearer (ticket 301).
const CACTI: &[(usize, f64)] = &[(12, 1.0)];
const COVERS: usize = SHARES.len() + 1;
/// How many pictures there are, and how many pages they fill.
pub const PICTURES: usize = COVERS * 2 * SIDES.len() * VIEWS * VARIANTS;
pub const PAGES: usize = PICTURES.div_ceil(PAGE * PAGE);

/// How far a picture reaches from its middle each way, m, for a tree of its own size.
fn reach(size: usize) -> f64 {
    APART * (SIDES[size] as f64 / 2.0 + 0.6) + 16.0
}

/// A tree of a group's picture: where its foot is from the group's middle, m; its kind, its age, its turn, its size.
struct GroupTree {
    x: f64,
    z: f64,
    kind: usize,
    age: usize,
    turn: f64,
    size: f64,
}

fn pick_of(from: &[(usize, f64)], at: f64) -> usize {
    let mut pick = at * from.iter().map(|f| f.1).sum::<f64>();
    for (kind, share) in from {
        pick -= share;
        if pick < 0.0 {
            return *kind;
        }
    }
    from[0].0
}

/// A group's trees: so many in a square of shares, each anywhere in the middle of its own; each kind as often as its cover has it among those its
/// world grows (none of them: the cover's own all the same), `LED` of them its leader's sort.
fn group_trees(cover: usize, led: usize, size: usize, variant: usize, grows: &impl Fn(usize) -> bool) -> Vec<GroupTree> {
    let layer = (((cover * 2 + led) * SIDES.len() + size) * VIEWS) * VARIANTS + variant;
    let mut r = Stream::new(5161, layer as u32);
    let all = SHARES.get(cover).copied().unwrap_or(CACTI);
    let shares: Vec<(usize, f64)> = if all.iter().any(|s| grows(s.0)) { all.iter().copied().filter(|s| grows(s.0)).collect() } else { all.to_vec() };
    let sorts: Vec<(usize, f64)> = shares.iter().copied().filter(|s| CONIFERS.contains(&s.0) == (led == 1)).collect();
    let side = SIDES[size];
    let mut out = Vec::with_capacity(side * side);
    for j in 0..side {
        for i in 0..side {
            let leads = r.share() < LED && !sorts.is_empty();
            let kind = pick_of(if leads { &sorts } else { &shares }, r.share());
            let x = (i as f64 + 0.15 + 0.7 * r.share() - side as f64 / 2.0) * APART;
            let z = (j as f64 + 0.15 + 0.7 * r.share() - side as f64 / 2.0) * APART;
            let age = ITS_AGES[(r.share() * ITS_AGES.len() as f64) as usize];
            let turn = 2.0 * std::f64::consts::PI * r.share();
            out.push(GroupTree { x, z, kind, age, turn, size: SIZES[0] + SIZES[1] * r.share() });
        }
    }
    out
}

/// A page of the groups' pictures: for each of its squares, the trees drawn in it, each where its middle is in the picture and its radius (both over
/// the picture's reach) and its depth; then its picture seen the group's way (which of its twelve by twelve), its layer of the small pictures, its kind
/// and one. `tree`: one of the pool by its kind and its age (its ball's middle and radius, its layer), where the world grows it and it is there.
pub fn page(page: usize, tree: &impl Fn(usize, usize) -> Option<([f64; 3], f64, u32)>) -> Vec<Vec<[f32; 8]>> {
    (0..PAGE * PAGE)
        .map(|t| {
            let index = page * PAGE * PAGE + t;
            if index >= PICTURES {
                return Vec::new();
            }
            let (variant, view, size, led, cover) = (index % VARIANTS, index / VARIANTS % VIEWS, index / (VARIANTS * VIEWS) % SIDES.len(), index / (VARIANTS * VIEWS * SIDES.len()) % 2, index / (VARIANTS * VIEWS * SIDES.len() * 2));
            let (sin_e, reach) = (view as f64 / (VIEWS - 1) as f64, reach(size));
            let cos_e = (1.0 - sin_e * sin_e).sqrt();
            group_trees(cover, led, size, variant, &|k| tree(k, 2).is_some())
                .iter()
                .filter_map(|g| {
                    let (c, radius, layer) = tree(g.kind, g.age)?;
                    let (ct, st) = (g.turn.cos(), g.turn.sin());
                    let (cx, cy, cz) = (g.x + (c[0] * ct - c[2] * st) * g.size, c[1] * g.size, g.z + (c[0] * st + c[2] * ct) * g.size);
                    // (The group's way in the tree's own frame, its nearest picture.)
                    let (lx, ly, lz) = (cos_e * st, sin_e, cos_e * ct);
                    let l1 = lx.abs() + ly.abs() + lz.abs();
                    let (x, z) = (lx / l1, lz / l1);
                    let f = 11.0;
                    let cell = [base::sums::round((x + z + 1.0) / 2.0 * f), base::sums::round((x - z + 1.0) / 2.0 * f)];
                    let deep = cy * sin_e + cz * cos_e;
                    Some([cx / reach, (cy * cos_e - cz * sin_e - UP * cos_e) / reach, radius * g.size / reach, 0.5 - deep / (4.0 * reach), cell[0], cell[1], f64::from(layer), (g.kind + 1) as f64].map(|v| v as f32))
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_are_as_many_pictures() {
        assert_eq!((PICTURES, PAGES), (528, 15));
        assert_eq!([0, 1, 2].map(|s| (reach(s) * 100.0).round() / 100.0), [28.32, 36.02, 51.42]);
    }

    #[test]
    fn a_group_has_its_size_s_trees_of_its_cover() {
        for size in 0..3 {
            let trees = group_trees(4, 0, size, 1, &|_| true);
            assert_eq!(trees.len(), [4, 16, 64][size]);
            assert!(trees.iter().all(|t| [20, 21].contains(&t.kind) && (0.75..1.2).contains(&t.size)));
        }
        // (A desert's: its cacti, no tree.)
        assert!(group_trees(SHARES.len(), 0, 0, 0, &|_| true).iter().all(|t| t.kind == 12));
        // (Where its world grows none of its cover's: the cover's own all the same.)
        assert!(!group_trees(0, 1, 0, 0, &|_| false).is_empty());
    }
    /// The dots take each tree for a cover there are pictures of; a cactus for its own, whatever wood is near.
    #[test]
    fn the_dots_gather_cacti_with_cacti() {
        let text = include_str!("../../draw/shaders/made/dots.wgsl");
        let list = text.split("const GROUP_COVER: ").nth(1).and_then(|t| t.split(";").next()).and_then(|t| t.rsplit('(').next()).expect("GROUP_COVER in made/dots.wgsl");
        let covers: Vec<usize> = list.trim_end_matches(')').split(',').map(|n| n.trim().parse().expect("a cover")).collect();
        assert_eq!(covers.len() % 31, 0);
        for (k, cover) in covers.iter().enumerate() {
            assert_eq!(*cover == SHARES.len(), k % 31 == 12, "the {k}th: {cover}");
            assert!(*cover < COVERS);
        }
    }
}
