//! The player's own places (docs/rust-plan/31-the-maps/05-marks.md): the one store of them, `sim::places::store`, kept in a file beside the settings; those of the world one is on,
//! the nearest, each with where it stands on its land, for what shows them there. A mark made or changed adds its line to the file; what another copy of the game added meanwhile is
//! taken in first, so that two open at once lose nothing of each other's. The marks of before, made from a ship (`marks.txt`) and written from the gate's own axes, are moved in a
//! world at a time, as one comes to it.
use std::path::{Path, PathBuf};
use std::sync::Arc;

use std::collections::VecDeque;

use base::jobs::{Asked, At, Hand, Need, Pool, State};
use sim::places::store::{Change, Icon, Mark, Marks};
use sim::places::{self, Key, Place, Spot, System, V3};
use world::other_world::{lat_lon_on_planet, way_on_planet};
use world::worlds::{Placed, Which};

use crate::resume::named;
use looked::{Marking, Room, There, looked, read};

mod asked;
pub mod destined;
mod looked;
mod on_foot;

/// In `rust/`, beside `settings.json`; out of git.
pub const FILE: &str = "places.txt";
/// So many of the world's one is on are held to be shown there, the nearest.
pub const NEAR: usize = 32;
/// Where the marks made from a ship were, and its first line.
const OLD: &str = "marks.txt";
const OLD_KIND: &str = "stargate marks 1";

/// One of the world one is on: the way to it from its planet's middle, how high the ground is there over the gate's and how high the mark is over that, m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Near {
    pub id: u64,
    pub way: V3,
    pub high: f64,
    pub over: f64,
    /// Its ground was read, not told by the world's whole map.
    read: bool,
}
impl Near {
    /// Where it is from its planet's middle, m.
    pub fn at(&self, radius: f64) -> V3 {
        self.way.map(|v| v * (radius + self.high + self.over))
    }
}

pub struct OwnPlaces {
    pub marks: Arc<Marks>,
    file: Option<PathBuf>,
    /// Its text being read, beside the frame; what was asked of the store meanwhile. How many bytes of it are in the store. It is another program's: never written.
    reading: Option<Asked<Option<Marks>>>,
    waiting: Vec<Change>,
    taken: u64,
    foreign: bool,
    /// The world, the store and the eye's place `near` was found for; how far the farthest of it was (a unit ball's), where there are more.
    found: Option<(Which, u32, V3, f64)>,
    pub near: Vec<Near>,
    /// The way to where one goes, as it is now.
    pub going: destined::Destined,
    /// Room made once, so that a frame asks for none: those found, those there were; that world's name in the store.
    room: (Vec<(f32, u64)>, Vec<Near>, Vec<(f64, usize)>),
    body: String,
    /// How many times `near` was found or read anew.
    pub told: u32,
    /// A star map is open: what is told to it is gathered.
    pub mapped: bool,
    ground: Hand<Room>,
    asked: Option<Under>,
    /// How many were made by this run, the last of them.
    made: u32,
    pub last: Option<u64>,
    /// The last made by looking, on foot (none: nothing was there), and for how long it has been told, s.
    pub said: Option<(Option<u64>, f64)>,
    /// The file could not be written the last time.
    pub(crate) unkept: bool,
    /// The lines that could not be, and when they were last tried: written before the next, or by themselves a little later.
    owed: (String, Option<web_time::Instant>),
    /// Places to be marked on the world one is on: what is there is read by a job, one after another; the one it has.
    marking: Hand<Marking>,
    marks_at: VecDeque<(Arc<Placed>, There, String)>,
    marked: Option<(Arc<Placed>, String, bool)>,
}
/// Whose ground is being read: one of the marks near, or the spot one goes to, by the way to it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Under {
    Mark(u64),
    Going(V3),
}
impl Default for OwnPlaces {
    fn default() -> OwnPlaces {
        OwnPlaces {
            marks: Arc::default(),
            file: None,
            reading: None,
            waiting: Vec::new(),
            taken: 0,
            foreign: false,
            found: None,
            near: Vec::with_capacity(NEAR),
            going: destined::Destined::default(),
            room: (Vec::with_capacity(NEAR), Vec::with_capacity(NEAR), Vec::with_capacity(NEAR)),
            body: String::new(),
            mapped: false,
            told: 0,
            ground: Hand::new(Room::default(), read),
            asked: None,
            made: 0,
            last: None,
            said: None,
            unkept: false,
            owed: Default::default(),
            marking: Hand::new(Marking::default(), looked),
            marks_at: VecDeque::new(),
            marked: None,
        }
    }
}
impl OwnPlaces {
    /// How many are marked; none: not known while their file is read.
    pub(crate) fn many(&self) -> Option<usize> {
        self.reading.is_none().then(|| self.marks.len())
    }
    /// Where they are kept from now on, and what is there, read beside the frame.
    pub fn keeps(&mut self, root: &Path, pool: Option<&Pool>) {
        let file = root.join(FILE);
        let text = crate::files::text(&file).unwrap_or_default();
        self.taken = text.len() as u64;
        self.file = Some(file);
        match pool {
            Some(pool) => self.reading = Some(pool.ask(Need::Ahead, move |_| Marks::read(&text))),
            None => self.takes(Marks::read(&text)),
        }
    }
    /// Whether the store is whole: nothing of it is still being read.
    pub fn whole(&self) -> bool {
        self.reading.is_none()
    }
    fn takes(&mut self, read: Option<Marks>) {
        match read {
            Some(m) => self.marks = Arc::new(m),
            None => {
                self.foreign = true;
                eprintln!("{FILE}: not a file of places; left as it is, and this run's own are not kept");
            }
        }
        if self.marks.untidy() {
            self.tidied();
        }
        for c in core::mem::take(&mut self.waiting) {
            self.does(c);
        }
    }
    /// Done, and its line put in the file.
    pub fn does(&mut self, c: Change) {
        if !self.whole() {
            return self.waiting.push(c);
        }
        let Some(file) = self.file.clone().filter(|_| !self.foreign) else {
            return Arc::make_mut(&mut self.marks).does(c);
        };
        let done = self.adds(&file, c);
        self.unkept = done.is_err();
        if let Err(e) = done {
            eprintln!("{}: {e}", file.display());
        }
    }
    /// The file whole, in as few lines as it needs, put in the place of the one that was read, unless another copy of the game wrote in that since.
    #[cfg(not(target_arch = "wasm32"))]
    fn tidied(&mut self) {
        let Some(file) = &self.file else { return };
        let text = self.marks.written();
        let same = std::fs::metadata(file).is_ok_and(|m| m.len() == self.taken);
        if same && crate::files::put(file, &text).is_ok() {
            self.taken = text.len() as u64;
        }
    }
    /// Done, and a line at its end; what another copy added there since is read first, so that this comes after it here as it does there.
    #[cfg(not(target_arch = "wasm32"))]
    fn adds(&mut self, file: &Path, c: Change) -> std::io::Result<()> {
        let (line, caught) = (c.line(), self.catches_up(file));
        Arc::make_mut(&mut self.marks).does(c);
        self.owed.0 += &line;
        self.owed.0.push('\n');
        self.pays(caught)
    }
    /// The lines owed written, the file caught up with.
    #[cfg(not(target_arch = "wasm32"))]
    fn pays(&mut self, caught: std::io::Result<(std::fs::File, u64, bool)>) -> std::io::Result<()> {
        use std::io::Write;
        self.owed.1 = Some(web_time::Instant::now());
        let (mut f, long, whole) = caught?;
        let mut text = String::new();
        if long == 0 {
            text = self.marks.written();
        } else {
            // (A line cut short, the computer gone out as it was written: ended, so that this one is whole.)
            if !whole {
                text.push('\n');
            }
            text += &self.owed.0;
        }
        f.write_all(text.as_bytes())?;
        self.owed.0.clear();
        self.taken = long + text.len() as u64;
        Ok(())
    }
    /// What another copy added to the file, read; the file open, how long it is, whether its last line is whole.
    #[cfg(not(target_arch = "wasm32"))]
    fn catches_up(&mut self, file: &Path) -> std::io::Result<(std::fs::File, u64, bool)> {
        use std::io::{Read, Seek, SeekFrom};
        let mut f = std::fs::OpenOptions::new().read(true).append(true).create(true).open(file)?;
        let long = f.metadata()?.len();
        // (Shorter than it was: another copy tidied it. All of it again.)
        let from = if long < self.taken { 0 } else { self.taken };
        let mut since = String::new();
        if long > from {
            f.seek(SeekFrom::Start(from))?;
            f.read_to_string(&mut since)?;
            let lines = if from == 0 { since.split_once('\n').map_or("", |l| l.1) } else { &since };
            Arc::make_mut(&mut self.marks).read_on(lines);
        }
        Ok((f, long, since.is_empty() || since.ends_with('\n')))
    }
    /// (A page's are kept whole by its browser.)
    #[cfg(target_arch = "wasm32")]
    fn tidied(&mut self) {}
    #[cfg(target_arch = "wasm32")]
    fn adds(&mut self, file: &Path, c: Change) -> std::io::Result<()> {
        Arc::make_mut(&mut self.marks).does(c);
        crate::files::keep(file, &self.marks.written());
        Ok(())
    }

    /// What could not be written tried again, some seconds on.
    fn pays_late(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        if !self.owed.0.is_empty()
            && self.owed.1.is_none_or(|t| t.elapsed() > std::time::Duration::from_secs(5))
            && let Some(file) = self.file.clone()
        {
            let caught = self.catches_up(&file);
            self.unkept = self.pays(caught).is_err();
        }
    }
    /// A mark made at a place: named by what is there. Its number.
    pub fn make(&mut self, place: Place, said: (&str, &str)) -> u64 {
        self.made += 1;
        let id = id_of(&format!("{} {} {}", crate::clocked::now_ms(), crate::files::run(), self.made));
        self.made_as(id, place, said);
        self.last = Some(id);
        id
    }
    /// The next place to be marked asked of its job, the last one's mark made.
    fn makes(&mut self, pool: Option<&Pool>) {
        if let Some((place, body, looked)) = self.marked.take() {
            let got = match self.marking.take(|r| r.got.take()) {
                At::Working => {
                    self.marked = Some((place, body, looked));
                    return;
                }
                At::Done(got) => got,
                At::Free | At::Failed => None,
            };
            let made = got.zip(Place::world(&named(place.mapped.facts.which))).map(|((way, fact), world)| {
                let [lat, lon] = lat_lon(&place, way);
                self.make(world.on(lat, lon, 0.0), (&fact, &body))
            });
            if looked {
                self.said = Some((made, 0.0));
            }
        }
        let Some(pool) = pool else { return };
        if let Some((place, there, body)) = self.marks_at.pop_front() {
            // (The pool has no room left: one pressed again is made then.)
            let looked = matches!(there, There::Look(..));
            // (One made on foot is waited for, before the land farther on.)
            let need = if looked { Need::UnderTheFeet } else { Need::Ahead };
            if self.marking.ask(pool, need, |r| (r.ask, r.got) = (Some((place.clone(), there)), None)) {
                self.marked = Some((place, body, looked));
            }
        }
    }
    fn made_as(&mut self, id: u64, place: Place, (fact, body): (&str, &str)) {
        let name = self.marks.name_for(&place, fact);
        self.does(Change::Put(Mark::new(id, place, &name).with(fact, body, (crate::clocked::now_ms(), land()))));
    }
    /// A system bookmarked, or not any more: the address book's star.
    pub fn star(&mut self, seed: u32, name: &str, on: bool) {
        let system = System::Gate(seed);
        let was: Vec<u64> = self.marks.of_system(system.key()).filter(|m| m.icon == Icon::Star).map(|m| m.id).collect();
        if on && was.is_empty() {
            let m = Mark::new(id_of(&format!("star {seed}")), Place::system(system), name).with("", "", (crate::clocked::now_ms(), land()));
            self.does(Change::Put(m.iconed(Icon::Star)));
        } else if !on {
            was.into_iter().for_each(|id| self.does(Change::Gone(id)));
        }
    }

    /// The systems bookmarked in the settings of before, moved in once the store is read. Whether any was.
    fn stars_from(&mut self, stars: &mut Vec<u32>) -> bool {
        let moves = self.whole() && !stars.is_empty();
        if moves {
            stars.drain(..).for_each(|seed| self.star(seed, &rules::names::gate_world(seed), true));
        }
        moves
    }

    /// A frame, the eye over that place of the world it is on (the way to it from the planet's middle): what was read taken in; the nearest found anew where the world, the store or,
    /// with more than are held, the eye's place is another; their ground read, one after another.
    pub fn beat(&mut self, pool: Option<&Pool>, place: &Arc<Placed>, eye: V3) {
        if let Some(asked) = &mut self.reading {
            match asked.take() {
                State::Waiting => return,
                State::Done(m) => {
                    self.reading = None;
                    self.takes(m);
                }
                State::Failed => {
                    (self.reading, self.foreign) = (None, true);
                }
            }
        }
        self.pays_late();
        self.makes(pool);
        let which = place.mapped.facts.which;
        if self.found.is_none_or(|f| f.0 != which) {
            self.body = body_of(which);
            self.moved_in(place, which);
        }
        let same = self.found.is_some_and(|(w, changes, from, far)| w == which && changes == self.marks.changes && (far == 0.0 || places::between(from, eye, 1.0) < 0.25 * far));
        if !same {
            self.finds(place, which, eye);
        }
        self.grounded(pool, place);
    }
    fn finds(&mut self, place: &Placed, which: Which, eye: V3) {
        let of = (Key::Gate(which.seed), &*self.body);
        let many = self.marks.many_on(of.0, of.1);
        let (nearest, was, _) = &mut self.room;
        core::mem::swap(was, &mut self.near);
        self.near.clear();
        self.marks.nearest_in(nearest, of, places::way(lat_lon(place, eye)), NEAR);
        for m in nearest.iter().filter_map(|n| self.marks.get(n.1)) {
            let Some(Spot::On { lat, lon, over }) = m.place.spot else { continue };
            let way = way_at(place, [lat, lon]);
            let coarse = || Near { id: m.id, way, high: place.high(way).max(0.0) + place.globe.land[0], over, read: false };
            self.near.push(was.iter().find(|n| n.id == m.id && n.way == way).map_or_else(coarse, |n| Near { over, ..*n }));
        }
        let far = self.near.last().filter(|_| many > NEAR).map_or(0.0, |n| places::between(n.way, eye, 1.0));
        self.found = Some((which, self.marks.changes, eye, far));
        self.told = self.told.wrapping_add(1);
    }
    /// The ground under the spot one goes to, then under the next of them, asked for; the last one's put in.
    fn grounded(&mut self, pool: Option<&Pool>, place: &Arc<Placed>) {
        if let Some(asked) = self.asked {
            let high = match self.ground.take(|r| r.high.take()) {
                At::Working => return,
                At::Done(high) => high,
                At::Free | At::Failed => None,
            };
            self.asked = None;
            let id = match asked {
                Under::Mark(id) => Some(id),
                Under::Going(way) => {
                    self.going.grounded(way, high);
                    None
                }
            };
            if let Some(n) = self.near.iter_mut().find(|n| Some(n.id) == id) {
                n.read = true;
                if let Some(high) = high.filter(|h| *h != n.high) {
                    n.high = high;
                    self.told = self.told.wrapping_add(1);
                }
            }
        }
        let going = self.going.unread(place.mapped.facts.which).map(|way| (Under::Going(way), way));
        let next = going.or_else(|| self.near.iter().find(|n| !n.read).map(|n| (Under::Mark(n.id), n.way)));
        if let (Some(pool), Some((asked, way))) = (pool, next)
            && self.ground.ask(pool, Need::Idle, |r| (r.ask, r.high) = (Some((place.clone(), way)), None))
        {
            self.asked = Some(asked);
        }
    }

    /// The marks made on this world from a ship, in the days of `marks.txt`, moved in; taken off there once they are kept here.
    fn moved_in(&mut self, place: &Placed, which: Which) {
        let Some(old) = self.file.as_ref().map(|f| f.with_file_name(OLD)).filter(|_| !self.foreign) else { return };
        let Some(text) = crate::files::text(&old) else { return };
        let world = named(which);
        let (mine, left) = old_marks(&text, &world);
        if mine.is_empty() {
            return;
        }
        for (line, way, fact) in mine {
            let [lat, lon] = lat_lon(place, way);
            // (Its number is its line's: moved twice, by two copies of the game, it is one still.)
            let id = id_of(&line);
            if let Some(p) = Place::world(&world).filter(|_| self.marks.get(id).is_none()) {
                self.made_as(id, p.on(lat, lon, 0.0), (&fact, ""));
            }
        }
        if left.lines().count() > 1 {
            crate::files::keep(&old, &left);
        } else {
            #[cfg(not(target_arch = "wasm32"))]
            let _ = std::fs::remove_file(&old);
        }
    }
}
/// What `marks.txt` has of a world: each line, the way to its place, what was there; and the file without them.
fn old_marks(text: &str, world: &str) -> (Vec<(String, V3, String)>, String) {
    let mut lines = text.lines();
    if lines.next() != Some(OLD_KIND) {
        return (Vec::new(), text.into());
    }
    let one = |l: &str| {
        let mut p = l.splitn(6, ' ');
        p.next().filter(|w| *w == world)?;
        p.next()?;
        let mut far = || p.next()?.parse::<f64>().ok().filter(|v| v.is_finite());
        let at = [far()?, far()?, far()?];
        let long = at.iter().map(|v| v * v).sum::<f64>().sqrt();
        (long > 0.0).then(|| (l.to_string(), at.map(|v| v / long), p.next().unwrap_or("").to_string()))
    };
    let (mut mine, mut left) = (Vec::new(), format!("{OLD_KIND}\n"));
    for l in lines {
        match one(l) {
            Some(m) => mine.push(m),
            None => left.extend([l, "\n"]),
        }
    }
    (mine, left)
}

/// What of a world's name comes after its system's.
pub fn body_of(which: Which) -> String {
    named(which).split_once(',').map_or_else(String::new, |n| n.1.to_string())
}
/// A way from a planet's middle (the land's axes) as its map's latitude and longitude, degrees; and back.
pub fn lat_lon(place: &Placed, way: V3) -> [f64; 2] {
    lat_lon_on_planet(place.mapped.facts.seed, place.globe.to_map(way)).map(f64::to_degrees)
}
pub fn way_at(place: &Placed, [lat, lon]: [f64; 2]) -> V3 {
    place.globe.from_map(way_on_planet(place.mapped.facts.seed, lat, lon))
}
/// The land's rules a mark made now is made under.
pub fn land() -> u32 {
    world::map::place::RULE
}
/// The same number for the same words.
fn id_of(words: &str) -> u64 {
    let h = words.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    let h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h ^ (h >> 27)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let f = std::env::temp_dir().join(format!("stargate-places-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&f);
        std::fs::create_dir_all(&f).expect("a folder");
        f
    }
    fn opened(f: &Path) -> OwnPlaces {
        let mut o = OwnPlaces::default();
        o.keeps(f, None);
        o
    }
    fn at(world: &str) -> Place {
        Place::world(world).expect("a world").on(12.5, -7.25, 0.0)
    }

    /// Every body of a system's map is named in a place as `--world` names it, and found again by that.
    #[test]
    fn a_body_is_named_as_its_world_is() {
        for seed in [3000, 12, 41, 107, 3114] {
            let env = rules::environment::seeded_planet(seed);
            let system = rules::system::star_system(&env, seed);
            let map = rules::bodies::system_bodies(&system, &env, seed);
            for i in 0..map.bodies.len() {
                let body = places::body_in(&map, i).expect("named");
                assert_eq!(places::in_map(&map, &body), Some(i), "{seed}: {body}");
                if let Some(which) = Which::of_map(seed, &map, i) {
                    assert_eq!(body_of(which), &*body, "{seed}");
                }
            }
        }
    }

    /// A mark adds one line; two copies of the game open at once lose nothing of each other's; what is taken off is gone at the next start.
    #[test]
    fn two_copies_open_at_once_lose_nothing() {
        let f = folder("two");
        let (mut a, mut b) = (opened(&f), opened(&f));
        let first = a.make(at("3000"), ("Frozen lake", "World 3000"));
        let lines = || std::fs::read_to_string(f.join(FILE)).expect("there").lines().count();
        assert_eq!(lines(), 2, "its head and the mark");
        let second = b.make(at("3000"), ("Frozen lake", "World 3000"));
        assert_eq!((lines(), b.marks.len()), (3, 2), "the other's was read first");
        a.does(Change::Gone(second));
        assert_eq!((lines(), a.marks.len()), (4, 1));
        a.star(41, "Chulak", true);
        a.star(41, "Chulak", true);
        a.star(107, "Abydos", true);
        a.star(107, "Abydos", false);
        let c = opened(&f);
        assert_eq!((c.marks.len(), c.marks.get(first).map(|m| m.name.to_string()), c.marks.star(Key::Gate(41)).is_some()), (2, Some("Frozen lake 1".into()), true));
        // (One that can't be written now is, with the next.)
        let ro = |on: bool| {
            let mut p = std::fs::metadata(f.join(FILE)).expect("there").permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            p.set_readonly(on);
            std::fs::set_permissions(f.join(FILE), p).expect("set");
        };
        let (mut d, was) = (opened(&f), lines());
        ro(true);
        d.star(12, "Abydos", true);
        assert!(d.unkept && lines() == was);
        ro(false);
        d.star(13, "Abydos", true);
        assert!(!d.unkept && lines() == was + 2);
        // (A file of something else: never written over.)
        std::fs::write(f.join(FILE), "a letter").expect("written");
        opened(&f).make(at("3000"), ("", ""));
        assert_eq!(std::fs::read_to_string(f.join(FILE)).expect("there"), "a letter");
        std::fs::remove_dir_all(&f).expect("its own folder");
    }

    /// The bookmarks the settings had are in the store by the systems' names, once, also where one is there already.
    #[test]
    fn the_settings_bookmarks_are_moved_in() {
        let f = folder("stars");
        let (mut o, mut stars) = (opened(&f), vec![1700000203, 3000]);
        o.star(3000, "World 3000", true);
        assert!(o.stars_from(&mut stars) && stars.is_empty() && !o.stars_from(&mut stars));
        let o = opened(&f);
        let name = |seed| o.marks.star(Key::Gate(seed)).map(|m| m.name.to_string());
        assert_eq!((o.marks.len(), name(1700000203), name(3000)), (2, Some("Chulak".into()), Some("World 3000".into())));
        std::fs::remove_dir_all(&f).expect("its own folder");
    }

    /// The marks of before are read a world at a time, the others' left; a line that is none, too.
    #[test]
    fn the_marks_of_before_are_read_by_world() {
        let text = format!("{OLD_KIND}\n3000 1 0 6000000 0 bare rock\n3000,2 1 1 2 3 \n3000 2 0 0 5 sea\nodd");
        let (mine, left) = old_marks(&text, "3000");
        assert_eq!(mine.iter().map(|m| (m.1, m.2.as_str())).collect::<Vec<_>>(), [([0.0, 1.0, 0.0], "bare rock"), ([0.0, 0.0, 1.0], "sea")]);
        assert_eq!(left, format!("{OLD_KIND}\n3000,2 1 1 2 3 \nodd\n"));
        assert!(old_marks("else\n3000 1 1 2 3 sea", "3000").0.is_empty());
    }
}
