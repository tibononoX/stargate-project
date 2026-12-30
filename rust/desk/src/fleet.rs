//! Every ship there is, by its own ID (`sim::craft::ShipId`; the owner, 2026-12-28: "make the ships unique entities with an ID"): where each of them that is not on the world one is on was
//! left, and where each last stood, kept from one run of the game to the next in a file beside the settings (in a page, in the browser as they are). Those on the world one is on are `berths.rs`'; one nothing is told of here
//! stands by its own gate, as it did at first.
use std::path::{Path, PathBuf};

use sim::aboard::groups::{GROUPS, Held, Set};
use sim::craft::{ALL, Craft, Numbers, ShipId};
use sim::ship::Body;
use world::moment::Chart;
use world::other_world::Which;

use crate::piloting::Piloting;
use crate::resume::named;
use crate::ships_worn::Bears;

/// In `rust/`, beside `settings.json`; out of git.
pub const FILE: &str = "ships.txt";
/// Its first line: what it is, and by which rule the gates stood (as `resume.txt`'s): a gate since placed otherwise has another chart.
fn first_line() -> String {
    format!("stargate ships 1 {}", world::map::place::RULE)
}
/// How often where they stand is looked at for the file, s.
const OFTEN: f64 = 2.0;
/// Nearer its place by its gate than this, m, a ship nobody has moved.
const MOVED: f64 = 0.5;

/// A ship as it was at a moment: the way to it from its world's middle, and the chart it was told on; where it was there, its turn, how it went, m/s; its engine on, in flight mode; standing
/// on the ground; its headlight on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Left {
    pub id: ShipId,
    pub up: [f64; 3],
    pub chart: Chart,
    pub at: [f64; 3],
    pub q: [f64; 4],
    pub v: [f64; 3],
    pub on: bool,
    pub flies: bool,
    pub stands: bool,
    pub head: bool,
}
impl Left {
    pub(crate) fn of(p: &Piloting, head: bool, r: f64) -> Left {
        let b = &p.flying.ship;
        let stands = p.flying.aloft.is_none() && b.touching;
        Left { id: p.id, up: p.up, chart: p.chart, at: b.at, q: b.q, v: if stands { [0.0; 3] } else { p.goes(r) }, on: b.on, flies: b.flies, stands, head }
    }
    /// It again, on the chart it was told on. One that stood waits for the ground under it to be read, to be set on it: the land may have been made otherwise since.
    pub(crate) fn again(&self, by: &'static Numbers, r: f64) -> Piloting {
        let mut p = Piloting::parked((self.id, by), &self.chart, r, &mut |_, _| 0.0);
        (p.up, p.chart, p.lies) = (self.up, self.chart, self.stands);
        p.flying.ship = Body { at: self.at, q: self.q, v: self.v, on: self.on, flies: self.flies, touching: self.stands, asleep: self.stands, ..p.flying.ship };
        p
    }
}
/// What is known of one: the world it was left on and how, none while it is on the world one is on; where it last stood on the ground; what its player has set of its lights and its power;
/// what it bears of the places it stood in, and the marks it keeps for good.
struct Known {
    id: ShipId,
    away: Option<(Which, Left)>,
    stood: Option<(Which, Left)>,
    set: Set,
    worn: Option<Bears>,
}
impl Known {
    fn of(id: ShipId) -> Known {
        Known { id, away: None, stood: None, set: Set::FIRST, worn: None }
    }
}
pub struct Fleet {
    /// What the game's ships go by, each craft's in its place: its own numbers, what the Ascended Editor saved over them (`saved.rs`).
    by: [&'static Numbers; ALL.len()],
    all: Vec<Known>,
    file: Option<PathBuf>,
    /// What the file has; since when it was last looked at, s.
    written: String,
    since: f64,
    /// Something set of one since it was written.
    sets: bool,
    /// The file could not be written the last time.
    pub(crate) unkept: bool,
}
impl Default for Fleet {
    fn default() -> Fleet {
        Fleet { by: crate::saved::ships_built(), all: Vec::new(), file: None, written: String::new(), since: 0.0, sets: false, unkept: false }
    }
}
impl Fleet {
    /// What a craft's go by.
    pub fn by(&self, craft: Craft) -> &'static Numbers {
        self.by[craft.number()]
    }
    /// Every one of that craft goes by these from now on (`Flown::go_by`).
    pub(crate) fn go_by(&mut self, craft: Craft, numbers: &'static Numbers) {
        self.by[craft.number()] = numbers;
    }
    /// Where they are kept from now on, and what is there.
    pub fn keeps(&mut self, root: &Path) {
        let file = root.join(FILE);
        self.written = crate::files::text(&file).unwrap_or_default();
        let (ships, sets) = read(&self.written);
        self.all = ships.into_iter().map(|(w, l)| Known { away: Some((w, l)), stood: Some((w, l)), ..Known::of(l.id) }).collect();
        for (id, set) in sets {
            self.known(id).set = set;
        }
        for (id, worn) in self.written.clone().lines().filter_map(read_worn) {
            self.known(id).worn = Some(worn);
        }
        self.file = Some(file);
    }
    fn known(&mut self, id: ShipId) -> &mut Known {
        let k = self.all.iter().position(|k| k.id == id).unwrap_or_else(|| {
            self.all.push(Known::of(id));
            self.all.len() - 1
        });
        &mut self.all[k]
    }
    /// None was ever moved: each by its own gate, in the file too.
    pub(crate) fn forgets(&mut self) {
        self.all.clear();
        self.writes();
    }
    /// One left on a world, as another is gone to.
    pub fn leaves(&mut self, world: Which, left: Left) {
        if left.id.is_lent() {
            return;
        }
        let k = self.known(left.id);
        k.away = Some((world, left));
        k.stood = if left.stands { k.away } else { k.stood };
    }
    /// What is set of one by its player, kept from now on; what was, as it is made here again.
    pub(crate) fn sets(&mut self, id: ShipId, set: Set) {
        if !id.is_lent() && self.set_of(id) != set {
            self.known(id).set = set;
            self.sets = true;
        }
    }
    pub fn set_of(&self, id: ShipId) -> Set {
        self.all.iter().find(|k| k.id == id).map_or(Set::FIRST, |k| k.set)
    }
    /// What one bears; none: not told yet.
    pub fn worn(&self, id: ShipId) -> Option<&Bears> {
        self.all.iter().find(|k| k.id == id)?.worn.as_ref()
    }
    pub fn wears(&mut self, id: ShipId, now: Bears) {
        self.known(id).worn = Some(now);
    }
    /// All of them last told so many minutes sooner than they were.
    pub(crate) fn worn_since(&mut self, minutes: f64) {
        self.all.iter_mut().filter_map(|k| k.worn.as_mut()).for_each(|w| w.seen -= 60_000.0 * minutes);
    }
    /// What was set, written once it is time, one in the air or not.
    pub(crate) fn settles(&mut self) {
        if self.sets && self.file.is_some() && self.since >= OFTEN {
            self.since = 0.0;
            self.writes();
        }
    }
    /// Those on other worlds than the one one is on, each with the world it was left on.
    pub fn away(&self) -> impl Iterator<Item = &(Which, Left)> {
        self.all.iter().filter_map(|k| k.away.as_ref())
    }
    /// Whether it is on another world than the one one is on.
    pub fn is_away(&self, id: ShipId) -> bool {
        self.all.iter().any(|k| k.id == id && k.away.is_some())
    }
    /// The next of those left on a world, for whoever comes to it: on it from now on.
    pub fn comes(&mut self, world: Which) -> Option<Left> {
        let k = self.all.iter_mut().find(|k| k.away.is_some_and(|(w, _)| w == world))?;
        k.away.take().map(|a| a.1)
    }
    /// One that is on the world one is on, however it came there.
    pub fn is_here(&mut self, id: ShipId) {
        if let Some(k) = self.all.iter_mut().find(|k| k.id == id) {
            k.away = None;
        }
    }
    /// Whether it is time to look at where those here stand: only where they are kept, and not while one flies.
    pub(crate) fn looks(&mut self, flown: bool, s: f64) -> bool {
        self.since += s;
        let looks = self.file.is_some() && !flown && self.since >= OFTEN;
        if looks {
            self.since = 0.0;
        }
        looks
    }
    /// One stands here: kept if it was ever moved from its place by its gate.
    pub(crate) fn stands(&mut self, world: Which, left: Left) {
        // (One whose lights alone were set is still nobody's move.)
        let moved = |k: &Known| k.id == left.id && (k.stood.is_some() || k.away.is_some());
        let home = is_parked(world, left.id, &left.chart, left.at);
        if !left.stands || left.id.is_lent() || home && !self.all.iter().any(moved) {
            return;
        }
        self.known(left.id).stood = Some((world, left));
    }
    /// Written, if anything of it is new: where each last stood, so that one left in the air as the game shut is where it was before it flew.
    pub(crate) fn writes(&mut self) {
        let Some(file) = &self.file else { return };
        self.sets = false;
        let text = written(self.all.iter().filter_map(|k| k.stood.as_ref())) + &written_sets(self.all.iter().map(|k| (k.id, k.set))) + &written_worn(&self.all);
        if text == self.written {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        crate::files::keep(file, &text);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let new = file.with_extension("txt.new");
            let done = std::fs::write(&new, &text).and_then(|()| std::fs::rename(&new, file));
            self.unkept = done.is_err();
            if let Err(e) = done {
                eprintln!("{}: {e}", file.display());
            }
        }
        self.written = text;
    }
}
/// Whether one stands where it is parked at first, by its own gate.
pub(crate) fn is_parked(world: Which, id: ShipId, chart: &Chart, at: [f64; 3]) -> bool {
    let ([x, z], _) = id.craft.numbers().spot;
    world == Which::gate(id.home) && chart.at_gate && (at[0] - x).hypot(at[2] - z) < MOVED
}
/// A line each: its ID, the world as `--world` names it, its numbers.
fn written<'a>(all: impl Iterator<Item = &'a (Which, Left)>) -> String {
    let mut text = first_line() + "\n";
    for (world, l) in all {
        let [r, u, a] = l.chart.turn;
        let yes = |b: bool| f64::from(u8::from(b));
        let numbers = [&l.up[..], &r, &u, &a, &[yes(l.chart.at_gate)], &l.at, &l.q, &[yes(l.on), yes(l.head)]].concat();
        text += &format!("{} {} {}\n", l.id, named(*world), numbers.iter().map(f64::to_string).collect::<Vec<_>>().join(" "));
    }
    text
}
/// A line each for what is set of one, where it is not as it is made.
const SET: &str = "set ";
fn written_sets(all: impl Iterator<Item = (ShipId, Set)>) -> String {
    let one = |(id, s): (ShipId, Set)| {
        let levels = s.levels.map(|l| l.to_string()).join(" ");
        format!("{SET}{id} {} {} {levels}\n", s.power.number(), u8::from(s.dims))
    };
    all.filter(|(_, s)| *s != Set::FIRST).map(one).collect()
}
fn read_set(line: &str) -> Option<(ShipId, Set)> {
    let mut parts = line.strip_prefix(SET)?.split(' ');
    let id = ShipId::named(parts.next()?)?;
    let v: Vec<f64> = parts.map(|p| p.parse().ok().filter(|v| (0.0..=2.0).contains(v))).collect::<Option<_>>()?;
    let [power, dims, levels @ ..]: [f64; 2 + GROUPS] = v.try_into().ok()?;
    Some((id, Set { power: *Held::ALL.get(power as usize)?, dims: dims > 0.0, levels: levels.map(|l: f64| l.min(1.0)) }))
}
/// A line each for what is borne by those that were ever moved: the others bear all their place lays on them.
const WORN: &str = "worn ";
fn written_worn(all: &[Known]) -> String {
    let moved = all.iter().filter(|k| !k.id.is_lent() && (k.stood.is_some() || k.away.is_some()));
    moved.filter_map(|k| Some(format!("{WORN}{} {}\n", k.id, k.worn.as_ref()?.numbers().iter().map(f64::to_string).collect::<Vec<_>>().join(" ")))).collect()
}
fn read_worn(line: &str) -> Option<(ShipId, Bears)> {
    let mut parts = line.strip_prefix(WORN)?.split(' ');
    let id = ShipId::named(parts.next()?)?;
    let v: Vec<f64> = parts.map(|p| p.parse().ok()).collect::<Option<_>>()?;
    Some((id, Bears::read(id, &v)?))
}
/// A line that cannot be read is left out; a file of another making, all of it.
fn read(text: &str) -> (Vec<(Which, Left)>, Vec<(ShipId, Set)>) {
    let mut lines = text.lines();
    if lines.next() != Some(&first_line()) {
        return Default::default();
    }
    let one = |line: &str| {
        let mut parts = line.split(' ');
        let (id, world) = (ShipId::named(parts.next()?)?, crate::told::which(parts.next()?)?);
        let v: Vec<f64> = parts.map(|p| p.parse().ok().filter(|v: &f64| v.is_finite())).collect::<Option<_>>()?;
        let v: [f64; 22] = v.try_into().ok()?;
        let three = |k: usize| [v[k], v[k + 1], v[k + 2]];
        let chart = Chart { turn: [three(3), three(6), three(9)], at_gate: v[12] == 1.0 };
        let left = Left { id, up: three(0), chart, at: three(13), q: [v[16], v[17], v[18], v[19]], v: [0.0; 3], on: v[20] == 1.0, flies: false, stands: true, head: v[21] == 1.0 };
        Some((world, left))
    };
    (lines.clone().filter_map(one).collect(), lines.filter_map(read_set).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn left(id: ShipId, x: f64, stands: bool) -> Left {
        Left { id, up: [0.0, 1.0, 0.0], chart: Chart::default(), at: [x, 1.0 / 3.0, -4.0], q: [0.6, 0.0, 0.8, 0.0], v: [0.0; 3], on: stands, flies: false, stands, head: stands }
    }
    const A: Which = Which::gate(3000);
    const B: Which = Which::gate(42);

    /// The one flown from A to B and left there is B's guest beside B's own, and gone from A; gone back to, it is where it was.
    #[test]
    fn a_ship_is_where_it_was_left() {
        let (mut fleet, a, b) = (Fleet::default(), ShipId::own(3000, Craft::Jumper), ShipId::own(42, Craft::Jumper));
        fleet.leaves(B, left(a, 70.0, true));
        fleet.leaves(B, left(b, 20.0, true));
        assert!(fleet.is_away(a) && fleet.is_away(b) && fleet.comes(A).is_none());
        let here = [fleet.comes(B), fleet.comes(B), fleet.comes(B)].map(|l| l.map(|l| (l.id, l.at[0])));
        assert_eq!(here, [Some((a, 70.0)), Some((b, 20.0)), None]);
        assert!(!fleet.is_away(a) && !fleet.is_away(b));
        // (A viewer's is nobody's.)
        fleet.leaves(B, left(ShipId::lent(42, Craft::Jumper), 1.0, true));
        assert!(fleet.comes(B).is_none());
    }
    /// Kept in a file and read again, each where it last stood: one left in the air where it stood before it flew; one never moved is not in it.
    #[test]
    fn they_are_kept_from_one_run_to_the_next() {
        let root = std::env::temp_dir().join(format!("stargate-ships-{}", std::process::id()));
        std::fs::create_dir_all(&root).expect("a folder");
        let (a, b) = (ShipId::own(3000, Craft::Jumper), ShipId::own(3000, Craft::Teltak));
        let mut fleet = Fleet::default();
        fleet.keeps(&root);
        let ([x, z], _) = Craft::Teltak.numbers().spot;
        fleet.stands(A, Left { at: [x, 0.0, z], ..left(b, x, true) });
        fleet.stands(A, left(a, 70.0, true));
        fleet.leaves(B, left(a, 9000.0, false));
        // (What is set of one goes with it, one nobody moved too.)
        let set = Set { power: Held::On, dims: false, levels: [1.0, 0.5, 0.0, 1.0, 1.0, 0.3] };
        fleet.sets(b, set);
        // (What the one moved bears goes with it, wherever it is.)
        let bears = Bears { lain: world::moment::ship_worn::shown(1, 0.5), podded: world::moment::ship_worn::shown(1, 0.3), aged: world::moment::ship_aged::AGES[1].1, seen: 60_000.0 * 29_700_000.0 };
        fleet.wears(a, bears);
        fleet.wears(b, bears);
        fleet.writes();
        let mut again = Fleet::default();
        again.keeps(&root);
        assert_eq!((again.worn(a), again.worn(b)), (Some(&bears), None));
        // (Begun again: each by its own gate, in the file too.)
        fleet.forgets();
        let mut anew = Fleet::default();
        anew.keeps(&root);
        assert!(!fleet.is_away(a) && anew.all.is_empty());
        std::fs::remove_dir_all(&root).expect("cleared");
        assert_eq!((again.comes(A), again.comes(A), again.comes(B)), (Some(left(a, 70.0, true)), None, None));
        assert_eq!((again.set_of(a), again.set_of(b), anew.set_of(b)), (Set::FIRST, set, Set::FIRST));
        assert!(read("else\n").0.is_empty() && read(&format!("{}\n3000-jumper-1 3000 1 2\nset 3000-jumper-1 3 1\n", first_line())) == Default::default());
    }
}
