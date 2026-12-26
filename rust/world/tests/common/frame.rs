use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use base::bytemuck;
use base::jobs::Pool;
use rules::light::atmosphere::{EARTH_DAY, sky_exposure, star_color};
use world::given::Frame;
use world::map::crew::Crew;
use world::sky::Sky;
use world::worlds::{Body, Facts, Mapped, Placed, Stand, Which};

/// A world with its gate placed where today's stood, and its sky.
#[allow(dead_code)]
pub fn world(which: Which, pool: &Pool) -> (Placed, Sky) {
    world_at(which, pool, today::gate(which.seed))
}

/// A world with its gate placed where it is said to stand (where today's stood, when the answers are at hand; else as drawn), and its sky.
#[allow(dead_code)]
pub fn world_at(which: Which, pool: &Pool, gate: Option<([f64; 3], f64)>) -> (Placed, Sky) {
    let p = Placed::new(
        Arc::new(Mapped::new(Arc::new(Facts::new(which).unwrap().with_today_s_orbits()), Crew(Some(pool)))),
        if which.body == Body::Gate { Stand::said(gate) } else { Stand::Drawn },
        Crew(Some(pool)),
    );
    let mut sky = Sky::new(&p).unwrap();
    // (Today's look from high up, against which these hold, not the game's own since 2026-12-21.)
    sky.look_from_high(false);
    (p, sky)
}

/// Its star's light and the eye's opening by day as today's game has them, against which some of these hold, not this game's own (`world::sky::faces`): a
/// black body's colour, as much light as it warms, no flare.
#[allow(dead_code)]
pub fn lit_as_today_s(sky: &mut Sky) {
    let mut earthly = sky.env.clone();
    if earthly.atmosphere.pressure <= 0.0 {
        earthly.atmosphere = EARTH_DAY;
    }
    sky.star = star_color(sky.env.star.temperature).map(|c| c * sky.env.star.insolation);
    (sky.exposure, sky.rays) = (sky_exposure(&earthly) * 0.55, 0.0);
}

/// A gate's world's sky as the game has it.
#[allow(dead_code)]
pub fn sky_of(seed: u32) -> Sky {
    let pool = Pool::for_this_computer();
    let p = Placed::new(Arc::new(Mapped::new(Arc::new(Facts::new(Which::gate(seed)).unwrap()), Crew(Some(&pool)))), Stand::Drawn, Crew(Some(&pool)));
    Sky::new(&p).unwrap()
}

/// A world of these facts with its gate placed as drawn, and its sky.
#[allow(dead_code)]
pub fn drawn_with(facts: Facts, pool: &Pool) -> (Placed, Sky) {
    let p = Placed::new(Arc::new(Mapped::new(Arc::new(facts), Crew(Some(pool)))), Stand::Drawn, Crew(Some(pool)));
    let sky = Sky::new(&p).unwrap();
    (p, sky)
}

/// Where each name of a block is in it: today's rules of WGSL, as tools/today/cards.mjs has them. Its place, how many, its columns, its rows, whether whole.
pub type Place = (usize, usize, usize, usize, bool);
pub fn places() -> BTreeMap<String, Place> {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("rules/made/blocks.wgsl")).unwrap();
    let body = text.split("struct Frame {").nth(1).unwrap().split("\n}").next().unwrap();
    let (mut at, mut out) = (0usize, BTreeMap::new());
    // (A line of words may hold one too: taken for a number, all after it were read from beside their places.)
    for line in body.lines().map(str::trim).filter(|l| !l.starts_with("//") && l.contains(": ")) {
        let (name, kind) = line.trim_end_matches(',').split_once(": ").unwrap();
        let (each, n) = kind.strip_prefix("array<").map_or((kind, 1), |k| {
            let (e, n) = k.trim_end_matches('>').rsplit_once(", ").unwrap();
            (if e.contains('<') && !e.ends_with('>') { Box::leak(format!("{e}>").into_boxed_str()) } else { e }, n.parse().unwrap())
        });
        let list = kind.starts_with("array");
        let columns = if each.starts_with("mat") { usize::from(each.as_bytes()[3] - b'0') } else { 1 };
        let rows = if columns > 1 {
            columns
        } else if each.starts_with("vec") {
            usize::from(each.as_bytes()[3] - b'0')
        } else {
            1
        };
        let wide = if columns > 1 { 4 * columns } else { rows };
        let align = if list || columns > 1 || wide > 2 { 16 } else { 4 * wide };
        at = at.div_ceil(align) * align;
        out.insert(name.to_string(), (at, n, columns, rows, each.contains("32") && !each.contains("f32") || each.ends_with('i') || each.ends_with('u')));
        at += if list || columns > 1 { if columns > 1 { 16 * columns * n } else { 16 * n } } else { 4 * wide };
    }
    out
}
/// Ours, as many and as wide as today's uniform has them (`each` numbers apiece).
pub fn told(frame: &Frame, (at, n, columns, rows, whole): Place, len: usize, each: usize) -> Vec<f64> {
    let (bytes, wide) = (bytemuck::bytes_of(frame), each.min(rows));
    let word = |k: usize| <[u8; 4]>::try_from(&bytes[k..k + 4]).unwrap();
    let one = |k: usize| if whole { f64::from(i32::from_le_bytes(word(k))) } else { f64::from(f32::from_le_bytes(word(k))) };
    (0..(len / wide).min(n * columns)).flat_map(|i| (0..wide).map(move |r| at + 16 * i + 4 * r)).map(one).collect()
}

/// Those that are the sky's, the light's and the seasons', each the same as today's; not the suns' glare, where the air shows them, nor what the others give: this
/// game's own (`world::sky::faces`).
pub const MINE: &str = "u_adapted u_airglow u_airs u_airs2 u_around u_bandCount u_bands u_bodyAt u_dust u_dustG u_dustScatters u_dustTakes u_eye u_eyeTurn u_farAir u_floor u_frame u_galaxies
    u_galaxyAxes u_galaxyCount u_galaxyLight u_galaxyTurn u_gasScatters u_gasTakes u_giant u_giantAbsorb u_giantAir u_giantAxis u_giantHaze u_giantHome u_giantMeridian u_globe u_glowAt
    u_hazeDust u_hazeEye u_hazeGas u_hazeHaze u_hazeHigh u_hazeScatters u_hazeTakes u_laws u_manyOn u_mist u_mistDust u_mistEye u_mistFog u_moonCount u_moonLit u_moonShows u_moons u_near
    u_nearClose u_nearGlow u_nearGlowAt u_nearMoonLight u_nearMoons u_night u_ozoneTakes u_planetCount u_planetLight u_planetSun u_planetTurn u_planets u_ringAlbedo u_ringlets u_rings u_rock
    u_season u_seen u_shine u_skyHdr u_snow u_spot u_spotAlbedo u_star u_starLight u_starTurn u_stars u_starsMapped u_sun u_sunAt u_sunCount u_sunShows u_sunTo u_suns u_sunway
    u_tints u_tones u_turned u_umbra";
