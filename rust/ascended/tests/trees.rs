//! The Nature Viewer grows the trees the game grows and saves nothing (docs/ascended-editor-plan/01-the-tree-viewer.md §9).
#![allow(clippy::unwrap_used)]
use ascended::families::trees::{GENES, grown};

/// A world's own species, grown by the viewer, is the tree the game's pool grows: the same mesh from the same species, tree and age, on its
/// world's gravity (its broad boughs sagging, `made_in`).
#[test]
fn the_tree_viewer_grows_what_the_game_grows() {
    let pool = base::jobs::Pool::for_this_computer();
    let facts = std::sync::Arc::new(world::worlds::Facts::new(world::worlds::Which::gate(3000)).unwrap());
    let mapped = world::worlds::Mapped::new(facts, world::map::crew::Crew(Some(&pool)));
    let trees = mapped.trees().expect("World 3000 grows trees");
    let whole = &trees.wholes[0];
    let (f, packed) = grown(whole, 0, 2, trees.world.gravity);
    let game = forms::mesh::tree::made_in(whole, 0, forms::age::AGES[2], trees.world.gravity);
    assert_eq!(f.tall, game.tall);
    assert_eq!(f.triangles[0], game.tree.full.len() / (forms::mesh::STRIDE * 3));
    let (ours, game) = (&packed.full, &game.packed().full);
    assert!(ours.index == game.index && ours.corners == game.corners, "the same mesh, sagging as the game's");
    let unsagged = forms::mesh::tree::made(whole, 0, forms::age::AGES[2]).packed();
    println!("on {:.2} g, sagging: {}", trees.world.gravity, unsagged.full.corners != ours.corners);
    assert!(f.tall > 1.0 && f.triangles[0] > 100, "{f:?}");
}

/// Every number the viewer tries is one of its species', and moving it moves that number alone.
#[test]
fn every_number_tried_is_its_own() {
    let mut g = forms::species::Genes { tall: 1.0, wide: 2.0, ..bare() };
    for (name, of) in GENES.iter() {
        let before = g;
        *of(&mut g) += 1.0;
        assert_ne!(g, before, "{name}");
        assert_eq!(GENES.iter().filter(|(n, _)| n == name).count(), 1, "{name} once");
    }
}

/// The patches the Nature Viewer's view goes to are the world's own woods near its gate: the thickest first, each apart from the others.
#[test]
fn the_tree_viewer_s_patches_are_the_world_s_thickest_woods() {
    use world::worlds::{Facts, Mapped, Placed, Stand, Which};
    let pool = base::jobs::Pool::for_this_computer();
    let crew = || world::map::crew::Crew(Some(&pool));
    let p = Placed::new(std::sync::Arc::new(Mapped::new(std::sync::Arc::new(Facts::new(Which::gate(3000)).unwrap()), crew())), Stand::Drawn, crew());
    let patches = ascended::families::patch::patches(&p);
    assert!(patches.len() >= 3, "World 3000 has woods near its gate: {patches:?}");
    for (k, (at, n)) in patches.iter().enumerate() {
        assert!(at[0].hypot(at[1]) < 1250.0, "near the gate: {at:?}");
        assert!(patches[..k].iter().all(|(b, m)| m >= n && (b[0] - at[0]).hypot(b[1] - at[1]) >= 160.0), "the thickest first, apart: {at:?}");
    }
}

/// A viewer's view turns round its spot: its eye as far off as asked, looking at it, never under the ground; the mouse held turns it round.
#[test]
fn a_viewer_s_view_turns_round_its_spot() {
    use desk::told::{By, Told};
    let (Ok(card), pool) = (desk::card::Card::new(By::default()), base::jobs::Pool::for_this_computer()) else { return };
    let root = desk::files::root().unwrap();
    let reports = desk::reports::Reports::start(&std::env::temp_dir().join("ascended-tests"), &Told::default());
    let told = Told::of(["--world=3000", "--quiet", "--hour=12", "--now=0"].into_iter().map(String::from)).unwrap();
    let aim = ascended::orbit::Aim { at: [20.0, 40.0], high: 5.0, round: 0.5, lift: 0.3, far: 30.0 };
    let mut v = ascended::view::View::open(&card, &pool, (&told, &root), ([320, 184], wgpu::TextureFormat::Rgba8Unorm), Some(aim)).expect("a world");
    assert_ne!(v.ids, [ascended::view::WORLD, ascended::view::OVER], "its pictures are its own");
    v.rect = Some([0, 0, 320, 184]);
    let frames = |v: &mut ascended::view::View, n: usize| {
        for _ in 0..n {
            let mut encoder = card.device.create_command_encoder(&Default::default());
            v.frame((&card, &pool, &reports), &mut encoder).unwrap();
            card.queue.submit([encoder.finish()]);
            v.sent();
        }
    };
    frames(&mut v, 120);
    let radius = v.flown.over.place().globe.radius;
    let at = |v: &ascended::view::View| world::moment::Chart::default().flat(v.flown.at.up, radius);
    let [x, z] = at(&v);
    let off = (x - aim.at[0]).hypot(z - aim.at[1]);
    assert!((off - aim.far * aim.lift.cos()).abs() < 1.0, "as far off as asked: {off}");
    assert!((v.flown.at.yaw - aim.round).abs() < 1e-6, "looking at it");
    assert!(v.flown.high() >= 1.5, "over the ground: {}", v.flown.high());
    v.clicked(true, true);
    assert!(v.catches(), "a button held catches the mouse");
    v.moved(200.0, 0.0);
    v.clicked(true, false);
    assert!(!v.catches(), "let go, freed");
    // (It eases there by the clock, however fast its frames come: some seconds at most.)
    let from = std::time::Instant::now();
    while (v.flown.at.yaw - (aim.round - 1.0)).abs() >= 0.05 && from.elapsed().as_secs() < 5 {
        frames(&mut v, 10);
    }
    assert!((v.flown.at.yaw - (aim.round - 1.0)).abs() < 0.05, "turned round: {}", v.flown.at.yaw);
    // (The right button held slides its spot over the ground, the ground following the mouse; where it was framed stays.)
    let was = v.orbit.as_ref().unwrap().asked.at;
    v.clicked(false, true);
    assert!(v.catches(), "the right button held catches the mouse");
    v.moved(-100.0, 0.0);
    v.clicked(false, false);
    let o = v.orbit.as_ref().unwrap();
    let slid = (o.asked.at[0] - was[0]).hypot(o.asked.at[1] - was[1]);
    assert!(slid > 1.0 && o.middle == aim.at, "slid {slid} m, its middle kept: {:?}", o.middle);
    // (Its year bar moves the world's date, the hour kept.)
    let hour = v.here().hour.unwrap();
    for to in [0.6, 0.1] {
        v.set_year(to);
        frames(&mut v, 3);
        assert!((v.year() - to).abs() < 0.02, "its time of year {} for {to}", v.year());
        assert!((v.here().hour.unwrap() - hour).abs() < 0.1, "its hour kept: {:?} for {hour}", v.here().hour);
    }
    // (The haze and fog unticked: none of the ground's fog and dust in its light.)
    v.flown.over.light.clear_air = true;
    frames(&mut v, 2);
    assert_eq!(v.flown.over.light.hour.mist, [0.0; 4], "no fog nor dust");
}

fn bare() -> forms::species::Genes {
    serde_json::from_value(serde_json::json!({
        "tall": 0.0, "wide": 0.0, "base": 0.0, "foot": 0.0, "widest": 0.0, "under": 0.0, "over": 0.0, "flat": 0.0, "lead": 0.0, "angle": 0.0,
        "space": 0.0, "rise": 0.0, "riseSide": 0.0, "shed": 0.0, "stems": 1, "bottle": 0.0, "stilts": 0.0, "planks": 0.0, "wander": 0.0,
        "crook": 0.0, "lop": 0.0, "years": 0.0, "vigour": 0.0
    }))
    .unwrap()
}

/// Every species of a world has its two names (`forms::names`), each Latin one its own in its world: a genus ending as its form's do, and one of
/// what it is noticed by; plainly, that and its form.
#[test]
fn every_species_has_its_names() {
    let pool = base::jobs::Pool::for_this_computer();
    let mut worlds = 0;
    for seed in [3000, 3001, 3002, 3003, 3004] {
        let facts = std::sync::Arc::new(world::worlds::Facts::new(world::worlds::Which::gate(seed)).unwrap());
        let mapped = world::worlds::Mapped::new(facts, world::map::crew::Crew(Some(&pool)));
        let Some(trees) = mapped.trees() else { continue };
        worlds += 1;
        let wholes: Vec<&forms::species::Whole> = trees.wholes.iter().collect();
        let names = forms::names::trees::names_of(&wholes, seed);
        assert_eq!(names.len(), wholes.len());
        let latin: std::collections::HashSet<&String> = names.iter().map(|n| &n.latin).collect();
        assert_eq!(latin.len(), names.len(), "World {seed}: each Latin name its own: {names:?}");
        for (n, w) in names.iter().zip(&wholes) {
            let (genus, noticed) = n.latin.split_once(' ').unwrap();
            assert!(genus.starts_with(|c: char| c.is_uppercase()) && genus.ends_with(forms::names::trees::ENDINGS[w.form as usize]), "{n:?}");
            let traits = forms::names::trees::traits_of(w);
            assert!(traits.iter().any(|t| t.0 == noticed && n.plain.starts_with(t.1)), "World {seed}: {n:?} is of its traits {traits:?}");
        }
    }
    assert!(worlds >= 2, "trees on {worlds} of the worlds tried");
}

/// A viewer's view is framed only through its orbit's own doors (`jump`, `home`, `sent`), which set where it was framed with it: a spot set
/// alone left the patch cut round where the view first stood (the owner's patch of forest all backdrop, 2026-12-22). (An orbit's fields are
/// never `self`'s outside it; what the Wormhole Viewer asks is no spot.)
#[test]
fn a_viewer_s_view_is_framed_through_its_doors() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![src.clone()];
    let mut set = Vec::new();
    while let Some(p) = files.pop() {
        if p.is_dir() {
            files.extend(std::fs::read_dir(&p).unwrap().map(|e| e.unwrap().path()));
        } else if p.extension().is_some_and(|e| e == "rs") && p.file_name().is_some_and(|n| n != "orbit.rs") {
            let text = std::fs::read_to_string(&p).unwrap();
            set.extend(text.lines().filter(|l| (l.contains(".asked = ") || l.contains(".middle = ")) && !l.contains("self.") && !l.contains("wormhole::Asked")).map(|l| format!("{}: {}", p.display(), l.trim())));
        }
    }
    assert!(set.is_empty(), "set outside the orbit's doors:\n{}", set.join("\n"));
}

/// A tree stood in a viewer's view is dressed for the moment of its year as the game's are (`desk::pool::dress`): told it, and told again as
/// the date moves (its year's bar), in its half of the planet. A birch of world 3000, by its gate in the south: in leaf in its summer, bare in
/// its winter (the owner, 2026-12-22: "the new year slider it added isn't changing the tree's look"; they stood at full leaf whatever the date).
#[test]
fn a_viewer_s_trees_are_dressed_for_their_year() {
    use desk::told::{By, Told};
    let (Ok(card), pool) = (desk::card::Card::new(By::default()), base::jobs::Pool::for_this_computer()) else { return };
    let root = desk::files::root().expect("its files");
    let reports = desk::reports::Reports::start(&std::env::temp_dir().join("ascended-tests"), &Told::default());
    let told = Told::of(["--world=3000", "--quiet", "--hour=12", "--now=0"].into_iter().map(String::from)).expect("told");
    let aim = ascended::orbit::Aim { at: [20.0, 40.0], high: 5.0, round: 0.5, lift: 0.3, far: 30.0 };
    let mut v = ascended::view::View::open(&card, &pool, (&told, &root), ([64, 64], wgpu::TextureFormat::Rgba8Unorm), Some(aim)).expect("a world");
    v.rect = Some([0, 0, 64, 64]);
    let frames = |v: &mut ascended::view::View, n: usize| {
        for _ in 0..n {
            let mut encoder = card.device.create_command_encoder(&Default::default());
            v.frame((&card, &pool, &reports), &mut encoder).expect("a frame");
            card.queue.submit([encoder.finish()]);
            v.sent();
        }
    };
    assert!(ascended::stood::south(v.flown.over.place()), "world 3000's gate is in the south");
    let trees = v.flown.over.place().mapped.trees().expect("its trees");
    // (Its first that sheds in the cold: its birch.)
    let birch = trees.wholes.iter().position(|w| w.habit == forms::year::Habit::Cold).expect("a birch");
    let whole = trees.wholes[birch].clone();
    let (_, packed) = ascended::families::trees::grown(&whole, 0, 2, trees.world.gravity);
    v.stood.model(0, packed, ascended::stood::Dressed { whole: whole.clone(), age: forms::age::AGES[2], blossoms: false });
    // (Its light and its year once it has drawn.)
    frames(&mut v, 10);
    // (Its south's look, the second it is told, as the view's year: the south's.)
    for (south, leaves) in [(0.25, true), (0.75, false), (0.25, true)] {
        v.set_year(south);
        frames(&mut v, 3);
        let numbers = v.stood.told(0).expect("told on the card");
        let on = numbers.u_shares[1].x;
        assert_eq!(on > 0.5, leaves, "at {south} of its south's year ({}): {on} of its leaves on", v.year());
        let look = whole.look(v.year(), forms::age::AGES[2]);
        assert!((f64::from(on) - look.leaves).abs() < 1e-3, "as its species' look then: {on} for {}", look.leaves);
    }
}

/// A patch's measures on known stands: a lattice 5 m apart is 400 a hectare and even (R near 2.15), clumps under 1; a small tree under a tall one's
/// crown is under it, its crown in the other's; kin beside kin, by halves, against chance; each kind counted, the most first.
#[test]
fn a_patch_s_measures_are_as_its_trees_stand() {
    use ascended::families::measures::{Stand, lap_of, measured};
    let tree = |x: f64, z: f64, kind: usize| Stand { at: [x, z], reach: 2.0, top: 10.0, kind, age: 2 };
    let radius = 100.0;
    let lattice: Vec<Stand> = (-20..20)
        .flat_map(|i| (-20..20).map(move |j| (f64::from(i) * 5.0 + 2.5, f64::from(j) * 5.0 + 2.5)))
        .filter(|(x, z)| x.hypot(*z) < radius)
        .map(|(x, z)| tree(x, z, usize::from(x < 0.0)))
        .collect();
    let m = measured(&lattice, radius);
    assert!((m.many - 400.0).abs() < 15.0, "400 a hectare: {}", m.many);
    assert!(m.r > 1.9, "evenly apart: R {}", m.r);
    assert!(m.kin > 90.0 && (m.chance - 50.0).abs() < 3.0, "kin by halves {}, chance {}", m.kin, m.chance);
    assert_eq!(m.kinds.iter().map(|k| k.1).sum::<usize>(), lattice.len());
    let clumps: Vec<Stand> = (-3..3)
        .flat_map(|i| (-3..3).flat_map(move |j| (0..6).map(move |k| tree(f64::from(i) * 25.0 + f64::from(k % 3) * 0.8, f64::from(j) * 25.0 + f64::from(k / 3) * 0.8, 0))))
        .collect();
    assert!(measured(&clumps, radius).r < 0.5, "in clumps: R {}", measured(&clumps, radius).r);
    let pair = [Stand { reach: 8.0, top: 30.0, ..tree(0.0, 0.0, 0) }, tree(1.0, 0.0, 1)];
    let m = measured(&pair, radius);
    assert!((m.under - 50.0).abs() < 1e-9 && (m.stacked - 50.0).abs() < 1e-9, "one of two under the other, its crown in it: {m:?}");
    assert!((lap_of(3.0, 3.0, 0.0) - 1.0).abs() < 1e-9 && lap_of(3.0, 3.0, 7.0) == 0.0);
}
