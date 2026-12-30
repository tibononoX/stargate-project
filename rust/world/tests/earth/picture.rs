//! The pictures, 720 by 360, the whole sphere by latitude and longitude, each pixel its cell's: the classes, ours and the Earth's, and where they
//! differ; the year's warmth and rain, ours against the Earth's.

use std::path::Path;

use base::sums;
use world::map::Climate;
use world::map::ways::{Grid, cell_of};

use super::given::{Earth, letter, ours_of, way_of};

const SIZE: (usize, usize) = (720, 360);
const SEA: [u8; 3] = [24, 36, 56];
const NONE: [u8; 3] = [90, 90, 90];
/// Beck's colours for the map's classes (the first of each it joins).
const COLOURS: [[u8; 3]; 15] = [
    [0, 0, 255],
    [0, 120, 255],
    [70, 170, 250],
    [255, 0, 0],
    [255, 150, 150],
    [245, 165, 0],
    [255, 220, 100],
    [255, 255, 0],
    [150, 255, 150],
    [200, 255, 80],
    [100, 255, 80],
    [55, 200, 255],
    [0, 125, 125],
    [178, 178, 178],
    [102, 102, 102],
];

fn crc(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0u32, |c, b| (0..8).fold(c ^ u32::from(*b), |c, _| if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 }))
}
/// A colour picture as a PNG (not packed: a row's bytes as they are).
pub fn png(file: &str, (wide, high): (usize, usize), rgb: &[u8]) {
    let mut rows = Vec::new();
    rgb.chunks_exact(wide * 3).for_each(|row| {
        rows.push(0);
        rows.extend_from_slice(row);
    });
    let mut packed = vec![0x78, 0x01];
    let pieces: Vec<&[u8]> = rows.chunks(65535).collect();
    for (i, piece) in pieces.iter().enumerate() {
        packed.push(u8::from(i + 1 == pieces.len()));
        packed.extend_from_slice(&(piece.len() as u16).to_le_bytes());
        packed.extend_from_slice(&(!(piece.len() as u16)).to_le_bytes());
        packed.extend_from_slice(piece);
    }
    let (a, b) = rows.iter().fold((1u32, 0u32), |(a, b), v| ((a + u32::from(*v)) % 65521, (b + (a + u32::from(*v)) % 65521) % 65521));
    packed.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |name: &[u8; 4], data: &[u8]| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let named = [name.as_slice(), data].concat();
        out.extend_from_slice(&named);
        out.extend_from_slice(&crc(&named).to_be_bytes());
    };
    let head = [(wide as u32).to_be_bytes().as_slice(), (high as u32).to_be_bytes().as_slice(), &[8, 2, 0, 0, 0]].concat();
    chunk(b"IHDR", &head);
    chunk(b"IDAT", &packed);
    chunk(b"IEND", &[]);
    let to = Path::new(env!("CARGO_MANIFEST_DIR")).join("../out/earth");
    std::fs::create_dir_all(&to).unwrap();
    std::fs::write(to.join(file), out).unwrap();
}
fn picture(grid: &Grid, file: &str, colour: &dyn Fn(usize) -> [u8; 3]) {
    let (wide, high) = SIZE;
    let rgb: Vec<u8> = (0..wide * high).flat_map(|p| colour(cell_of(way_of(p % wide, p / wide, SIZE), grid.size))).collect();
    png(file, SIZE, &rgb);
}
/// Blue under, white at, red over: -1 to 1.
fn apart(v: f64) -> [u8; 3] {
    let t = v.min(1.0).max(-1.0);
    let k = |x: f64| (255.0 * (1.0 - x.abs())) as u8;
    if t < 0.0 { [k(t), k(t), 255] } else { [255, k(t), k(t)] }
}

/// The pictures: `koppen-ours`, `koppen-earth`, `koppen-apart` (green its class right, yellow its letter, red neither), `warmth-apart` (ours less the
/// Earth's, ±10 °C), `rain-apart` (brown drier than the Earth's, green wetter: a quarter to four times).
pub fn all(grid: &Grid, earth: &Earth, climate: &Climate, ocean: &[u8]) {
    let land = |c: usize| ocean[c] == 0;
    picture(grid, "koppen-ours.png", &|c| if land(c) { COLOURS[usize::from(climate.koppen[c]).min(14)] } else { SEA });
    picture(grid, "koppen-earth.png", &|c| ours_of(earth.koppen[c]).map_or(if earth.land[c] >= 0.5 { NONE } else { SEA }, |k| COLOURS[usize::from(k)]));
    picture(grid, "koppen-apart.png", &|c| match (land(c), ours_of(earth.koppen[c])) {
        (true, Some(k)) if k == climate.koppen[c] => [40, 170, 60],
        (true, Some(k)) if letter(k) == letter(climate.koppen[c]) => [235, 200, 40],
        (true, Some(_)) => [210, 40, 40],
        (false, None) => SEA,
        _ => NONE,
    });
    let real = |c: usize| earth.seasons[c].filter(|_| land(c));
    picture(grid, "warmth-apart.png", &|c| real(c).map_or(if land(c) { NONE } else { SEA }, |r| apart((f64::from(climate.warmth[c]) - r.year()) / 10.0)));
    picture(grid, "rain-apart.png", &|c| {
        real(c).map_or(if land(c) { NONE } else { SEA }, |r| {
            let t = (sums::log2(f64::from(climate.rain[c]).max(0.01) / r.rain().max(0.01)) / 2.0).min(1.0).max(-1.0);
            let k = |x: f64| (255.0 * (1.0 - x.abs())) as u8;
            if t < 0.0 { [255, k(t * 0.6), k(t)] } else { [k(t), 255, k(t)] }
        })
    });
}
