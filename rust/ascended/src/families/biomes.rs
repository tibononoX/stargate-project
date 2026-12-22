//! The Nature Viewer's biomes (the owner, 2026-12-22: "the nature viewer should have a "by biome" option, listing you the biomes of the chosen
//! planet and showing the nature of a specific biome when selected"): each cover of the world's land as its map gives it (`covers_of`), by how
//! much of its land it covers, its places the deepest in it first, spread over the world, and what grows in it: how much of a wood its trees
//! are, its kinds of grass. The view is sent to a place of it (`families::trees`). Pure, for the pool.
use world::map::GlobeMap;
use world::map::covers::QuickBiome;
use world::map::ways::{angle, cell_around, face_way};
use world::numbers::covers::{COVERS, Cover, cell_areas, covers_of};
use world::numbers::grass::WorldGrass;
use world::other_world::lat_lon_on_planet;

/// How many of a biome's places are kept; each so far from the others at least, radians (5°: 560 km on an Earth).
pub const PLACES: usize = 8;
const SPREAD: f64 = 0.087;
/// How deep a place is in its biome: so many of the cells round it its own, a square so many each side.
const ROUND: i32 = 2;

/// A biome of the world: which; how much of its land, 0 to 1; its places, latitude and longitude in degrees, the deepest first; how much of a
/// wood its trees are (`Cover::wooded`); its kinds of grass, those of its open ground (any summer) and the one under its trees.
#[derive(Clone, Debug, PartialEq)]
pub struct Biome {
    pub biome: QuickBiome,
    pub share: f64,
    pub places: Vec<[f64; 2]>,
    pub wooded: f64,
    pub grass: Vec<usize>,
    pub shade: Option<usize>,
}

/// The world's biomes, the most of its land first: none where it has no land.
pub fn biomes(map: &GlobeMap, grass: Option<&WorldGrass>, seed: u32) -> Vec<Biome> {
    let covers = covers_of(map);
    let n = map.size;
    let areas = cell_areas(n);
    // (Each biome, its area, and its cells, each by how deep it is in it.)
    let mut by: Vec<(QuickBiome, f64, Vec<(usize, usize)>)> = Vec::new();
    for (c, q) in covers.iter().enumerate() {
        let Some(q) = *q else { continue };
        let (face, j, i) = (c / (n * n), (c / n) % n, c % n);
        let (i, j) = (i as i32, j as i32);
        let deep = (-ROUND..=ROUND)
            .flat_map(|a| (-ROUND..=ROUND).map(move |b| (a, b)))
            .filter(|(a, b)| covers.get(cell_around(face, i + a, j + b, n)).copied().flatten() == Some(q))
            .count();
        let area = f64::from(areas[c % (n * n)]);
        match by.iter_mut().find(|b| b.0 == q) {
            Some(b) => {
                b.1 += area;
                b.2.push((deep, c));
            }
            None => by.push((q, area, vec![(deep, c)])),
        }
    }
    let land: f64 = by.iter().map(|b| b.1).sum();
    by.sort_by(|a, b| b.1.total_cmp(&a.1).then(format!("{:?}", a.0).cmp(&format!("{:?}", b.0))));
    by.into_iter()
        .map(|(q, area, mut cells)| {
            cells.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
            let mut kept: Vec<[f64; 3]> = Vec::new();
            for (_, c) in cells {
                if kept.len() == PLACES {
                    break;
                }
                let way = face_way(c / (n * n), ((c % n) as f64 + 0.5) / n as f64, (((c / n) % n) as f64 + 0.5) / n as f64);
                if kept.iter().all(|k| angle(*k, way) >= SPREAD) {
                    kept.push(way);
                }
            }
            let cover = COVERS.iter().position(|c| *c == Cover::Map(q));
            let (open, shade) = match (grass, cover) {
                (Some(g), Some(k)) => {
                    let mut open: Vec<usize> = g.slots[k].iter().flatten().map(|s| s.kind).collect();
                    open.sort_unstable();
                    open.dedup();
                    (open, g.shade[k])
                }
                _ => (Vec::new(), None),
            };
            Biome {
                biome: q,
                share: area / land,
                places: kept.into_iter().map(|w| lat_lon_on_planet(seed, w).map(f64::to_degrees)).collect(),
                wooded: Cover::Map(q).wooded(),
                grass: open,
                shade,
            }
        })
        .collect()
}

/// How far round a place its trees are counted, m: half the view's patch as it opens (500 m across).
pub const COUNTED: f64 = 250.0;

/// A biome's places as the view goes to them: each its place in `places` and how many trees the game stands within `COUNTED` of it; a wood's
/// the thickest first (its trees stand in groves, and its deepest place may be a clearing: as the gate's patches, `families::patch`), the others
/// as they were, the deepest first.
pub fn standing(p: &world::worlds::Placed, b: &Biome) -> Vec<(usize, usize)> {
    use world::woods::Woods;
    let (seed, r) = (p.mapped.facts.seed, p.globe.radius);
    let mut woods = Woods::new(p.mapped.map.size);
    let mut tiles = Vec::new();
    let mut out: Vec<(usize, usize)> = b
        .places
        .iter()
        .enumerate()
        .map(|(k, [lat, lon])| {
            let m = world::other_world::way_on_planet(seed, *lat, *lon);
            Woods::round(p, p.globe.from_map(m), COUNTED, &mut tiles);
            let n = tiles.iter().map(|t| woods.tile(p, *t).iter().filter(|s| angle(p.lattice.way(s.face, s.cell[0], s.cell[1]), m) * r < COUNTED).count()).sum();
            (k, n)
        })
        .collect();
    if b.wooded >= 1.0 {
        out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    }
    out
}
