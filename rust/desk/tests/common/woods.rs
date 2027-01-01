//! Where a world's woods are, for a test that wants several.
use world::map::ways::{cell_around, face_way};
use world::numbers::covers::{Cover, covers_of};
use world::worlds::Placed;

/// Its map's woods, each of one cover with all round it: the coldest and the one of a middling warmth, their latitudes and their longitudes, degrees.
pub fn apart(p: &Placed) -> [[f64; 2]; 2] {
    let m = &p.mapped;
    let (covers, n) = (covers_of(&m.map), m.map.size);
    let whole = |c: &usize| {
        let (face, j, i) = (c / (n * n), (c / n % n) as i32, (c % n) as i32);
        covers[*c].is_some_and(|q| Cover::Map(q).wooded() >= 1.0) && (-1..=1).all(|a| (-1..=1).all(|b| covers[cell_around(face, i + a, j + b, n)] == covers[*c]))
    };
    let mut woods: Vec<usize> = (0..covers.len()).filter(whole).collect();
    woods.sort_by(|a, b| m.map.cells[a * 4 + 1].total_cmp(&m.map.cells[b * 4 + 1]));
    [0, woods.len() / 2].map(|k| {
        let c = woods[k];
        let way = face_way(c / (n * n), ((c % n) as f64 + 0.5) / n as f64, ((c / n % n) as f64 + 0.5) / n as f64);
        let on = world::other_world::lat_lon_on_planet(m.facts.seed, way).map(f64::to_degrees);
        println!("of {} woods, {:?}, {:.1} °C, at {on:?}", woods.len(), covers[c], m.map.cells[c * 4 + 1]);
        on
    })
}
