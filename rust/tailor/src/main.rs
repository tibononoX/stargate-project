//! The person's clothes made: cut flat, sewn, let fall on the body they are for, and written for the game (docs/rust-plan/30-the-person/10-the-uniform.md).
//!   tailor <the folder to write in> [him|her] [how fine, mm]
mod atlas;
mod bake;
mod body;
mod boots;
mod bound;
mod cap;
mod drape;
mod flat;
mod gear;
mod jacket;
mod look;
mod measured;
mod pouch;
mod sewn;
mod sheet;
mod stitched;
mod trousers;
mod uniform;
mod v;
mod vest;
mod whole;

use std::error::Error;
use std::f32::consts::PI;
use std::path::Path;
use std::time::Instant;

use body::Body;
use look::{From, Seen, Shown};
use sheet::{Sheet, Stuff, frame, ways};
use v::{P, Q, add_k, unit};
use whole::Sheets;

/// His hair as the garments' file has it: its places and its triangles.
fn hair(her: bool) -> Result<(Vec<P>, Vec<[u32; 3]>), String> {
    let cut = forms::person::worn::cut_of(her)?;
    let (mut at, mut triangles) = (Vec::new(), Vec::new());
    let mut number = std::collections::HashMap::new();
    for p in cut.parts.iter().filter(|p| p.name == "hair") {
        for t in cut.triangles[p.from..p.from + p.count].as_chunks::<3>().0 {
            triangles.push(t.map(|i| {
                *number.entry(i).or_insert_with(|| {
                    let c = &cut.corners[usize::from(i)].corner;
                    at.push([c[0] as f32, c[1] as f32, c[2] as f32]);
                    at.len() as u32 - 1
                })
            }));
        }
    }
    Ok((at, triangles))
}
/// How a stuff shines, for the quick pictures.
fn shine(s: Stuff) -> [f32; 2] {
    match s {
        Stuff::Leather => [0.16, 28.0],
        Stuff::Nylon | Stuff::Webbing => [0.045, 9.0],
        Stuff::Hard => [0.12, 40.0],
        Stuff::Rubber => [0.04, 12.0],
        _ => [0.012, 5.0],
    }
}
/// A sheet drawn in a quick picture: which of the picture's sheets it is, how dark its corners are.
struct Drawn<'a, 'b> {
    sheet: &'b Sheet<'a>,
    slot: usize,
    dark: Option<&'b [f32]>,
}
struct Baked {
    /// Each sheet's lower left corner, flat, then on the picture.
    lo: Vec<Q>,
    at: Vec<Q>,
    each: f32,
    picture: Vec<u8>,
}
fn seen(d: &Drawn, b: &Baked, j: usize, by: [f32; 3], n: P) -> Seen {
    let (s, k) = (d.sheet, d.slot);
    let t = s.flat.triangles[j];
    let q: Q = std::array::from_fn(|c| (0..3).map(|i| s.flat.at[t[i] as usize][c] * by[i]).sum());
    let lo = b.lo[k];
    let (told, open, tone) = bake::read(&b.picture, [b.at[k][0] + (q[0] - lo[0]) * b.each, b.at[k][1] + (q[1] - lo[1]) * b.each]);
    let dark = d.dark.map_or(0.0, |l| (0..3).map(|i| l[t[i] as usize] * by[i]).sum::<f32>());
    let f = frame(n, ways(t.map(|i| s.at[i as usize]), t.map(|i| s.flat.at[i as usize])));
    let out = unit((0..3).fold([0.0; 3], |v, c| add_k(v, f[c], told[c])));
    Seen { own: v::mix(s.colours[0], s.colours[1], tone), out, open: open * (1.0 - dark), shine: shine(s.stuff) }
}
fn pictured(to: &Path, name: &str, sheets: &[Drawn], baked: &Baked, others: &[Shown], size: f32) -> Result<(), Box<dyn Error>> {
    let paints: Vec<_> = sheets.iter().map(|d| move |j: usize, by: [f32; 3], n: P| seen(d, baked, j, by, n)).collect();
    let mut all: Vec<Shown> = sheets.iter().zip(&paints).map(|(d, p)| Shown { at: &d.sheet.at, out: &d.sheet.out, triangles: &d.sheet.flat.triangles, paint: p }).collect();
    all.extend(others.iter().map(|o| Shown { ..*o }));
    let views = [("front", 0.0, 0.95, 2.0, 0.0), ("side", 1.45, 0.95, 2.0, 0.0), ("back", PI, 0.95, 2.0, 0.0), ("near", 0.6, 1.3, 0.8, 0.0), ("legs", 0.7, 0.45, 0.95, 0.0), ("right", -0.9, 0.95, 1.1, 0.0)];
    for (view, turn, y, high, x) in views {
        let rgb = look::picture(&all, From { turn, rise: 0.08, middle: [x, y * size, 0.0], high: high * size }, (600, 800));
        std::fs::write(to.join(format!("{name}-{view}.png")), look::png(&rgb, 600))?;
    }
    Ok(())
}
/// Of the jacket under the vest, how much darker each corner is than alone, and which triangles show at all.
fn shut(s: &Sheet, alone: &[f32], under: &[f32]) -> (Vec<f32>, Vec<bool>) {
    let dark = alone.iter().zip(under).map(|(a, u)| (1.0 - u / a.max(0.05)).clamp(0.0, 1.0)).collect();
    (dark, s.flat.triangles.iter().map(|t| t.iter().any(|i| under[*i as usize] > 0.03)).collect())
}
fn solid<'b, 's: 'b>(b: &'b Body, sheets: impl Iterator<Item = &'b Sheet<'s>>) -> bake::Solid<'b> {
    [(b.at.as_slice(), b.triangles.as_slice())].into_iter().chain(sheets.filter(|s| s.of != "undershirt").map(|s| (s.at.as_slice(), s.flat.triangles.as_slice()))).collect()
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let to = Path::new(args.first().ok_or("tailor <the folder to write in> [him|her] [how fine, mm]")?);
    let her = args.iter().any(|a| a == "her");
    let finest = args.iter().find_map(|a| a.parse::<f32>().ok()).unwrap_or(4.5) / 1000.0;
    let from = Instant::now();
    let old = forms::person::worn::cut_of(her)?;
    let b = Body::of(if her { &forms::person::made::HER } else { &forms::person::made::HIM }, &old.legs)?;
    let m = measured::Measured::of(&b);
    println!("{} in {:.1?}: {}", b.stood.name, from.elapsed(), m.told());
    let cuts = whole::Cuts { jacket: jacket::Cut::of(&m), vest: vest::Cut::of(&m), legs: [trousers::Half::of(&m, false), trousers::Half::of(&m, true)], measured: m };
    let cloths = whole::cloths(&b, &cuts, finest);
    let four = [&cloths.trousers, &cloths.vest, &cloths.jacket, &cloths.under];
    let out = four.map(|s| drape::outs(&s.at, &uniform::triangles(s)));
    let patterns = whole::patterns(&b, &cuts);
    let ready = whole::ready(&patterns, four, &out);
    let (hair_at, hair_of) = hair(her)?;
    let hair_out = drape::outs(&hair_at, &hair_of);
    let Sheets { jacket, under, rest } = whole::sheets(&b, &cuts, &patterns, &ready, &hair_at);
    let all: Vec<&Sheet> = jacket.iter().chain(&rest).collect();
    let sizes: Vec<Q> = all.iter().map(|s| s.ends()).map(|[l, h]| [h[0] - l[0], h[1] - l[1]]).collect();
    let (at, each) = atlas::laid(&sizes);
    println!("{} sheets, {} triangles, {} corners, {:.0} dots a metre, {:.1?}", all.len(), all.iter().map(|s| s.flat.triangles.len()).sum::<usize>(), all.iter().map(|s| s.at.len()).sum::<usize>(), each, from.elapsed());
    let middle = [0.0, 0.95 * cuts.measured.size, 0.0];
    let light = |s: &&Sheet| !["vest", "holster", "gdo"].contains(&s.of);
    let bare = solid(&b, jacket.iter().chain(rest.iter().filter(light)));
    let full = solid(&b, under.iter().chain(&rest));
    let jackets: Vec<&Sheet> = under.iter().collect();
    let (alone, shut_in) = (bake::corners(&jacket.iter().collect::<Vec<_>>(), &bare, middle), bake::corners(&jackets, &full, middle));
    let picture = bake::picture(&all, &at, each, &[bare, full], &all.iter().map(|s| usize::from(!light(s))).collect::<Vec<_>>(), middle);
    println!("its picture, {:.1?}", from.elapsed());
    let baked = Baked { lo: all.iter().map(|s| s.ends()[0]).collect(), at, each, picture };
    let darks: Vec<(Vec<f32>, Vec<bool>)> = under.iter().enumerate().map(|(k, s)| shut(s, &alone[k], &shut_in[k])).collect();
    // The file: every garment bound.
    let whole = |s: &Sheet| (vec![0.0; s.at.len()], vec![true; s.flat.triangles.len()]);
    let mut given = Vec::new();
    for (k, s) in jacket.iter().enumerate() {
        let (dark, kept) = whole(s);
        given.push(bound::Given { part: "jacket", sheet: s, on: baked.at[k], dark, kept });
    }
    for (k, s) in under.iter().enumerate() {
        given.push(bound::Given { part: "jacket under a vest", sheet: s, on: baked.at[k], dark: darks[k].0.clone(), kept: darks[k].1.clone() });
    }
    for (k, s) in rest.iter().enumerate() {
        let (dark, kept) = whole(s);
        given.push(bound::Given { part: s.of, sheet: s, on: baked.at[jacket.len() + k], dark, kept });
    }
    let names = ["undershirt", "trousers", "jacket", "jacket under a vest", "boots", "cap", "vest", "belt", "holster", "gdo"];
    let cut = bound::Binder::of(&b, &cuts.measured, &old.joints).cut(&old, &given, &names, each);
    println!("the file: {} corners; {}, {:.1?}", cut.corners.len(), cut.parts.iter().map(|p| format!("{} {}", p.name, p.count / 3)).collect::<Vec<_>>().join(", "), from.elapsed());
    let who = if her { "woman" } else { "man" };
    std::fs::write(to.join(format!("{who}.raw")), cut.file()?)?;
    std::fs::write(to.join(format!("{who}.dots")), [&each.to_le_bytes()[..], &baked.picture].concat())?;
    // The quick pictures.
    let skin = |_: usize, _: [f32; 3], n: P| Seen { own: [0.72, 0.53, 0.43], out: n, open: 1.0, shine: [0.02, 8.0] };
    let dark = |_: usize, _: [f32; 3], n: P| Seen { own: [0.17, 0.12, 0.09], out: n, open: 1.0, shine: [0.03, 12.0] };
    let bare: Vec<[u32; 3]> = ["head", "hands"].iter().flat_map(|p| b.stood.part(p).as_chunks::<3>().0.iter().map(|t| t.map(u32::from))).collect();
    let others = [Shown { at: &b.at, out: &b.out, triangles: &bare, paint: &skin }, Shown { at: &hair_at, out: &hair_out, triangles: &hair_of, paint: &dark }];
    let rests = |k: usize| Drawn { sheet: &rest[k], slot: jacket.len() + k, dark: None };
    let vested: Vec<Drawn> = under.iter().zip(&darks).enumerate().map(|(slot, (sheet, d))| Drawn { sheet, slot, dark: Some(&d.0) }).chain((0..rest.len()).map(rests)).collect();
    let plain: Vec<Drawn> = jacket.iter().enumerate().map(|(slot, sheet)| Drawn { sheet, slot, dark: None }).chain((0..rest.len()).filter(|k| light(&&rest[*k])).map(rests)).collect();
    for (name, sheets) in [("uniform", vested), ("fatigues", plain)] {
        pictured(to, &format!("{who}-{name}"), &sheets, &baked, &others, cuts.measured.size)?;
    }
    // (The fine cloth itself, as it fell.)
    let cloth = |_: usize, _: [f32; 3], n: P| Seen { own: [0.45, 0.46, 0.42], out: n, open: 1.0, shine: [0.01, 6.0] };
    for (k, name) in ["trousers", "vest", "jacket", "under"].into_iter().enumerate() {
        let of = uniform::triangles(four[k]);
        for (view, turn) in [("front", 0.0), ("side", 0.7), ("back", PI)] {
            let rgb = look::picture(&[Shown { at: &four[k].at, out: &out[k], triangles: &of, paint: &cloth }], From { turn, rise: 0.05, middle: [0.0, if k == 0 { 0.65 } else { 1.27 } * cuts.measured.size, 0.0], high: 0.95 }, (600, 600));
            std::fs::write(to.join(format!("{who}-{name}-{view}.png")), look::png(&rgb, 600))?;
        }
    }
    std::fs::write(to.join(format!("{who}-atlas.png")), look::png(&baked.picture.chunks(4).flat_map(|c| [c[0], c[1], c[2]]).collect::<Vec<u8>>(), atlas::SIDE))?;
    println!("all in {:.1?}", from.elapsed());
    Ok(())
}
