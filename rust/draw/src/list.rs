use crate::bound::made::PROGRAMS;

/// What the passes of a frame make for one another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Res {
    /// What the land's colour needs at each pixel, four layers.
    Packed,
    /// The coarsest pieces' normal, worked out where it is seen.
    Normal,
    /// The paint of the walls of rock in view, three layers (`walls.wgsl`), kept from frame to frame; and as it was a frame ago: two, that take turns.
    Walls,
    WallsWere,
    /// The land's depth, its marks with it (a stencil).
    Depth,
    /// That at the window's size, where the frame is drawn at fewer points than the window has (`pictures::Size`); else `Depth` itself.
    Near,
    Colour,
    /// The water near the eye as it lies seen from above; the depth of its moved top (`waters.rs`).
    Beds,
    Topped,
    /// The same as it was before the water's top was laid over it, which reads what is under it there.
    Behind,
    Tiles,
    Drawn,
    Burning,
    /// The frame smoothed, as the next one reads it back; and that, kept from frame to frame.
    Smoothed,
    History,
    /// The sun's light spread toward it, at a quarter of the size.
    Shafts,
    /// The clouds near as this frame's rays found them, a quarter of the size (`pass/cloudMarch.wgsl`): their light, how far off they are; the same put together over the frames, at half the size
    /// (`pass/cloudKept.wgsl`), and as it was a frame ago.
    Marched,
    MarchedFar,
    CloudsNow,
    CloudsNowFar,
    CloudsWere,
    /// The shade the clouds lay and how high their tops stand towards the sun, at half the size (`pass/cloudCast.wgsl`).
    Cast,
    View,
    /// Kept from frame to frame, drawn again as the eye climbs.
    FarAir,
    /// What each far tree seen as a dot is told, a point each.
    Dotted,
    Screen,
}

/// What a name bound by a shader is, if a pass makes it.
pub fn made_by_a_pass(name: &str) -> Option<Res> {
    Some(match name {
        "u_g" => Res::Packed,
        "u_onceN" => Res::Normal,
        "u_walls" => Res::Walls,
        "u_wallsWere" => Res::WallsWere,
        "u_onceColor" => Res::Colour,
        "u_behind" => Res::Behind,
        "u_onceDepth" | "marks" => Res::Depth,
        "tiles" => Res::Tiles,
        "drawn" => Res::Drawn,
        "burning" => Res::Burning,
        "u_farAirs" => Res::FarAir,
        "u_dotted" => Res::Dotted,
        "u_beds" => Res::Beds,
        "u_view" => Res::View,
        "u_smoothed" => Res::Smoothed,
        "u_before" => Res::History,
        "u_shafts" => Res::Shafts,
        "u_cloudMarched" => Res::Marched,
        "u_cloudMarchedFar" => Res::MarchedFar,
        "u_cloudsNow" => Res::CloudsNow,
        "u_cloudsNowFar" => Res::CloudsNowFar,
        "u_cloudsWere" => Res::CloudsWere,
        "u_cloudCast" => Res::Cast,
        _ => return None,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deep {
    /// Both begun anew and kept.
    New,
    /// The marks alone written.
    Marks,
    /// Read only, both.
    Read,
    /// Depth gone on with.
    On,
}

/// How a pass draws: into what, each begun anew or gone on with; its depth; what its samples are made one into.
#[derive(Clone, Copy, Debug)]
pub enum Into {
    Colours { colours: &'static [(Res, bool)], depth: Option<(Res, Deep)>, one: Option<Res> },
    Lists(&'static [Res]),
    /// One picture copied whole into another as large.
    Copied(Res, Res),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    Always,
    /// Only as the eye climbs.
    Climbing,
    /// Only where there is a screen.
    Shown,
    /// Only where the world's clouds are drawn (`clouds.rs`).
    Clouded,
    /// Only where some of them are marched through (`clouds/columns.rs`).
    Marched,
    /// Only where some far trees are seen as dots.
    Dotted,
    /// Only where some of the land near may lie under water (`waters.rs`).
    Watered,
    /// Only where a cave near is open (`caves.rs`).
    Hollowed,
    /// Only where the frame is drawn at fewer points than the window has.
    Smaller,
}

pub struct Pass {
    pub name: &'static str,
    /// Its programs, without their kinds.
    pub programs: &'static [&'static str],
    pub reads: &'static [Res],
    pub into: Into,
    pub when: When,
}

const fn drawn(name: &'static str, programs: &'static [&'static str], reads: &'static [Res], colours: &'static [(Res, bool)], depth: Option<(Res, Deep)>) -> Pass {
    Pass { name, programs, reads, into: Into::Colours { colours, depth, one: None }, when: When::Always }
}

/// A frame, in its order. The marks: 1 the land, then 1 and a tile's kind above it; 2 the gate, 64 the person one plays, 0 what else stands before the land.
pub const FRAME: &[Pass] = &[
    Pass { when: When::Climbing, ..drawn("air", &["air"], &[], &[(Res::FarAir, true)], None) },
    drawn("pack", &["pack"], &[], &[(Res::Packed, true)], Some((Res::Depth, Deep::New))),
    // (The land taken away over a cave's mouth, and what of it stands behind that: caves.rs.)
    Pass { when: When::Hollowed, ..drawn("hollowed", &["caveLid", "caveHole"], &[], &[], Some((Res::Depth, Deep::On))) },
    Pass { when: When::Hollowed, ..drawn("behindIt", &["cavePack"], &[], &[(Res::Packed, false)], Some((Res::Depth, Deep::On))) },
    drawn("coarse", &["coarse"], &[Res::Packed], &[(Res::Normal, true)], Some((Res::Depth, Deep::Read))),
    Pass { name: "sort", programs: &["sort"], reads: &[Res::Packed, Res::Normal, Res::Depth], into: Into::Lists(&[Res::Tiles, Res::Drawn, Res::Burning]), when: When::Always },
    drawn("mark", &["mark"], &[Res::Packed, Res::Tiles, Res::Drawn], &[], Some((Res::Depth, Deep::Marks))),
    // (What stands on the land first, the land's colour after, only where none of it is nearer: each clears the land's mark where it is drawn, so ground
    // under trees, grass or the jumper is never worked out. None of it is laid over what is there: the same picture in either order.)
    // (Their depth alone first, then lit where theirs is the nearest: each pixel once, however many leaves lie behind it. The gate, the DHD and the ships
    // too: every wall and side of them behind another was lit, 2026-12-28.)
    // (A world's own things the same, its bushes' leaves as thick.)
    drawn("early", &["gate_early", "dhd_early", "ship_early", "trees_early", "sown_early"], &[Res::FarAir], &[], Some((Res::Depth, Deep::On))),
    // (What lies among the trees, by its model's corners.)
    drawn("things", &["gate", "dhd", "person", "ship", "stones", "cave", "sownFar", "stoneFar", "blades", "cards"], &[Res::FarAir], &[(Res::Colour, true)], Some((Res::Depth, Deep::On))),
    // (The trees by their corners: where they are the nearest.)
    drawn("trees", &["trees", "sown"], &[Res::FarAir], &[(Res::Colour, false)], Some((Res::Depth, Deep::Read))),
    // (Those farther, by their pictures from all sides: each pixel at the depth its picture has there.)
    drawn("afar", &["afar"], &[Res::FarAir], &[(Res::Colour, false)], Some((Res::Depth, Deep::On))),
    // (What each of those farther still is told, worked out once a tree: a point each, of a picture of their own.)
    Pass { when: When::Dotted, ..drawn("dotted", &["dotted"], &[Res::FarAir], &[(Res::Dotted, true)], None) },
    // (Those farther still, each a dot as wide as it is seen, off its small pictures; groups of them in one farther yet.)
    drawn("dots", &["dots"], &[Res::Dotted], &[(Res::Colour, false)], Some((Res::Depth, Deep::On))),
    // (The paint of its walls of rock, what of it was not kept from the frame before: read by the colour, as it reads the near ground's rings.)
    drawn("walls", &["wallsKept", "walls"], &[Res::Packed, Res::Normal, Res::Tiles, Res::Drawn, Res::FarAir, Res::WallsWere, Res::Depth], &[(Res::Walls, true)], Some((Res::Depth, Deep::Read))),
    // (The shade of what grows near over it, then the gate's lines, laid over their stone as much as they cover.)
    drawn("colour", &["colour", "under", "gateLines"], &[Res::Packed, Res::Normal, Res::Walls, Res::Burning, Res::FarAir, Res::Depth], &[(Res::Colour, false)], Some((Res::Depth, Deep::Read))),
    // (Another world's land first, where its own scene drew it nearer than all this one's: the sky then only where neither drew anything.)
    drawn("sky", &["others", "sky", "over"], &[], &[(Res::Colour, false)], Some((Res::Depth, Deep::On))),
    // (The water's top near the eye, over all that stands or lies under it, which it reads as it is so far: `waters.rs`.)
    // (How deep it is there first, from above; then its own depth alone, its waves standing before one another, so that each pixel of it is lit once.)
    Pass { when: When::Watered, ..drawn("beds", &["bed"], &[], &[(Res::Beds, true)], None) },
    Pass { when: When::Watered, ..drawn("topped", &["water_early"], &[Res::Beds], &[], Some((Res::Topped, Deep::New))) },
    Pass { name: "behind", programs: &[], reads: &[Res::Colour], into: Into::Copied(Res::Colour, Res::Behind), when: When::Watered },
    Pass { when: When::Watered, ..drawn("water", &["water"], &[Res::Packed, Res::Depth, Res::Beds, Res::Behind, Res::FarAir], &[(Res::Colour, false)], Some((Res::Topped, Deep::Read))) },
    // (Then its depth in all else's, for what goes by how far off what one sees is.)
    Pass { when: When::Watered, ..drawn("laid", &["water_laid"], &[Res::Beds], &[], Some((Res::Depth, Deep::On))) },
    // (A world's clouds from high up, over its land and round its edge, behind what stands nearer: by the depth.)
    // (Those near, marched through first, a ray of four a frame, and put together with the frames before.)
    Pass { when: When::Marched, ..drawn("cloudMarch", &["cloudMarch"], &[Res::Depth], &[(Res::Marched, true), (Res::MarchedFar, true)], None) },
    Pass { when: When::Marched, ..drawn("cloudKept", &["cloudKept"], &[Res::Depth, Res::Marched, Res::MarchedFar, Res::CloudsWere], &[(Res::CloudsNow, true), (Res::CloudsNowFar, true)], None) },
    Pass { name: "cloudsWere", programs: &[], reads: &[Res::CloudsNow], into: Into::Copied(Res::CloudsNow, Res::CloudsWere), when: When::Marched },
    // (What is as well asked at half the size.)
    Pass { when: When::Clouded, ..drawn("cloudCast", &["cloudCast"], &[Res::Depth], &[(Res::Cast, true)], None) },
    Pass { when: When::Clouded, ..drawn("clouds", &["clouds"], &[Res::Depth, Res::FarAir, Res::Cast, Res::CloudsNow, Res::CloudsNowFar], &[(Res::Colour, false)], Some((Res::Depth, Deep::Read))) },
    // (What is seen through, last, over all that is behind it: the event horizon, its depth first, and the kawoosh laid on the view; the place behind the
    // water in the world's stead once the eye is past it, and the outline left in the water (`through.rs`); then the jumper's
    // glass and its glows, over all that is seen through them or round them, the sky too.)
    // (All that stands drawn, and the water's place, how much of its suns' discs they leave seen: read a frame or two later.)
    drawn("through", &["sheetdeep", "sunseen", "sheet", "lay", "beyond", "beyondHim", "imprint", "shipGlass", "shipGlow"], &[Res::FarAir], &[(Res::Colour, false)], Some((Res::Depth, Deep::On))),
    // (Edges smoothed in light; the sun's light spread out of it; then all of it given to the screen, once.)
    drawn("smooth", &["smooth"], &[Res::Colour, Res::Depth, Res::History], &[(Res::Smoothed, true)], None),
    // (None while the sun is not near the view.)
    drawn("rays", &["rays"], &[Res::Smoothed, Res::Depth], &[(Res::Shafts, true)], None),
    drawn("tone", &["tone"], &[Res::Colour, Res::Smoothed, Res::Shafts, Res::Depth], &[(Res::View, true)], None),
    // (The depth for what is laid over the view: at its size.)
    Pass { when: When::Smaller, ..drawn("near", &["near"], &[Res::Depth, Res::View], &[], Some((Res::Near, Deep::New))) },
    // (What its HUD lays on the land itself, by the depth it was drawn with; the line round what the use key would act on. What is seen of the jumper's speed: the air its nose heats, the grains it goes by in space. Then its HUD on its glass, at the glass's depth: what the
    // cockpit has nearer hides it; a display's pane asks how much land is behind it, a name on the land how bright.)
    drawn("hud", &["onland", "outlined", "sped", "hud"], &[Res::Depth, Res::Smoothed], &[(Res::View, false)], Some((Res::Near, Deep::Read))),
    drawn("keep", &["keep"], &[Res::Smoothed], &[(Res::History, true)], None),
    Pass { when: When::Shown, ..drawn("show", &["show"], &[Res::View], &[(Res::Screen, true)], None) },
];

impl Pass {
    fn parts(&self) -> (&'static [Res], &'static [(Res, bool)], Option<(Res, Deep)>, Option<Res>) {
        match self.into {
            Into::Lists(l) => (l, &[], None, None),
            Into::Copied(_, to) => (&[], &[], None, Some(to)),
            Into::Colours { colours, depth, one } => (&[], colours, depth, one),
        }
    }
    pub fn writes(&self) -> impl Iterator<Item = Res> {
        let (lists, colours, depth, one) = self.parts();
        let deep = depth.filter(|(_, d)| *d != Deep::Read).map(|(r, _)| r);
        lists.iter().copied().chain(colours.iter().map(|(r, _)| *r)).chain(deep).chain(one)
    }
    /// What it goes on with, as it was left.
    pub fn goes_on(&self) -> impl Iterator<Item = Res> {
        let (_, colours, depth, _) = self.parts();
        let deep = depth.filter(|(_, d)| *d != Deep::New).map(|(r, _)| r);
        colours.iter().filter(|(_, new)| !new).map(|(r, _)| *r).chain(deep)
    }
    /// What its programs bind of what passes make.
    pub fn bound(&self) -> Vec<Res> {
        let of = |p: &&'static crate::bound::Program| self.programs.iter().any(|n| p.name.split('.').next() == Some(n));
        let mut all: Vec<Res> = PROGRAMS.iter().filter(of).flat_map(|p| p.own).filter_map(|b| made_by_a_pass(b.name)).collect();
        all.dedup();
        all
    }
}

/// The passes that count towards some results, and no others: one whose results nobody reads does not run.
pub fn needed(list: &[Pass], wanted: &[Res]) -> Vec<bool> {
    let mut wanted = wanted.to_vec();
    let mut out = vec![false; list.len()];
    // (Twice: what is kept for the next frame is read before the pass that makes it.)
    for _ in 0..2 {
        for (k, p) in list.iter().enumerate().rev() {
            if !out[k] && p.writes().any(|w| wanted.contains(&w)) {
                out[k] = true;
                wanted.extend(p.reads);
                wanted.extend(p.goes_on());
            }
        }
    }
    out
}

/// From which pass to which each thing is in use.
pub fn life(list: &[Pass], r: Res) -> Option<(usize, usize)> {
    let uses = |p: &Pass| p.reads.contains(&r) || p.writes().chain(p.goes_on()).any(|o| o == r);
    Some((list.iter().position(uses)?, list.iter().rposition(uses)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_pass_reads_what_is_already_made() {
        let mut made = vec![Res::FarAir, Res::History, Res::WallsWere, Res::CloudsWere];
        for p in FRAME {
            for r in p.reads.iter().copied().chain(p.goes_on()) {
                assert!(made.contains(&r), "{} reads {r:?}, not made yet", p.name);
            }
            made.extend(p.writes());
        }
    }

    #[test]
    fn each_pass_says_what_its_programs_read() {
        for p in FRAME {
            for r in p.bound() {
                assert!(p.reads.contains(&r) || p.writes().any(|o| o == r), "{} binds {r:?} and does not say so", p.name);
            }
            for r in p.reads {
                assert!(
                    p.bound().contains(r) || p.goes_on().any(|o| o == *r) || *r == Res::Drawn || matches!(p.into, Into::Copied(from, _) if from == *r) || matches!(p.into, Into::Colours { depth: Some((d, _)), .. } if d == *r),
                    "{} says it reads {r:?} and does not",
                    p.name
                );
            }
        }
    }

    #[test]
    fn a_pass_nobody_reads_does_not_run() {
        let run = |wanted: &[Res]| FRAME.iter().zip(needed(FRAME, wanted)).filter(|(_, n)| *n).map(|(p, _)| p.name).collect::<Vec<_>>();
        assert_eq!(run(&[Res::Screen]).len(), FRAME.len());
        assert!(!run(&[Res::View]).contains(&"show"));
        assert!(!run(&[Res::Packed]).iter().any(|n| ["smooth", "tone", "keep", "show"].contains(n)));
        assert_eq!(run(&[Res::FarAir]), ["air"]);
    }
}
