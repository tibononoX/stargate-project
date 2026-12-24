//! The game's own near ground, cut for the Texture Viewer (docs/ascended-editor-plan/09-the-texture-viewer.md, "How it is made"): the text that draws it
//! (`draw/shaders/made/near_kept.wgsl` and the rules it uses), read as it is on the disk, a few of its places going on to the viewer's own rules
//! (`ascended/shaders/told.wgsl`). A place is found by its own words, once, or nothing is drawn and which it was is said: never a copy of the ground's rules.
use std::path::Path;

use make::join::{Joined, Library, files};

/// A place of a module of the game's: its words, whether all as far as others goes with them, what is put there.
struct Place {
    module: &'static str,
    words: &'static str,
    until: Option<&'static str>,
    put: &'static str,
}
const fn at(module: &'static str, words: &'static str, put: &'static str) -> Place {
    Place { module, words, until: None, put }
}
const NEAR: &str = "made/near_kept";
const PLACES: [Place; 23] = [
    at(NEAR, "//! uses: ", "//! uses: textures/told, "),
    // Where its ground is: the piece's, not what was laid of a world's land.
    at(NEAR, "  fromG();\n", "  fromTold(gl_FragCoord.xy);\n"),
    // (A dry world's craters, read from what was laid too: none.)
    Place { module: NEAR, words: "  // (A world without water's high ground and plains told by its ground", until: Some("  // (Kept: where a ring holds the place"), put: "" },
    at(
        NEAR,
        "  coversHere(q_, v_at.y + finerRise_, finerN_, px, normalize(v_way));\n  }\n",
        "  coversHere(q_, v_at.y + finerRise_, finerN_, px, normalize(v_way));\n  }\n  coversTold();\n",
    ),
    at(NEAR, "  landAmbient_ = t3_;\n", "  landAmbient_ = t3_;\n  lightTold(from_.y);\n"),
    // Which kinds are there: those laid.
    at(NEAR, "    let gSteep: f32 = smoothstep(0.25, 0.45, 1.0 - mesh.y);\n", "    let gSteep: f32 = steepTold(smoothstep(0.25, 0.45, 1.0 - mesh.y));\n"),
    at(NEAR, "    let gKinds: f32 = max(1.0, gHum + gGrav + gCrust);\n", "    soilsTold(&gHum, &gGrav, &gCrust);\n    let gKinds: f32 = max(1.0, gHum + gGrav + gCrust);\n"),
    at(NEAR, "    littered(gBareE * gGrav,", "    gMud = mudTold(gMud);\n    littered(gBareE * gGrav,"),
    // (A proposition is seen by itself, no ice of the game's own among it, however dry its place, nor another look of its kind.)
    at(NEAR, "    // (The two strongest, in groundPaint.ts", "    looksTold();\n    // (The two strongest, in groundPaint.ts"),
    // What is laid on it, in the place of the game's small stones; its colours by its tone.
    at(NEAR, "    let gMoss: f32 = mossed(", "    topTold();\n    let gMoss: f32 = mossed("),
    at(NEAR, "        var h: f32 = litterOver(gaS * hA + gbS * hB, gSole, o);\n", "        var h: f32 = overTold(gaS * hA + gbS * hB, gSole, o, select(gKb, gKa, gaS >= 0.5), px);\n"),
    at(
        NEAR,
        "    c = groundToned_(c, stone_, gT.x, gA, gB, gBy, gAt, gPlanes, px) * (1.0 - 0.15 * gHollow * gDeep);\n",
        "    c = scaledTold(c, gT.x, gA, gB, gBy, gAt, gPlanes, px) * (1.0 - 0.15 * gHollow * gDeep);\n    laidTold(&c, &gT, gAt.xz, gdx.xz, gdy.xz, gKa, gKb, gBy, px);\n",
    ),
    // (How clear ice shines, as wet ground does.)
    at(NEAR, "  if (wetGround_ > 0.0) {\n    c += (1.0 - planet)", "  c += shineTold(look_, from_, landAmbient_ * sky, landDirect_ * open_);\n  if (wetGround_ > 0.0) {\n    c += (1.0 - planet)"),
    at("made/ground", "//! uses: ", "//! uses: textures/told, "),
    at("made/ground", "  *wood = turf.y;\n", "  turf = turfTold(turf);\n  *wood = turf.y;\n"),
    // (The flat flecks strewn over bare ground: none on a proposition.)
    at("made/ground", "  return vec3f(smoothstep(-e, e, w - abs(q.y)) *", "  return vec3f(strewnTold() * smoothstep(-e, e, w - abs(q.y)) *"),
    // What is looked at under it: one of its sizes alone, its hexagons.
    at("made/groundPaint", "//! uses: ", "//! uses: textures/told, "),
    at(
        "made/groundPaint",
        "    let keep: f32 = 1.0 - smoothstep(G_REPEAT[s] / 24.0, G_REPEAT[s] / 12.0, px);\n",
        "    let keep: f32 = sizeTold(s) * (1.0 - smoothstep(G_REPEAT[s] / 24.0, G_REPEAT[s] / 12.0, px));\n",
    ),
    at("made/groundPaint", "  var sum: vec3f = vec3f(0.0);\n", "  edgeTold(sharp);\n  var sum: vec3f = vec3f(0.0);\n"),
    // A proposition laid its own way: which of its two faces at which size, which its depth is read of, how deep it is.
    at("made/groundPaint", "  let uv: vec2f = r * p * k;\n", "  let layer: i32 = layerTold(own_, m, s);\n  let uv: vec2f = r * p * k;\n"),
    at("made/groundPaint", "  let s: i32 = select(1, 0, m == 1 || m == 3 || m == 6 || m > 10);\n", "  let s: i32 = deepAtTold(select(1, 0, m == 1 || m == 3 || m == 6 || m > 10));\n"),
    at("made/groundPaint", "  let lod: f32 = max(0.0, log2(", "  let layer: i32 = layerTold(own_, m, s);\n  let lod: f32 = max(0.0, log2("),
    at(NEAR, "gaS * G_DEPTH[gA] + gbS * G_DEPTH[gB];", "gaS * depthTold(G_DEPTH[gA], gA) + gbS * depthTold(G_DEPTH[gB], gB);"),
];
/// Whole modules in the place of others: the land's tiles of no fire, nothing far (`draw/shaders/programs.txt`, tile 4), no air between, no ring, no shade, no lamp.
const SWAPS: [(&str, &str); 11] = [
    ("sums", "sums_card"),
    ("fires", "no_fire"),
    ("made/fire", "no_fire"),
    ("made/firePaint", "no_fire"),
    ("planet", "no_planet"),
    ("made/pass_colour", NEAR),
    ("made/airNear", "no_air"),
    ("made/airFar", "no_air"),
    ("rings", "textures/no_rings"),
    ("made/light", "textures/no_shade"),
    ("made/lamps", "textures/no_lamps"),
];

/// The rule that paints a kind, in the module that has it: the game's goes by another name where a proposition takes its place.
const PAINTED: Place = at("made/inputs", "fn painted(uv: vec2f) -> vec2f {\n", "fn paintedToday(uv: vec2f) -> vec2f {\n");
const PROPOSED: &str = "textures/proposed";

/// The game's shaders and the viewer's, by their names, as they are on the disk.
pub struct Files(Vec<(String, String)>);

impl Files {
    /// `rust/` told.
    pub fn read(root: &Path) -> Result<Files, String> {
        let mut all = files(&[&root.join("draw/shaders"), &root.join("world/rules")])?;
        all.extend(files(&[&root.join("ascended/shaders")])?.into_iter().map(|(n, t)| (format!("textures/{n}"), t)));
        Ok(Files(all))
    }

    /// The two places that say which face is laid, alike, their number told by another name for `PLACES` to choose from.
    fn faces(&mut self) -> Result<(), String> {
        let (_, text) = self.0.iter_mut().find(|m| m.0 == "made/groundPaint").ok_or("no made/groundPaint")?;
        let own = "  let layer: i32 = m * 2 + ";
        if text.matches(own).count() != 2 {
            return Err(format!("made/groundPaint: \"{}\" is not there twice: the Texture Viewer's cut is to follow it", own.trim()));
        }
        *text = text.replace(own, "  let own_: i32 = m * 2 + ");
        Ok(())
    }
    fn cut(&mut self, p: &Place) -> Result<(), String> {
        let (_, text) = self.0.iter_mut().find(|(n, _)| n == p.module).ok_or(format!("{}.wgsl is not there: ascended/src/textures/cut.rs", p.module))?;
        let first = || p.words.trim().lines().next().unwrap_or("").to_string();
        let mut found = text.match_indices(p.words).map(|(k, _)| k);
        let (Some(from), None) = (found.next(), found.next()) else {
            return Err(format!("{}.wgsl: \"{}\" is not there once any more: ascended/src/textures/cut.rs is to say where to cut it now", p.module, first()));
        };
        let to = match p.until {
            None => from + p.words.len(),
            Some(u) => from + text[from..].find(u).ok_or(format!("{}.wgsl: nothing past \"{}\" begins \"{u}\"", p.module, first()))?,
        };
        text.replace_range(from..to, p.put);
        Ok(())
    }

    /// The game's shaders read their tables of numbers from one block, each at its place: one more, of the viewer's own, would have moved those after it, and
    /// the game's ground be drawn from another's numbers with nothing said (2026-12-24: its colours were wrong and its stones in shreds).
    fn whole(self) -> Result<Library, String> {
        let own = |n: &str| n.starts_with("textures/");
        if let Some((n, line)) = self.0.iter().filter(|(n, _)| own(n)).find_map(|(n, t)| t.lines().find(|l| l.starts_with("const ") && l.contains("array<")).map(|l| (n, l))) {
            return Err(format!("{n}.wgsl: \"{}\" is a table: choose by a switch, the game's own tables would be moved by it", line.split(" = ").next().unwrap_or(line)));
        }
        Library::of(self.0)
    }

    /// What the viewer is held against (`tests/textures.rs`): the game's near pass as the game has it, where no fire is, nothing far and no air
    /// between (as over a world without any); and the piece of ground written as the game's `pack` writes its land, for that pass to draw.
    pub fn games(self) -> Result<Joined, String> {
        let l = self.whole()?;
        l.joined_with("pass/colour", &["pixels"], true, &swaps_of(&SWAPS[..8]))
    }
    pub fn written(mut self) -> Result<Joined, String> {
        self.faces()?;
        for p in &PLACES {
            self.cut(p)?;
        }
        self.whole()?.joined_with("textures/written", &["pixels"], true, &swaps_of(&SWAPS))
    }
    /// What draws the piece of ground: its corners, its pixels.
    pub fn ground(mut self) -> Result<[Joined; 2], String> {
        self.faces()?;
        for p in &PLACES {
            self.cut(p)?;
        }
        let l = self.whole()?;
        Ok([l.joined("pass/window", &["corners"], true)?, l.joined_with("textures/viewed", &["pixels"], true, &swaps_of(&SWAPS))?])
    }
    /// What paints a layer: its corners; its pixels, by the game's rules, or for a kind by a proposition's (its text); what makes its half sizes.
    pub fn paint(self, proposed: Option<&str>) -> Result<[Joined; 3], String> {
        self.painted(proposed, false)
    }
    /// So too for what is laid on a kind, a sheet of things: its slopes are of heights much taller for its side (`laid_on.wgsl` `ON_RELIEF_`).
    pub fn paint_things(self, sheet: &str) -> Result<[Joined; 3], String> {
        self.painted(Some(sheet), true)
    }
    fn painted(mut self, proposed: Option<&str>, things: bool) -> Result<[Joined; 3], String> {
        if things {
            self.cut(&at("made/pass_paint", "  let relief: f32 = 0.012;\n", "  let relief: f32 = 0.16;\n"))?;
        }
        if let Some(text) = proposed {
            self.cut(&PAINTED)?;
            // (Whatever its kind, or those with looks of their own went on being painted by the game's.)
            self.cut(&at("made/pass_paint", "groundFace_(fr.u_paint_material, ", "painted("))?;
            self.cut(&at("made/pass_paint", "//! uses: ", "//! uses: textures/proposed, "))?;
            // (What the game's rules are made of may be used in it, whether it says so or not: after its own lines, which keep their numbers.)
            let uses = if text.contains("//! uses:") { "" } else { "\n//! uses: bound, made/blocks, made/groundPaint, made/inputs\n" };
            self.0.push((PROPOSED.into(), format!("{}{uses}", text.replace("\r\n", "\n"))));
        }
        let l = self.whole()?;
        let sums = [("sums".to_string(), "sums_card".to_string())];
        Ok([l.joined("pass/window", &["corners"], true)?, l.joined_with("pass/paint", &["pixels"], true, &sums)?, l.joined_with("pass/halve", &["pixels"], true, &sums)?])
    }
}
/// Where the stones' paint goes on to those proposed (`faced.rs`, ascended/shaders/faced.wgsl): their colour, their relief, their edges, their
/// lichens and their moss in the place of the game's; their stains as the game has them.
const FACED: [Place; 6] = [
    at("pass/stones", "  gl_FragCoord = in.at;\n", "  gl_FragCoord = in.at;\n  facedMiddle_ = 0.5 - floor(in.at.xy) % 2.0;\n"),
    at("stones/paint", "//! uses: ", "//! uses: textures/faced, "),
    at("stones/paint", "  rockPx_ = px;\n", "  rockPx_ = px;\n  let facedX_: vec3f = dpdx(at);\n  let facedY_: vec3f = dpdy(at);\n  facedBed_ = vec3f(bed, dpdx(bed), dpdy(bed));\n  facedTurnX_ = dpdxCoarse(*n);\n  facedTurnY_ = dpdyCoarse(*n);\n  facedRim_ = vec2f(dpdxCoarse(edge_), dpdyCoarse(edge_));\n"),
    at(
        "stones/paint",
        "  // Its relief: uneven, as the light shows it",
        "  if (facedIs_(kind)) { c = facedStone_(kind, at, *n, stone, own, edge_, worn.y, broad, facedX_, facedY_); }\n  // Its relief: uneven, as the light shows it",
    ),
    at("stones/paint", "  climb = climb * aslant;\n", "  climb = climb * aslant;\n  if (facedIs_(kind)) { climb = facedClimb_; }\n"),
    at(
        "stones/paint",
        "  // Lichens: round crusts in companies",
        "  if (facedIs_(kind)) {\n    return facedLife_(c, kind, at, n, n0, stone, vec2f(grows.x * worn.w, grows.y * worn.z), q, vec4f(broad, mid, patches.zw), vec3f(light, up, shade), own, facedX_, facedY_);\n  }\n  // Lichens: round crusts in companies",
    ),
];
impl Files {
    /// What draws the stones near, those past the first of the kinds shown by the paints proposed: its corners, its pixels. `told`: the numbers of
    /// ascended/shaders/faced.wgsl, by their names.
    pub fn stones(mut self, told: &[(&str, i32)]) -> Result<[Joined; 2], String> {
        for p in &FACED {
            self.cut(p)?;
        }
        let (_, text) = self.0.iter_mut().find(|(n, _)| n == "textures/faced").ok_or("ascended/shaders/faced.wgsl is not there")?;
        for (name, v) in told {
            let line = format!("const {name}: i32 = 0;");
            if !text.contains(&line) {
                return Err(format!("faced.wgsl has no \"{line}\""));
            }
            *text = text.replace(&line, &format!("const {name}: i32 = {v};"));
        }
        let (l, sums) = (Library::of(self.0)?, swaps_of(&SWAPS[..1]));
        Ok([l.joined_with("pass/stones_corners", &["corners"], true, &sums)?, l.joined_with("pass/stones", &["pixels"], true, &sums)?])
    }
}
fn swaps_of(some: &[(&str, &str)]) -> Vec<(String, String)> {
    some.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
}

/// What is wrong with a proposition, short: by its file's line, if it is there that it is.
pub fn at_its_line(said: String) -> String {
    let line = said.split_once("(textures/proposed.wgsl:").and_then(|(_, r)| r.split_once(')')).map(|(n, _)| n);
    match (line, said.lines().next()) {
        (Some(n), Some(what)) => format!("line {n}: {}", what.trim_start_matches("error: ")),
        _ => said,
    }
}
/// A text checked, what is wrong with it said by the line of the file it is from (a proposition's by its own name).
pub fn checked(name: &str, j: &Joined) -> Result<make::wgsl::Parsed, String> {
    make::wgsl::parsed(name, &j.text).map_err(|e| make::programs::placed(&e, j))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> &'static Path {
        Path::new("..")
    }

    /// Each place the game's ground is cut at is there, once, and what comes of it is a program: said here, the day one of its lines changes.
    #[test]
    fn the_games_ground_is_cut_where_it_is() {
        let [corners, pixels] = Files::read(root()).and_then(Files::ground).unwrap_or_else(|e| panic!("{e}"));
        checked("the corners", &corners).unwrap_or_else(|e| panic!("{e}"));
        let p = checked("the ground", &pixels).unwrap_or_else(|e| panic!("{e}"));
        let names: Vec<&str> = p.module.global_variables.iter().filter(|(_, g)| g.binding.as_ref().is_some_and(|b| b.group == 3)).filter_map(|(_, g)| g.name.as_deref()).collect();
        assert!(names.contains(&"u_things_") && names.contains(&"pieceTold_"), "{names:?}");
        // (What the viewer is held against, by tests/textures.rs, are programs too.)
        for made in [Files::games, Files::written] {
            let j = Files::read(root()).and_then(made).unwrap_or_else(|e| panic!("{e}"));
            checked("held against", &j).unwrap_or_else(|e| panic!("{e}"));
        }
        assert!(!names.iter().any(|n| ["u_g", "u_onceN", "rings", "u_ringColour"].contains(n)), "what is laid of a world's land is not read: {names:?}");
    }

    /// A proposition's rule paints in the place of the game's, may use what that is made of, and what is wrong with it is said by its own line.
    #[test]
    fn a_proposition_paints_in_its_kinds_place() {
        let good = "fn painted(uv: vec2f) -> vec2f {\n  return vec2f(0.5 + 0.2 * (fbm(uv, 12, 3) - 0.5), paintedToday(uv).y);\n}\n";
        let [_, paint, halve] = Files::read(root()).and_then(|f| f.paint(Some(good))).unwrap_or_else(|e| panic!("{e}"));
        checked("the paint", &paint).unwrap_or_else(|e| panic!("{e}"));
        checked("its half sizes", &halve).unwrap_or_else(|e| panic!("{e}"));
        let bad = "fn painted(uv: vec2f) -> vec2f {\n  let a = 1.0;\n  return uv + nothing;\n}\n";
        let [_, paint, _] = Files::read(root()).and_then(|f| f.paint(Some(bad))).unwrap_or_else(|e| panic!("{e}"));
        let said = checked("the paint", &paint).err().unwrap_or_default();
        assert_eq!(at_its_line(said), "line 3: no definition in scope for identifier: `nothing`");
        let table = "const MUCH_: array<f32, 2> = array<f32, 2>(0.1, 0.2);\n".to_string() + good;
        assert!(Files::read(root()).and_then(|f| f.paint(Some(&table))).is_err_and(|e| e.contains("MUCH_") && e.contains("a table")), "the game's tables would be moved");
    }

    /// The stones' own program with a rock's paints in it, broken and worn, and each of those paints.
    #[test]
    fn every_rocks_paint_is_a_program() {
        for (worn, beds) in [(0, 0), (1, 1), (0, 2), (1, 3), (0, 4)] {
            let told = [("FACED_FIRST_", 3), ("FACED_MANY_", 3), ("FACED_WORN_", worn), ("FACED_LAYER_", world::moment::LAYERS as i32), ("FACED_RIND_", 3), ("FACED_BEDS_", beds), ("FACED_LUMPS_", i32::from(beds == 0)), ("FACED_MAT_", 0x20_60_40), ("FACED_TUFTS_", 0x20_60_50)];
            for j in Files::read(root()).and_then(|f| f.stones(&told)).unwrap_or_else(|e| panic!("{e}")) {
                checked("the stones as proposed", &j).unwrap_or_else(|e| panic!("{e}"));
            }
        }
        for rock in &crate::textures::faced::ROCKS {
            for name in rock.files(root()) {
                let text = std::fs::read_to_string(&name).expect("its text");
                let [_, paint, _] = Files::read(root()).and_then(|f| f.paint(Some(&text))).unwrap_or_else(|e| panic!("{name:?}: {e}"));
                checked("the paint", &paint).unwrap_or_else(|e| panic!("{name:?}: {}", at_its_line(e)));
            }
        }
    }

    /// Every proposition kept is a program: a tool it paints with changed, said here and not on its page.
    #[test]
    fn every_proposition_is_a_program() {
        let mut all = 0;
        for kind in std::fs::read_dir("textures").expect("their folder").flatten() {
            for file in std::fs::read_dir(kind.path()).expect("a kind's").flatten().filter(|f| f.path().is_file()) {
                let (name, text) = (file.path(), std::fs::read_to_string(file.path()).expect("its text"));
                let [_, paint, _] = Files::read(root()).and_then(|f| f.paint(Some(&text))).unwrap_or_else(|e| panic!("{name:?}: {e}"));
                checked("the paint", &paint).unwrap_or_else(|e| panic!("{name:?}: {}", at_its_line(e)));
                all += 1;
            }
        }
        assert!(all >= 9, "{all}");
    }
}
