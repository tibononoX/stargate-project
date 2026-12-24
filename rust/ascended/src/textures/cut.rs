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
const PLACES: [Place; 13] = [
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
    at("made/ground", "//! uses: ", "//! uses: textures/told, "),
    at("made/ground", "  *wood = turf.y;\n", "  turf = turfTold(turf);\n  *wood = turf.y;\n"),
    // What is looked at under it: one of its sizes alone, its hexagons.
    at("made/groundPaint", "//! uses: ", "//! uses: textures/told, "),
    at(
        "made/groundPaint",
        "    let keep: f32 = 1.0 - smoothstep(G_REPEAT[s] / 24.0, G_REPEAT[s] / 12.0, px);\n",
        "    let keep: f32 = sizeTold(s) * (1.0 - smoothstep(G_REPEAT[s] / 24.0, G_REPEAT[s] / 12.0, px));\n",
    ),
    at("made/groundPaint", "  var sum: vec3f = vec3f(0.0);\n", "  edgeTold(sharp);\n  var sum: vec3f = vec3f(0.0);\n"),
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

    /// What the viewer is held against (`tests/textures.rs`): the game's near pass as the game has it, where no fire is, nothing far and no air
    /// between (as over a world without any); and the piece of ground written as the game's `pack` writes its land, for that pass to draw.
    pub fn games(self) -> Result<Joined, String> {
        let l = Library::of(self.0)?;
        l.joined_with("pass/colour", &["pixels"], true, &swaps_of(&SWAPS[..8]))
    }
    pub fn written(mut self) -> Result<Joined, String> {
        for p in &PLACES {
            self.cut(p)?;
        }
        Library::of(self.0)?.joined_with("textures/written", &["pixels"], true, &swaps_of(&SWAPS))
    }
    /// What draws the piece of ground: its corners, its pixels.
    pub fn ground(mut self) -> Result<[Joined; 2], String> {
        for p in &PLACES {
            self.cut(p)?;
        }
        let l = Library::of(self.0)?;
        Ok([l.joined("pass/window", &["corners"], true)?, l.joined_with("textures/viewed", &["pixels"], true, &swaps_of(&SWAPS))?])
    }
    /// What paints a layer: its corners; its pixels, by the game's rules, or for a kind by a proposition's (its text); what makes its half sizes.
    pub fn paint(mut self, proposed: Option<&str>) -> Result<[Joined; 3], String> {
        if let Some(text) = proposed {
            self.cut(&PAINTED)?;
            self.cut(&at("made/pass_paint", "//! uses: ", "//! uses: textures/proposed, "))?;
            // (What the game's rules are made of may be used in it, whether it says so or not: after its own lines, which keep their numbers.)
            let uses = if text.contains("//! uses:") { "" } else { "\n//! uses: bound, made/blocks, made/groundPaint, made/inputs\n" };
            self.0.push((PROPOSED.into(), format!("{}{uses}", text.replace("\r\n", "\n"))));
        }
        let l = Library::of(self.0)?;
        let sums = [("sums".to_string(), "sums_card".to_string())];
        Ok([l.joined("pass/window", &["corners"], true)?, l.joined_with("pass/paint", &["pixels"], true, &sums)?, l.joined_with("pass/halve", &["pixels"], true, &sums)?])
    }
}
/// Where the stones' paint goes on to those proposed (`faced.rs`, ascended/shaders/faced.wgsl): their colour and their relief in the place of the game's, what
/// lies on them (lichens, moss, stains) as the game has it.
const FACED: [Place; 4] = [
    at("stones/paint", "//! uses: ", "//! uses: textures/faced, "),
    at("stones/paint", "  rockPx_ = px;\n", "  rockPx_ = px;\n  let facedX_: vec3f = dpdx(at);\n  let facedY_: vec3f = dpdy(at);\n  facedBed_ = vec3f(bed, dpdx(bed), dpdy(bed));\n"),
    at(
        "stones/paint",
        "  // Its relief: uneven, as the light shows it",
        "  if (facedIs_(kind)) { c = facedStone_(kind, at, *n, stone, own, edge_, worn.y, broad, facedX_, facedY_); }\n  // Its relief: uneven, as the light shows it",
    ),
    at("stones/paint", "  climb = climb * aslant;\n", "  climb = climb * aslant;\n  if (facedIs_(kind)) { climb = facedClimb_; }\n"),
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
        assert!(names.contains(&"u_ground") && names.contains(&"pieceTold_"), "{names:?}");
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
    }

    /// The stones' own program with a rock's paints in it, broken and worn, and each of those paints.
    #[test]
    fn every_rocks_paint_is_a_program() {
        for (worn, beds) in [(0, 0), (1, 1), (0, 2), (1, 3)] {
            let told = [("FACED_FIRST_", 3), ("FACED_MANY_", 3), ("FACED_WORN_", worn), ("FACED_LAYER_", 22), ("FACED_RIND_", 3), ("FACED_BEDS_", beds)];
            for j in Files::read(root()).and_then(|f| f.stones(&told)).unwrap_or_else(|e| panic!("{e}")) {
                checked("the stones as proposed", &j).unwrap_or_else(|e| panic!("{e}"));
            }
        }
        for rock in &crate::textures::faced::ROCKS {
            for letter in rock.letters {
                let name = root().join("ascended/textures/stones").join(rock.folder).join(letter).with_extension("wgsl");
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
