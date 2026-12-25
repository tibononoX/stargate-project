//! A trip through the wormhole and what the card is told as it is drawn, against today's: eight trips, some 6,800 frames (`tripDrawn.jsonl`: what
//! each was asked before it, the trip's numbers after, what it gives to see, and every step the card was told), written by
//! `tools/today/answers/tripDrawn.ts` from today's `Trip` and `WormholeRenderer` on a card that writes down what it is told: between worlds the show
//! names and along ways made for it (one straight, two that wind more than their tube bears), by the game's numbers and two other sets, on windows of
//! several sizes (one resized on the way), a world there early, late (the tunnel round one again), as the stars close in, as one steps in, never;
//! less motion; frames of a sixtieth of a second and uneven ones, a card that keeps halves and one that keeps bytes. Held: the tube of each way; the
//! trip's numbers and what it gives to see each frame (64 bits; its lists the 32 they are kept in); the rings handed over; every step in order with
//! the card's state; the uniforms in the order they were first told, their numbers as the card keeps them (the pictures' units left out); the tube's
//! mesh and the cube of clouds; the pure parts at a few places. The numbers of 32 bits a step apart at the most (none is), those of 64 within a
//! thousand-millionth (a sine is not always today's in its last place): how many are not to the bit is said. Where today's answers are not at hand,
//! nothing is held.
#![allow(clippy::unwrap_used)]
use sim::trip::clouds::{CLOUDS, clouds_of};
use sim::trip::rings::{RINGS, ROWS, Sway, ring_at, ring_far, sway_at};
use sim::trip::slit::{SLIT, STAR, STARS_LIT, STREAM, hole_at, lit_at, star_at};
use sim::trip::told::{Blend, By, Drawn, Mesh, ROUND, Room, Step, Table, Target, draw, tube, white};
use sim::trip::tunnel::{HEIGHTS, PLACES};
use sim::trip::{ARRIVAL, BANDS, ENTRY, Ends, FLASHES, MOUTH, Trip, View, WORMHOLE, WormholeParams, bands_of, seed_of};
use today::{Value, lines, list};

/// A number as today's answers write it (text has no word for -0, nor for what is no number).
fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| v.as_str().unwrap().parse().unwrap())
}
fn nums(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(num).collect()
}
fn whole(v: &Value) -> usize {
    v.as_u64().unwrap() as usize
}
fn pair(v: &Value) -> [usize; 2] {
    [whole(&v[0]), whole(&v[1])]
}
fn bits(of: &[f32]) -> Vec<u32> {
    of.iter().map(|v| v.to_bits()).collect()
}
fn bits_of(v: &Value) -> Vec<u32> {
    v.as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u32).collect()
}
/// A sum of a list's bits, as today's answers make it.
fn sum_of(of: &[f32]) -> u32 {
    of.iter().fold(2_166_136_261u32, |h, v| (h ^ v.to_bits()).wrapping_mul(16_777_619))
}

/// A step of ours, kept.
#[derive(Debug, PartialEq)]
enum Got {
    Wall([usize; 2], bool, usize),
    Rings(Vec<f32>),
    Emptied(Target, [usize; 2], [f32; 4]),
    Draw(Drawn, Table),
    Copies,
}
fn keep(all: &mut Vec<Got>) -> impl FnMut(Step) + '_ {
    |step| {
        all.push(match step {
            Step::Wall { size, halves, levels } => Got::Wall(size, halves, levels),
            Step::Rings(r) => Got::Rings(r.to_vec()),
            Step::Emptied { target, size, colour } => Got::Emptied(target, size, colour),
            Step::Draw(d, t) => Got::Draw(d, t.clone()),
            Step::Copies => Got::Copies,
        })
    }
}

/// What a test has held so far.
#[derive(Default)]
struct Held {
    frames: usize,
    /// Numbers of 64 bits: how many, how many not to the bit, the farthest of those (a share of the number).
    wide: usize,
    near: usize,
    worst: f64,
    worst_at: String,
    /// Those not to the bit by what they are: how many, the farthest (a share of itself; as it is).
    by: std::collections::BTreeMap<String, (usize, f64, f64)>,
    /// Numbers of 32 bits (the lists, the rings kept whole, the uniforms): how many, how many not to the bit, the most steps apart.
    narrow: usize,
    stepped: usize,
    steps: u32,
    steps_at: String,
    /// Rings handed over: how many times, how many not to the bit by their sum.
    rings: usize,
    rings_off: usize,
    uniforms: usize,
    draws: [usize; 7],
    emptied: [usize; 2],
    walls: usize,
    names: [Vec<&'static str>; 7],
    wrong: Vec<String>,
}
impl Held {
    fn wide(&mut self, at: &str, ours: &[f64], theirs: &[f64]) {
        assert_eq!(ours.len(), theirs.len(), "{at}");
        for (a, b) in ours.iter().zip(theirs) {
            self.wide += 1;
            if a.to_bits() == b.to_bits() {
                continue;
            }
            let off = (a - b).abs() / b.abs().max(1e-300);
            self.near += 1;
            let what = at.trim_start_matches(|c: char| c.is_ascii_digit() || c == ' ').to_owned();
            let by = self.by.entry(what).or_default();
            *by = (by.0 + 1, by.1.max(off), by.2.max((a - b).abs()));
            if !(off <= self.worst) {
                (self.worst, self.worst_at) = (off, format!("{at}: {a:?}, today's {b:?}"));
            }
            // (Held: within a thousand-millionth, of itself or of 1.)
            if !((a - b).abs() <= 1e-9 * b.abs().max(1.0)) {
                self.wrong.push(format!("{at}: {a:?}, today's {b:?}"));
            }
        }
    }
    fn maybe(&mut self, at: &str, ours: Option<f64>, theirs: &Value) {
        assert_eq!(ours.is_some(), !theirs.is_null(), "{at}: {ours:?}, today's {theirs}");
        if let Some(ours) = ours {
            self.wide(at, &[ours], &[num(theirs)]);
        }
    }
    fn narrow(&mut self, at: &str, ours: &[u32], theirs: &[u32]) {
        assert_eq!(ours.len(), theirs.len(), "{at}");
        for (a, b) in ours.iter().zip(theirs) {
            self.narrow += 1;
            if a == b {
                continue;
            }
            // (Steps from one to the other, 0 and -0 one apart.)
            let line = |v: u32| if v >> 31 == 1 { -i64::from(v & 0x7fff_ffff) } else { i64::from(v) };
            let off = (line(*a) - line(*b)).unsigned_abs().min(u64::from(u32::MAX)) as u32;
            self.stepped += 1;
            if off > self.steps {
                (self.steps, self.steps_at) = (off, format!("{at}: {:?}, today's {:?}", f32::from_bits(*a), f32::from_bits(*b)));
            }
            // (Held: a step apart, or both as good as nothing.)
            if off > 1 && !((f32::from_bits(*a) - f32::from_bits(*b)).abs() <= 1e-10) {
                self.wrong.push(format!("{at}: {:?}, today's {:?}", f32::from_bits(*a), f32::from_bits(*b)));
            }
        }
    }
    /// A table against today's: the same names in the same order, the same bits.
    fn table(&mut self, at: &str, which: usize, ours: &Table, theirs: &Value) {
        let theirs = theirs.as_array().unwrap();
        assert_eq!(ours.iter().map(|u| u.0).collect::<Vec<_>>(), theirs.iter().map(|u| u[0].as_str().unwrap()).collect::<Vec<_>>(), "{at}: the uniforms told");
        for ((name, here), u) in ours.iter().zip(theirs) {
            if !self.names[which].contains(name) {
                self.names[which].push(name);
            }
            self.uniforms += 1;
            self.narrow(&format!("{at} {name}"), &bits(here), &bits_of(&u[1]));
        }
    }
}

/// Today's draw call as ours say it; nothing is tested or left out by the card, and the wall's picture is read only where it is not drawn into.
fn drawn_of(at: &str, d: &Value, pictured: bool) -> Drawn {
    let word = |k: &str| d[k].as_str().unwrap();
    let by = match word("program") {
        "tube" => By::Tube,
        "streak" => By::Streak,
        "slit" => By::Slit,
        "star" => By::Star,
        "light" => By::Light,
        "shown" => By::Shown,
        "picture" => By::Picture,
        other => panic!("{at}: drawn by {other}"),
    };
    let target = match word("target") {
        "wall" => Target::Wall,
        "view" => Target::View,
        other => panic!("{at}: drawn into {other}"),
    };
    let mesh = match (word("mesh"), word("mode")) {
        ("tube", "TRIANGLES") => Mesh::Tube,
        ("none", "TRIANGLES") => Mesh::Corner,
        ("none", "TRIANGLE_STRIP") => Mesh::Square,
        other => panic!("{at}: drawn of {other:?}"),
    };
    let blend = match (d["blend"][0].as_str(), d["blend"][1].as_str()) {
        (None, None) => Blend::Off,
        (Some("ONE"), Some("ONE_MINUS_SRC_ALPHA")) => Blend::Over,
        (Some("ONE"), Some("ONE")) => Blend::Added,
        other => panic!("{at}: laid {other:?}"),
    };
    assert!(d["others"].as_array().unwrap().is_empty(), "{at}: tested or cut");
    assert_eq!((d["wall"].as_bool(), d["was"].as_bool()), (Some(target == Target::View), Some(pictured)), "{at}: the pictures bound");
    // (Today's instances are written -1 - n; 0: not by instances.)
    let instances = d["instances"].as_i64().unwrap();
    Drawn { by, target, size: pair(&d["size"]), mesh, count: whole(&d["count"]), instances: if instances == 0 { 0 } else { (-1 - instances) as usize }, blend }
}

/// Our steps against today's, one by one.
fn steps(at: &str, ours: &[Got], theirs: &[Value], kept: &[f32], pictured: bool, held: &mut Held) {
    let said = |s: &Value| s["e"].as_str().unwrap().to_owned();
    assert_eq!(ours.len(), theirs.len(), "{at}: {ours:?}, today's {:?}", theirs.iter().map(said).collect::<Vec<_>>());
    for (i, (o, t)) in ours.iter().zip(theirs).enumerate() {
        let at = format!("{at} step {i}");
        match (o, said(t).as_str()) {
            (Got::Wall(size, halves, levels), "wall") => {
                assert_eq!((*size, *halves, *levels), (pair(&t["size"]), t["halves"].as_bool().unwrap(), whole(&t["levels"])), "{at}");
                assert_eq!(t["format"].as_str(), Some(if *halves { "RGBA16F" } else { "RGBA8" }), "{at}");
                held.walls += 1;
            }
            (Got::Rings(r), "rings") => {
                assert_eq!(pair(&t["size"]), [RINGS.many, ROWS], "{at}");
                held.rings += 1;
                held.rings_off += usize::from(u64::from(sum_of(r)) != t["sum"].as_u64().unwrap());
                if let Some(from) = t["from"].as_u64() {
                    held.narrow(&format!("{at} rings"), &bits(r), &bits(&kept[from as usize..from as usize + r.len()]));
                }
            }
            (Got::Emptied(target, size, colour), "emptied") => {
                assert_eq!((if *target == Target::Wall { "wall" } else { "view" }, *size), (t["target"].as_str().unwrap(), pair(&t["size"])), "{at}");
                held.narrow(&format!("{at} emptied"), &bits(colour), &bits_of(&t["colour"]));
                held.emptied[*target as usize] += 1;
            }
            (Got::Draw(d, told), "draw") => {
                assert_eq!(*d, drawn_of(&at, t, pictured), "{at}");
                held.draws[d.by as usize] += 1;
                held.table(&at, d.by as usize, told, &t["told"]);
            }
            (Got::Copies, "copies") => assert_eq!(t["bound"].as_bool(), Some(true), "{at}"),
            (o, e) => panic!("{at}: {o:?}, today's {e}"),
        }
    }
}

/// What a trip gives to see against today's.
fn seen(at: &str, v: &View, t: &Value, held: &mut Held) {
    let ours = [
        v.lean, v.time, v.gone, v.left, v.light, v.seen, v.flood, v.drawn, v.picture, v.smear, v.closer, v.turned, v.streaks, v.specks, v.slit, v.stream, v.edge, v.rim, v.open, v.night,
        v.white, v.there,
    ];
    let names = [
        "lean", "time", "gone", "left", "light", "seen", "flood", "drawn", "picture", "smear", "closer", "turned", "streaks", "specks", "slit", "stream", "edge", "rim", "open", "night",
        "white", "there",
    ];
    for (ours, name) in ours.iter().zip(names) {
        held.wide(&format!("{at} view.{name}"), &[*ours], &[num(&t[name])]);
    }
    held.wide(&format!("{at} view.end"), &v.end, &nums(&t["end"]));
    held.wide(&format!("{at} view.flat"), &v.flat, &nums(&t["flat"]));
    held.wide(&format!("{at} view.top"), &v.top, &nums(&t["top"]));
    assert_eq!(u64::from(v.which), t["which"].as_u64().unwrap(), "{at}: which stars");
    for (ours, name) in [(&v.eye[..], "eye"), (&v.level[..], "level"), (&v.travelled[..], "travelled"), (&v.goes[..], "goes"), (&v.bands[..], "bands")] {
        held.narrow(&format!("{at} view.{name}"), &bits(ours), &bits_of(&t[name]));
    }
}

/// A set of today's numbers: ours has one more, how straight the way is round the stars, none of it in today's.
fn set_of(v: &Value) -> WormholeParams {
    WormholeParams::from_values(&[nums(v), vec![0.0]].concat()).unwrap()
}

/// A frame against today's: what was asked, the trip after, what it gives to see, what the card is told.
fn frame(case: &Value, p: &WormholeParams, trip: &mut Trip, room: &mut Room, pictured: &mut bool, kept: &[f32], held: &mut Held) {
    let k = case["k"].as_u64().unwrap();
    let at = format!("{k}");
    for op in case["ops"].as_array().unwrap() {
        match op[0].as_str().unwrap() {
            "picture" => {
                room.pictured(true);
                *pictured = true;
            }
            "ready" => trip.ready(),
            "expect" => trip.expect(num(&op[1])),
            "step" => trip.step(num(&op[1])),
            other => panic!("{at}: asked {other}"),
        }
    }
    let size = nums(&case["size"]);
    let mut ours = Vec::new();
    {
        let view = trip.view(num(&case["frame"]));
        seen(&at, &view, &case["view"], held);
        draw(room, &view, p, [size[0] as usize, size[1] as usize], size[2], &mut keep(&mut ours));
    }
    steps(&at, &ours, case["steps"].as_array().unwrap(), kept, *pictured, held);
    let t = &case["trip"];
    held.wide(&format!("{at} trip"), &[trip.time, trip.along, trip.left, trip.gone, trip.leans(), trip.ends_at()], &["time", "along", "left", "gone", "leans", "endsAt"].map(|n| num(&t[n])));
    for (ours, name) in [
        (trip.ready_at, "readyAt"),
        (trip.white_at, "whiteAt"),
        (trip.arrives_in(), "arrivesIn"),
        (trip.white_from(), "whiteFrom"),
        (trip.stars_at(), "starsAt"),
    ] {
        held.maybe(&format!("{at} trip.{name}"), ours, &t[name]);
    }
    held.maybe(&format!("{at} heard first"), trip.slit_heard().first, &t["heard"]["first"]);
    held.maybe(&format!("{at} heard closes"), trip.slit_heard().closes, &t["heard"]["closes"]);
    let state = match trip.state() {
        Ends::Going => "going",
        Ends::White => "white",
        Ends::Out => "out",
    };
    assert_eq!((state, trip.over()), (t["state"].as_str().unwrap(), t["over"].as_bool().unwrap()), "{at}: how it stands");
    held.frames += 1;
}

#[test]
fn a_trip_goes_and_is_told_as_today_s() {
    let (Some(cases), Some(runs), Some(facts), Some(kept)) = (lines("tripDrawn.jsonl"), lines("tripDrawnRuns.jsonl"), lines("tripDrawnFacts.jsonl"), list::<f32>("tripDrawn/rings.f32"))
    else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let facts = &facts[0];
    assert_eq!(facts["keys"].as_array().unwrap().iter().map(|k| k.as_str().unwrap()).collect::<Vec<_>>(), WormholeParams::KEYS[..WormholeParams::KEYS.len() - 1], "the numbers' names");
    let sets: Vec<WormholeParams> = facts["sets"].as_array().unwrap().iter().map(|s| set_of(s)).collect();
    assert_eq!(sets[0], WormholeParams { straight: 0.0, ..WORMHOLE }, "the game's own numbers");
    let mut held = Held::default();
    let (mut tubes, mut tubes_off) = (0, 0);
    let mut cases = cases.iter().peekable();
    for run in &runs {
        let r = run["run"].as_u64().unwrap();
        let way: Vec<[f64; 3]> = list::<f64>(&format!("tripDrawn/way{r}.f64")).unwrap().chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
        assert_eq!(way.len(), whole(&run["points"]), "trip {r}");
        let set = whole(&run["set"]);
        let mut trip = Trip::new(&way, run["seed"].as_u64().unwrap() as u32, num(&run["expected"]), &sets[set], run["calm"].as_bool().unwrap());
        if let (Some(from), Some(to)) = (run["from"].as_str(), run["to"].as_str()) {
            assert_eq!(u64::from(seed_of(from, to)), run["seed"].as_u64().unwrap(), "trip {r}: its seed");
        }
        // Its tube.
        let tunnel = &trip.tunnel;
        held.wide(&format!("trip {r} tube"), &[tunnel.long, tunnel.sharpest, tunnel.turns], &[num(&run["long"]), num(&run["sharpest"]), num(&run["turns"])]);
        let theirs = list::<f32>(&format!("tripDrawn/tunnel{r}.f32")).unwrap();
        let ours = [&tunnel.at, &tunnel.goes, &tunnel.side, &tunnel.over, &tunnel.on].map(|v| bits(v)).concat();
        assert_eq!(ours.len(), 15 * (PLACES + 1));
        let before = held.stepped;
        held.narrow(&format!("trip {r} tube"), &ours, &bits(&theirs));
        tubes += ours.len();
        tubes_off += held.stepped - before;
        // All white before anything of it.
        let mut room = Room::new(run["halves"].as_bool().unwrap());
        let mut pictured = false;
        let mut ours = Vec::new();
        let first = cases.peek().unwrap();
        assert_eq!((first["run"].as_u64(), first["first"].as_bool()), (Some(r), Some(true)));
        let size = nums(&first["size"]);
        white([size[0] as usize, size[1] as usize], &mut keep(&mut ours));
        steps(&format!("trip {r} white"), &ours, run["white"].as_array().unwrap(), &kept, false, &mut held);
        while let Some(case) = cases.next_if(|c| c["run"].as_u64() == Some(r)) {
            frame(case, &sets[set], &mut trip, &mut room, &mut pictured, &kept, &mut held);
        }
    }
    // Every name told is one its program's sources have.
    let programs = ["tube", "streak", "slit", "star", "light", "shown", "picture"];
    for (told, program) in held.names.iter().zip(programs) {
        let named: Vec<&str> = facts["uniforms"][program].as_array().unwrap().iter().map(|n| n.as_str().unwrap()).collect();
        assert!(told.iter().all(|n| named.contains(n)), "{program} has no place for some of {told:?}");
        println!("{program}: {}", told.join(" "));
    }
    println!("{} trips, {} frames; {} of the tubes' numbers, {} not to the bit", runs.len(), held.frames, tubes, tubes_off);
    println!("draw calls: {:?} by {programs:?}; emptied: the wall {}, the view {}; {} walls made", held.draws, held.emptied[0], held.emptied[1], held.walls);
    println!("{} numbers of 64 bits, {} not to the bit, the farthest by {:e} of itself ({})", held.wide, held.near, held.worst, held.worst_at);
    for (what, (n, share, far)) in &held.by {
        println!("  {what}: {n}, by {share:.1e} of itself, {far:.1e}");
    }
    println!("{} numbers of 32 bits ({} uniforms told), {} not to the bit, the farthest {} steps off ({})", held.narrow, held.uniforms, held.stepped, held.steps, held.steps_at);
    println!("{} times the rings, {} not to the bit by their sum", held.rings, held.rings_off);
    assert!(held.draws.iter().all(|n| *n > 0) && held.emptied.iter().all(|n| *n > 0) && held.walls > runs.len(), "a kind of step was never met");
    assert!(held.wrong.is_empty(), "{} numbers are not today's:\n{}", held.wrong.len(), held.wrong.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn its_mesh_and_its_clouds_are_today_s() {
    let (Some(corners), Some(triangles), Some(clouds)) = (list::<f32>("tripDrawn/tube.corners.f32"), list::<u16>("tripDrawn/tube.triangles.u16"), list::<u8>("tripDrawn/clouds.u8")) else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let (ours, ours3) = tube();
    assert_eq!((ours.len(), ours3.len()), (2 * RINGS.many * (ROUND + 1), 6 * (RINGS.many - 1) * ROUND));
    assert_eq!(bits(&ours), bits(&corners), "the tube's corners");
    assert_eq!(ours3, triangles, "the tube's triangles");
    let ours = clouds_of(1);
    assert_eq!(ours.len(), 4 * CLOUDS * CLOUDS * CLOUDS);
    let off = ours.iter().zip(&clouds).filter(|(a, b)| a != b).count();
    let worst = ours.iter().zip(&clouds).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
    println!("the tube: {} corners' numbers, {} triangles' corners, to the bit; the clouds: {} bytes, {off} not today's (the farthest by {worst})", corners.len(), triangles.len(), ours.len());
    assert_eq!((ours.len(), off), (clouds.len(), 0), "the clouds");
}

#[test]
fn its_pure_parts_are_today_s() {
    let Some(facts) = lines("tripDrawnFacts.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let facts = &facts[0];
    let sets: Vec<WormholeParams> = facts["sets"].as_array().unwrap().iter().map(|s| set_of(s)).collect();
    let mut held = Held::default();
    // The numbers kept by the code.
    held.wide("entry", &[ENTRY.held, ENTRY.back, ENTRY.drawn, ENTRY.gone, ENTRY.turns_from, ENTRY.turns_to], &nums(&facts["entry"]));
    held.wide("arrival", &[ARRIVAL.comes, ARRIVAL.from, ARRIVAL.at, ARRIVAL.held, ARRIVAL.out], &nums(&facts["arrival"]));
    held.wide("mouth", &[MOUTH.comes, MOUTH.goes, MOUTH.wide, MOUTH.high, MOUTH.closes, MOUTH.late, MOUTH.stays], &nums(&facts["mouth"]));
    held.wide("slit", &[SLIT.lit, SLIT.gone, SLIT.bands, SLIT.ends], &nums(&facts["slit"]));
    held.wide("star", &[STAR.away, STAR.back, STAR.shows], &nums(&facts["star"]));
    held.wide("stream", &[STREAM.many as f64, STREAM.cycle, STREAM.from, STREAM.wide, STREAM.high], &nums(&facts["stream"]));
    held.wide("rings", &[RINGS.many as f64, RINGS.from, RINGS.wide, RINGS.k], &nums(&facts["rings"]));
    held.wide(
        "counts",
        &[BANDS as f64, FLASHES, STARS_LIT as f64, ROWS as f64, PLACES as f64, HEIGHTS, CLOUDS as f64],
        &["bands", "flashes", "starsLit", "rows", "places", "heights", "clouds"].map(|n| num(&facts[n])),
    );
    assert_eq!(held.near, 0, "a number kept by the code is not today's: {}", held.worst_at);
    let kept = held.wide;
    for s in facts["seedOf"].as_array().unwrap() {
        assert_eq!(u64::from(seed_of(s[0].as_str().unwrap(), s[1].as_str().unwrap())), s[2].as_u64().unwrap(), "the seed of {s}");
    }
    for b in facts["bandsOf"].as_array().unwrap() {
        let ours = bands_of(&sets[whole(&b["set"])], b["seed"].as_u64().unwrap() as u32, num(&b["until"]));
        held.wide(&format!("bands of {}", b["seed"]), &ours.iter().flat_map(|b| [b.at, b.goes, b.long, b.bright]).collect::<Vec<_>>(), &nums(&b["all"]));
    }
    for h in facts["holeAt"].as_array().unwrap() {
        let ours = hole_at(num(&h[0]));
        held.wide(&format!("the hole at {}", h[0]), &[ours.wide, ours.high, ours.pointed], &nums(h)[1..]);
    }
    for l in facts["litAt"].as_array().unwrap() {
        held.wide(&format!("lit at {}", l[0]), &[lit_at(num(&l[0]))], &[num(&l[1])]);
    }
    let mut stars = [0, 0];
    for s in facts["starAt"].as_array().unwrap() {
        let ours = star_at(num(&s[0]), num(&s[1]), num(&s[2]));
        assert_eq!(ours.is_some(), !s[3].is_null(), "a star {s}");
        stars[usize::from(ours.is_some())] += 1;
        if let Some(ours) = ours {
            held.wide(&format!("a star {s}"), &ours, &nums(&s[3]));
        }
    }
    for f in facts["ringFar"].as_array().unwrap() {
        held.wide(&format!("ring {}", f[0]), &[ring_far(num(&f[0]))], &[num(&f[1])]);
    }
    for f in facts["ringAt"].as_array().unwrap() {
        held.wide(&format!("the ring at {}", f[0]), &[ring_at(num(&f[0]))], &[num(&f[1])]);
    }
    for s in facts["swayAt"].as_array().unwrap() {
        held.wide(&format!("the sway at {s}"), &sway_at(Sway { far: 1.2, long: 60.0 }, num(&s[0]), s[1].as_u64().unwrap() as u32), &nums(s)[2..]);
    }
    println!(
        "{kept} numbers kept by the code, to the bit; {} of its pure parts' (stars: {} there, {} not), {} not to the bit, the farthest by {:e} of itself ({})",
        held.wide - kept,
        stars[1],
        stars[0],
        held.near,
        held.worst,
        held.worst_at
    );
    assert!(stars.iter().all(|n| *n > 0));
    assert!(held.wrong.is_empty(), "{} numbers are not today's:\n{}", held.wrong.len(), held.wrong.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
}
