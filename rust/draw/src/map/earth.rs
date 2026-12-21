//! Earth's land for its ball on the star system map, as today's (web/src/lib/earthMap.ts `earthPicture`): its outlines (`outlines.rs`) filled once into
//! a small picture of the whole world, its bottom row the south pole's, its left edge 180 degrees west: red its land (the ice's too), green its
//! deserts, blue its ice; a little blurred, so its corners round off where the shader cuts it at a half. Byte for byte today's.
use super::outlines::{CASPIAN, DRY, ICE, LAND};

/// Today's size of it (glMap.ts).
pub const SIZE: [usize; 2] = [720, 360];

fn points(s: &str) -> Vec<[f64; 2]> {
    s.split(' ')
        .map(|p| {
            let mut n = p.split(',').map(|v| v.parse::<f64>().unwrap_or(f64::NAN));
            [n.next().unwrap_or(f64::NAN), n.next().unwrap_or(f64::NAN)]
        })
        .collect()
}
/// JavaScript's Math.round: halves up.
fn round(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// The places within the outlines, 1, as today's fills them: each row between the places its middle crosses an outline.
fn layer(list: &[&str], [width, height]: [usize; 2]) -> Vec<f32> {
    let mut out = vec![0f32; width * height];
    for outline in list.iter().map(|s| points(s)) {
        let lats = outline.iter().map(|p| p[1]);
        let (low, high) = lats.clone().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
        let from = (((low + 90.0) / 180.0) * height as f64).floor().max(0.0) as usize;
        let to = (((high + 90.0) / 180.0) * height as f64).ceil().min(height as f64 - 1.0) as usize;
        for y in from..=to {
            let lat = ((y as f64 + 0.5) / height as f64) * 180.0 - 90.0;
            let mut cuts = Vec::new();
            for i in 0..outline.len() {
                let j = if i == 0 { outline.len() - 1 } else { i - 1 };
                let ([x1, y1], [x2, y2]) = (outline[i], outline[j]);
                if (y1 > lat) != (y2 > lat) {
                    cuts.push(x1 + ((lat - y1) * (x2 - x1)) / (y2 - y1));
                }
            }
            cuts.sort_by(f64::total_cmp);
            for c in cuts.chunks_exact(2) {
                let (a, b) = (round(((c[0] + 180.0) / 360.0) * width as f64) as i64, round(((c[1] + 180.0) / 360.0) * width as f64) as i64);
                // (As today's: west of its left edge the remainder is below nought, and the point set is at the end of the row below.)
                for x in a..b {
                    let at = (y * width) as i64 + x % width as i64;
                    if let Some(v) = usize::try_from(at).ok().and_then(|i| out.get_mut(i)) {
                        *v = 1.0;
                    }
                }
            }
        }
    }
    out
}

/// Blurred along each way, a point and its two neighbours (0.4, 0.3, 0.3), round the world east and west, held at the poles.
fn soft(a: &[f32], [width, height]: [usize; 2]) -> Vec<f32> {
    let mut from = a.to_vec();
    for (dx, dy) in [(1i64, 0i64), (0, 1)] {
        let mut to = vec![0f32; from.len()];
        for y in 0..height as i64 {
            for x in 0..width as i64 {
                let at = |k: i64| f64::from(from[((y + dy * k).clamp(0, height as i64 - 1) * width as i64 + (x + dx * k + width as i64) % width as i64) as usize]);
                to[(y * width as i64 + x) as usize] = (0.4 * at(0) + 0.3 * (at(-1) + at(1))) as f32;
            }
        }
        from = to;
    }
    from
}

/// The whole world as a picture, four bytes a point, its rows from the south pole up.
pub fn picture(size: [usize; 2]) -> Vec<u8> {
    let ice = layer(ICE, size);
    let sea = layer(&[CASPIAN], size);
    let land: Vec<f32> = layer(LAND, size).iter().enumerate().map(|(i, v)| ice[i].max((f64::from(*v) * (1.0 - f64::from(sea[i]))) as f32)).collect();
    let [r, g, b] = [land, layer(DRY, size), ice].map(|l| soft(&l, size));
    let byte = |v: f32| round(f64::from(v) * 255.0).clamp(0.0, 255.0) as u8;
    (0..r.len()).flat_map(|i| [byte(r[i]), byte(g[i]), byte(b[i]), 255]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn earth_s_picture_is_today_s() {
        let bytes = picture(SIZE);
        let sum = bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |s, b| (s ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3));
        assert_eq!(sum, super::super::outlines::TODAY_S_SUM, "not byte for byte today's");
        // (Paris on land, the middle of the Atlantic sea, the Sahara dry, the south pole ice.)
        let at = |lon: f64, lat: f64| {
            let (x, y) = (((lon + 180.0) / 360.0 * 720.0) as usize, ((lat + 90.0) / 180.0 * 360.0) as usize);
            &bytes[(y * 720 + x) * 4..][..3]
        };
        assert!(at(2.3, 48.9)[0] > 200 && at(-35.0, 30.0)[0] < 30 && at(10.0, 24.0)[1] > 200 && at(0.0, -89.0)[2] > 200);
    }
}
