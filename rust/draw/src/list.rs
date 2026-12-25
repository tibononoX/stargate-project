use crate::bound::made::PROGRAMS;

/// What the passes of a frame make for one another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Res {
    /// What the land's colour needs at each pixel, four layers.
    Packed,
    /// The coarsest pieces' normal, worked out where it is seen.
    Normal,
    /// The land's depth, its marks with it (a stencil).
    Depth,
    Colour,
    Tiles,
    Drawn,
    Burning,
    /// The frame smoothed, as the next one reads it back; and that, kept from frame to frame.
    Smoothed,
    History,
    /// The sun's light spread toward it, at a quarter of the size.
    Shafts,
    View,
    /// Kept from frame to frame, drawn again as the eye climbs.
    FarAir,
    Screen,
}

/// What a name bound by a shader is, if a pass makes it.
pub fn made_by_a_pass(name: &str) -> Option<Res> {
    Some(match name {
        "u_g" => Res::Packed,
        "u_onceN" => Res::Normal,
        "u_onceColor" => Res::Colour,
        "u_onceDepth" | "marks" => Res::Depth,
        "tiles" => Res::Tiles,
        "drawn" => Res::Drawn,
        "burning" => Res::Burning,
        "u_farAirs" => Res::FarAir,
        "u_view" => Res::View,
        "u_smoothed" => Res::Smoothed,
        "u_before" => Res::History,
        "u_shafts" => Res::Shafts,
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    Always,
    /// Only as the eye climbs.
    Climbing,
    /// Only where there is a screen.
    Shown,
    /// The frame's end while each program gives the screen's numbers by itself (`Scene::new_light` off).
    Today,
    /// Its end while the scene's picture holds light, which one pass gives to the screen (`Scene::new_light`).
    NewLight,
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
    drawn("coarse", &["coarse"], &[Res::Packed], &[(Res::Normal, true)], Some((Res::Depth, Deep::Read))),
    Pass { name: "sort", programs: &["sort"], reads: &[Res::Packed, Res::Depth], into: Into::Lists(&[Res::Tiles, Res::Drawn, Res::Burning]), when: When::Always },
    drawn("mark", &["mark"], &[Res::Packed, Res::Tiles, Res::Drawn], &[], Some((Res::Depth, Deep::Marks))),
    // (What stands on the land first, the land's colour after, only where none of it is nearer: each clears the land's mark where it is drawn, so ground
    // under trees, grass or the jumper is never worked out. None of it is laid over what is there: the same picture in either order.)
    // (What lies among the trees, by its model's corners.)
    drawn("things", &["gate", "dhd", "person", "ship", "stones", "sownFar", "stoneFar", "blades", "cards"], &[Res::FarAir], &[(Res::Colour, true)], Some((Res::Depth, Deep::On))),
    // (The trees by their corners: where they are the nearest.)
    // (Their depth alone first, then lit where theirs is the nearest: each pixel once, however many leaves lie behind it.)
    // (A world's own things the same, its bushes' leaves as thick.)
    drawn("early", &["trees_early", "sown_early"], &[Res::FarAir], &[], Some((Res::Depth, Deep::On))),
    drawn("trees", &["trees", "sown"], &[Res::FarAir], &[(Res::Colour, false)], Some((Res::Depth, Deep::Read))),
    // (Those farther, by their pictures from all sides: each pixel at the depth its picture has there.)
    drawn("afar", &["afar"], &[Res::FarAir], &[(Res::Colour, false)], Some((Res::Depth, Deep::On))),
    // (Those farther still, each a dot as wide as it is seen, off its small pictures; groups of them in one farther yet.)
    drawn("dots", &["dots"], &[Res::FarAir], &[(Res::Colour, false)], Some((Res::Depth, Deep::On))),
    // (The shade of what grows near over it, then the gate's lines, laid over their stone as much as they cover.)
    drawn("colour", &["colour", "under", "gateLines"], &[Res::Packed, Res::Normal, Res::Burning, Res::FarAir, Res::Depth], &[(Res::Colour, false)], Some((Res::Depth, Deep::Read))),
    // (Another world's land first, where its own scene drew it nearer than all this one's: the sky then only where neither drew anything.)
    drawn("sky", &["others", "sky", "over", "overLight"], &[], &[(Res::Colour, false)], Some((Res::Depth, Deep::On))),
    // (What is seen through, last, over all that is behind it: the event horizon, its depth first, and the kawoosh laid on the view; the place behind the
    // water in the world's stead once the eye is past it, and the outline left in the water (`through.rs`); then the jumper's
    // glass and its glows, over all that is seen through them or round them, the sky too.)
    // (All that stands drawn, and the water's place, how much of its suns' discs they leave seen: read a frame or two later.)
    drawn("through", &["sheetdeep", "sunseen", "sheet", "lay", "beyond", "beyondHim", "imprint", "shipGlass", "shipGlow"], &[Res::FarAir], &[(Res::Colour, false)], Some((Res::Depth, Deep::On))),
    // (Its end is one of two, by the switch of the new light: the next three, or the three after them.)
    Pass { when: When::Today, ..drawn("smooth", &["smooth"], &[Res::Colour, Res::Depth, Res::History], &[(Res::View, true), (Res::Smoothed, true)], None) },
    // (The sun's light through what stands before it, spread from round it, then laid over the view: none while it is not near the view.)
    Pass { when: When::Today, ..drawn("rays", &["rays"], &[Res::View], &[(Res::Shafts, true)], None) },
    Pass { when: When::Today, ..drawn("shafts", &["shafts"], &[Res::Shafts], &[(Res::View, false)], None) },
    // (Edges smoothed in light; the sun's light spread out of it; then all of it given to the screen, once.)
    Pass { when: When::NewLight, ..drawn("smoothLight", &["smoothLight"], &[Res::Colour, Res::Depth, Res::History], &[(Res::Smoothed, true)], None) },
    Pass { when: When::NewLight, ..drawn("raysLight", &["raysLight"], &[Res::Smoothed, Res::Depth], &[(Res::Shafts, true)], None) },
    Pass { when: When::NewLight, ..drawn("tone", &["tone"], &[Res::Smoothed, Res::Shafts, Res::Depth], &[(Res::View, true)], None) },
    // (What its HUD lays on the land itself, by the depth it was drawn with. What is seen of the jumper's speed: the air its nose heats, the grains it goes by in space. Then its HUD on its glass, at the glass's depth: what the
    // cockpit has nearer hides it; a display's pane asks how much land is behind it.)
    drawn("hud", &["onland", "sped", "hud"], &[Res::Depth], &[(Res::View, false)], Some((Res::Depth, Deep::Read))),
    drawn("keep", &["keep"], &[Res::Smoothed], &[(Res::History, true)], None),
    Pass { when: When::Shown, ..drawn("show", &["show"], &[Res::View], &[(Res::Screen, true)], None) },
];

impl Pass {
    fn parts(&self) -> (&'static [Res], &'static [(Res, bool)], Option<(Res, Deep)>, Option<Res>) {
        match self.into {
            Into::Lists(l) => (l, &[], None, None),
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
        let mut made = vec![Res::FarAir, Res::History];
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
                    p.bound().contains(r) || p.goes_on().any(|o| o == *r) || *r == Res::Drawn || matches!(p.into, Into::Colours { depth: Some((d, _)), .. } if d == *r),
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
        assert_eq!(run(&[Res::Packed]), ["pack"]);
        assert_eq!(run(&[Res::FarAir]), ["air"]);
    }

    /// Whichever end a frame has, the view, what is kept for the next frame and the sun's spread light are each made in it before they are read, and the two never mix.
    #[test]
    fn each_of_its_two_ends_is_whole() {
        for end in [When::Today, When::NewLight] {
            let other = if end == When::Today { When::NewLight } else { When::Today };
            let passes: Vec<&Pass> = FRAME.iter().filter(|p| p.when != other).collect();
            let mut made = vec![Res::FarAir, Res::History];
            for p in &passes {
                for r in p.reads.iter().copied().chain(p.goes_on()) {
                    assert!(made.contains(&r), "{end:?}: {} reads {r:?}, not made yet", p.name);
                }
                made.extend(p.writes());
            }
            assert!([Res::View, Res::Smoothed, Res::Shafts, Res::Screen].iter().all(|r| made.contains(r)), "{end:?}");
            assert_eq!(passes.iter().filter(|p| p.when == end).count(), 3, "{end:?}");
        }
    }
}
