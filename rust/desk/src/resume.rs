//! Where a run is, kept in a file so that the next one starts there (`--resume`): for who works on the game, its Rust rebuilt and the game
//! opened again by `tools/dev.ps1` at the same moment. Its world, its clock, the eye, on foot or flying, the jumper and whether one sits in
//! it, the camera, the screen open. Nothing of it is the player's: it is out of git, and a game that is not told `--resume` neither reads nor
//! writes it.
use std::path::{Path, PathBuf};
use std::time::Duration;
use web_time::Instant;

use base::report::said;
use sim::clock::Pace;
use sim::rig::View;
use ui::{MapLevel, Page, Shown};
use world::moment::Chart;
use world::other_world::Body;
use world::worlds::{Stand, Which};

use crate::flown::Flown;
use crate::screened::Screened;
use crate::told::Told;

/// In `rust/`, beside `settings.json`.
pub const FILE: &str = "resume.txt";
/// What `tools/dev.ps1` says of its build while it runs (`building`, `failed`), in `rust/`: none, nothing to say.
pub const BUILD: &str = "out/dev-build.txt";
/// Its first line: a file of another making is not read.
const KIND: &str = "stargate resume";
/// Its first line: what it is, and by which rule the gates stood: all of it is told from its world's gate, and a gate since placed or turned otherwise is another's.
fn first_line() -> String {
    format!("{KIND} {}", world::map::place::RULE)
}
/// How often it is written while the game runs; and the build's word looked at.
const AGAIN: Duration = Duration::from_secs(2);
const LOOK: Duration = Duration::from_millis(500);

/// The ship at hand, where it was: which it is, by its ID; the way to it from its planet's middle and the chart it was told on; its foot on that chart, its turn; powered,
/// in flight mode; whether it stands on something.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jumper {
    pub id: sim::craft::ShipId,
    pub up: [f64; 3],
    pub chart: Chart,
    pub at: [f64; 3],
    pub q: [f64; 4],
    pub on: bool,
    pub flies: bool,
    pub stands: bool,
}

/// Where a run was.
#[derive(Clone, Debug, PartialEq)]
pub struct Resume {
    /// As `--world` names it.
    pub world: String,
    pub gate: Option<[f64; 4]>,
    /// The way to the eye from its world's middle, how high, round and down, radians (as a report's).
    pub eye: [f64; 6],
    /// Its clock, where who works on the game has put it off the real moment: where it was, ms, and so many times as fast as life; or held there
    /// (`--now`). Neither: the real moment.
    pub clock: Option<[f64; 2]>,
    pub held: Option<f64>,
    pub walks: bool,
    /// The camera on foot, of `View::ALL`.
    pub view: usize,
    pub jumper: Option<Jumper>,
    pub seated: bool,
    /// Seated, seen from outside it, from so far off, m.
    pub chased: Option<f64>,
    pub shown: Option<Shown>,
    /// The developer's panel.
    pub panel: bool,
}

/// A world as `--world` names it.
pub fn named(w: Which) -> String {
    let s = w.seed;
    match w.body {
        Body::Gate => s.to_string(),
        Body::Planet(k) => format!("{s},{k}"),
        Body::Moon(m) => format!("{s},planet-{s}-{}-{}{}", m.planet, if m.own { "moon-" } else { "" }, m.nth),
    }
}

pub(crate) fn shown_named(s: Shown) -> String {
    match s {
        Shown::Paused => "paused".into(),
        Shown::Encyclopedia => "encyclopedia".into(),
        Shown::Options(p) => format!("options {}", p.name()),
        Shown::Map(l) => format!("map {}", ["ground", "planet", "system", "galaxy"][l as usize]),
    }
}
/// `paused`, `options sound`, `map galaxy` (`:` for the space on the command line).
pub(crate) fn shown_of(text: &str) -> Option<Shown> {
    let text = text.replace(':', " ").to_lowercase();
    let (what, which) = text.split_once(' ').unwrap_or((&text, ""));
    match what {
        "paused" => Some(Shown::Paused),
        "encyclopedia" => Some(Shown::Encyclopedia),
        "options" => Page::ALL.into_iter().find(|p| p.name().to_lowercase() == which).map(Shown::Options),
        "map" => [MapLevel::Ground, MapLevel::Planet, MapLevel::System, MapLevel::Galaxy].into_iter().find(|l| shown_named(Shown::Map(*l)) == text).map(Shown::Map),
        _ => None,
    }
}

fn numbers(list: &[f64]) -> String {
    list.iter().map(f64::to_string).collect::<Vec<_>>().join(",")
}

impl Resume {
    /// Where `f` is now; `t`, what the run was told (its gate, if it is still on that world).
    pub fn of(f: &Flown, screened: &Screened, t: &Told) -> Resume {
        let (which, at) = (f.over.place().mapped.facts.which, &f.at);
        let gate = match t.from.gate {
            Stand::At([x, y, z], facing) if t.world == Some(which) => Some([x, y, z, facing]),
            _ => None,
        };
        let jumper = f.ship.as_ref().map(|p| {
            let b = &p.flying.ship;
            Jumper { id: p.id, up: p.up, chart: p.chart, at: b.at, q: b.q, on: b.on, flies: b.flies, stands: b.touching }
        });
        Resume {
            world: named(which),
            gate,
            eye: [at.up[0], at.up[1], at.up[2], at.y, at.yaw, at.pitch],
            clock: match f.pace() {
                Pace::Times(n) if !f.still => Some([f.now(), n]),
                _ => None,
            },
            held: f.still.then(|| f.now()),
            walks: f.walks,
            view: View::ALL.iter().position(|v| *v == f.walking.view).unwrap_or(0),
            jumper,
            seated: f.seated,
            chased: f.chased.as_ref().map(|_| f.outside_far.0),
            shown: screened.ui.shown,
            panel: screened.ui.dev.0,
        }
    }

    /// Where `f` is now, for the run's log: at its own moment even where that is the real one, which will have gone on when it is read.
    pub fn logged(f: &Flown, screened: &Screened, t: &Told) -> String {
        let mut r = Resume::of(f, screened, t);
        if r.held.is_none() && r.clock.is_none() {
            r.clock = Some([f.now(), 1.0]);
        }
        r.written()
    }

    /// Where a run was at a second of it, from its log (`--from-run=1798094635123:84.2`, as the developer's panel names both; its file, or its folder's
    /// name for it): the last it kept up to then.
    pub fn of_run(asked: &str, logs: &Path) -> Result<Resume, String> {
        // (The last `:` parts them: a path has one of its own after its disk's letter.)
        let (run, second) = asked.rsplit_once(':').and_then(|(r, s)| Some((r, s.parse::<f64>().ok()?))).ok_or(format!("{asked}: a run and a second of it: 1798094635123:84.2"))?;
        let file = if run.ends_with(".jsonl") { PathBuf::from(run) } else { logs.join("runs").join(format!("{:0>14}.jsonl", run)) };
        let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let kept = |line: &str| {
            let v: serde_json::Value = serde_json::from_str(line).ok()?;
            (v["t"].as_f64()? <= second).then(|| Resume::read(v["here"].as_str()?)).flatten()
        };
        text.lines().filter(|l| l.contains("\"here\"")).filter_map(kept).next_back().ok_or(format!("{}: it did not keep where it was by then", file.display()))
    }

    pub fn written(&self) -> String {
        let b = |v: bool| u8::from(v).to_string();
        let mut text = format!("{}\nworld: {}\neye: {}\n", first_line(), self.world, numbers(&self.eye));
        if let Some(g) = self.gate {
            text += &format!("gate: {}\n", numbers(&g));
        }
        text += &match (self.held, self.clock) {
            (Some(ms), _) => format!("held: {ms}\n"),
            (None, Some(c)) => format!("clock: {}\n", numbers(&c)),
            (None, None) => String::new(),
        };
        text += &format!("walks: {}\nview: {}\nseated: {}\nchased: {}\npanel: {}\n", b(self.walks), self.view, b(self.seated), self.chased.unwrap_or(0.0), b(self.panel));
        if let Some(j) = self.jumper {
            let [r, u, a] = j.chart.turn;
            let all = [&j.up[..], &r, &u, &a, &[f64::from(u8::from(j.chart.at_gate))], &j.at, &j.q, &[f64::from(u8::from(j.on)), f64::from(u8::from(j.flies))]].concat();
            text += &format!("jumper: {}\nship: {}\nstands: {}\n", numbers(&all), j.id, b(j.stands));
        }
        if let Some(s) = self.shown {
            text += &format!("shown: {}\n", shown_named(s));
        }
        text
    }

    /// None: not such a file, or of another making.
    pub fn read(text: &str) -> Option<Resume> {
        if text.lines().next() != Some(&first_line()) {
            return None;
        }
        let list = |name: &str| -> Option<Vec<f64>> { said(text, name)?.split(',').map(|v| v.trim().parse().ok().filter(|v: &f64| v.is_finite())).collect() };
        let one = |name: &str| list(name).and_then(|v| v.first().copied());
        let yes = |name: &str| one(name) == Some(1.0);
        let jumper = list("jumper").and_then(|v| {
            let v: [f64; 22] = v.try_into().ok()?;
            let three = |k: usize| [v[k], v[k + 1], v[k + 2]];
            let chart = Chart { turn: [three(3), three(6), three(9)], at_gate: v[12] == 1.0 };
            let id = said(text, "ship").and_then(sim::craft::ShipId::named)?;
            let (on, flies) = (v[20] == 1.0, v[21] == 1.0);
            // (A file from before that was kept says nothing of it: only one in flight mode was known aloft.)
            let stands = one("stands").map_or(!(on && flies), |s| s == 1.0);
            Some(Jumper { id, up: three(0), chart, at: three(13), q: [v[16], v[17], v[18], v[19]], on, flies, stands })
        });
        Some(Resume {
            world: said(text, "world")?.to_string(),
            gate: list("gate").and_then(|v| v.try_into().ok()),
            eye: list("eye")?.try_into().ok()?,
            clock: list("clock").and_then(|v| v.try_into().ok()),
            held: one("held"),
            walks: yes("walks"),
            view: one("view").map_or(0, |v| v as usize).min(View::ALL.len() - 1),
            jumper,
            seated: yes("seated"),
            chased: one("chased").filter(|far| *far > 0.0),
            shown: said(text, "shown").and_then(shown_of),
            panel: yes("panel"),
        })
    }

    /// What the run is told from it: its world, its gate, the eye, the clock. False: its world is not one.
    pub fn told(&self, t: &mut Told) -> bool {
        let Some(which) = crate::told::which(&self.world) else { return false };
        (t.world, t.world_named) = (Some(which), Some(self.world.clone()));
        t.from.gate = self.gate.map_or(Stand::Drawn, |[x, y, z, facing]| Stand::At([x, y, z], facing));
        (t.from.at, t.from.hour, t.from.first) = (Some(self.eye), None, None);
        (t.from.now, t.from.kept, t.from.pace) = (self.held, self.clock.map(|c| c[0]), self.clock.map(|c| c[1]));
        true
    }

    /// The rest, once its world is open: on foot or not, the camera, the jumper and its seat, the screen open.
    pub fn put(&self, f: &mut Flown, screened: &mut Screened) {
        self.stood(f);
        screened.ui.show(self.shown);
        screened.ui.dev.0 = self.panel && screened.ui.dev.1;
    }
    /// All of that but the screen: a ship out in space is one's ground there, whatever the free camera is refused.
    pub fn stood(&self, f: &mut Flown) {
        if self.walks != f.walks {
            f.walks_again(self.walks);
        }
        f.walking.view = View::ALL[self.view.min(View::ALL.len() - 1)];
        if let Some(j) = self.jumper {
            jumper_at(f, j, self.seated && self.walks);
            if let Some(far) = self.chased.filter(|_| f.seated) {
                f.seen_from(far);
            }
        }
    }
}

/// One parked, as it was: made parked, it would stand on the ground, asleep; in flight mode, or standing on nothing, it is aloft, high in space too, where only
/// aloft does it go out of its world, and awake (asleep, it stood in the air whatever its throttle, till it was asked up; a hovering one too: ticket 241).
fn as_it_was(b: sim::ship::Body, j: &Jumper) -> sim::ship::Body {
    let aloft = j.on && j.flies || !j.stands;
    sim::ship::Body { at: j.at, q: j.q, on: j.on, flies: j.flies, touching: b.touching && !aloft, asleep: b.asleep && !aloft, ..b }
}
/// The jumper put where it was (the ground under it is not waited for); one sat in its pilot's seat, if one was.
pub(crate) fn jumper_at(f: &mut Flown, j: Jumper, seated: bool) {
    let mut p = crate::piloting::Piloting::parked((j.id, f.fleet.by(j.id.craft)), &j.chart, f.over.radius(), &mut |_, _| 0.0);
    (p.up, p.chart) = (j.up, j.chart);
    p.flying.ship = as_it_was(p.flying.ship, &j);
    p.switches = f.fleet.set_of(j.id).into();
    f.fleet.is_here(j.id);
    f.berths.all.retain(|b| b.pilot.id != j.id);
    (f.ship, f.seated) = (Some(p), false);
    if seated {
        sat_in(f, sim::seated::pilot_of(j.id.craft));
    }
}
/// One sat at once in that place of the jumper as it is now, set down already.
pub(crate) fn sat_in(f: &mut Flown, place: usize) {
    use sim::seated::{Stood, seat_of};
    let Some(b) = f.ship.as_ref().map(|p| p.flying.ship) else { return };
    let own = f.walking.aboard(&crate::boarding::parked_of(&b)).own;
    let seat = seat_of(&b.craft.seats()[place], &own, sim::ship::STANDS, 1.0, [0.0; 2]);
    let from = Stood { at: seat.at, hold: seat.hold, feet: seat.feet };
    let mut boarding = f.boarding.take().filter(|g| g.craft() == b.craft).unwrap_or_else(|| f.berths.now(b.craft));
    boarding.sitting = Some(crate::boarding::Sitting { t: 1.0, from, seat, place, eye: None, heads: None });
    f.boarding = Some(boarding);
    f.seated = true;
}

/// Where none is resumed: on foot, the camera, the screen open, as the command line asked (`--walk`, `--camera`, `--open`); on foot through
/// his eyes unless it asked to fly (`--fly`, `--from`; the owner, 2026-12-21: "make 1st person spawn by default, not camera mode").
pub fn asked(t: &Told, f: &mut Flown, screened: &mut Screened) {
    if let Some(s) = t.spot {
        s.turned(f);
    }
    if (t.walk || !t.fly) != f.walks {
        f.walk();
    }
    if let Some(v) = t.camera {
        f.walking.view = View::ALL[v.min(View::ALL.len() - 1)];
    }
    if t.open.is_some() {
        screened.ui.show(t.open);
    }
}

/// The views on foot as `--camera` names them, in the order of `View::ALL`.
pub const VIEWS: [&str; 4] = ["near", "middle", "far", "eyes"];

/// The run told `--resume`: what it starts from; none, the file is not there or not of this making (the run starts as it was told).
pub fn started(t: &mut Told, root: &Path) {
    // (Of a first world being drawn, its home is where it is made: `Flown::new_told`.)
    t.home = t.world.filter(|_| t.from.first.is_none()).map(|w| (w, t.from.clone()));
    if let Some(run) = t.run.clone() {
        let logs = t.logs.as_ref().map_or_else(|| root.join("logs"), PathBuf::from);
        match Resume::of_run(&run, &logs) {
            Ok(r) if r.told(t) => {
                println!("as it was at {run}: {}", r.world);
                t.resumed = Some(r);
            }
            Ok(r) => println!("{run}: {} is no world", r.world),
            Err(e) => println!("{e}; started as told"),
        }
        return;
    }
    if t.resume != Some(true) {
        return;
    }
    let read = crate::files::text(&crate::away::save(root).join(FILE)).and_then(|text| Resume::read(&text));
    match read {
        Some(r) if r.told(t) => {
            println!("resumed: {}", r.world);
            t.resumed = Some(r);
        }
        _ => println!("nothing to resume: started as told"),
    }
}

/// While the run lasts: the file written every two seconds and as it closes; what the build says, a toast top right.
pub struct Keeper {
    file: PathBuf,
    later: crate::files::Later,
    build: PathBuf,
    written: Instant,
    looked: Instant,
    said: Option<String>,
}
impl Keeper {
    pub fn new(root: &Path) -> Keeper {
        let long = Instant::now().checked_sub(AGAIN).unwrap_or_else(Instant::now);
        Keeper { file: crate::away::save(root).join(FILE), later: Default::default(), build: root.join(BUILD), written: long, looked: long, said: None }
    }
    /// Each frame: written if it is time, or `now`.
    pub fn beat(&mut self, f: &Flown, screened: &mut Screened, t: &Told, now: bool) {
        if now || self.written.elapsed() > AGAIN {
            self.written = Instant::now();
            self.later.put(&self.file, Resume::of(f, screened, t).written());
            if now {
                self.later.ends();
            }
        }
        if self.looked.elapsed() > LOOK {
            self.looked = Instant::now();
            let said = std::fs::read_to_string(&self.build).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
            if said != self.said {
                screened.building(match said.as_deref() {
                    Some("building") => Some(ui::Toast { text: "Rebuilding\u{2026}", busy: true }),
                    Some(_) => Some(ui::Toast { text: "Build failed: see its window", busy: false }),
                    None => None,
                });
                self.said = said;
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use sim::craft::Craft;
    use world::other_world::MoonId;

    fn one() -> Resume {
        let chart = Chart { turn: [[0.0, 0.6, 0.8], [1.0, 0.0, 0.0], [0.0, 0.8, -0.6]], at_gate: false };
        Resume {
            world: "3000,planet-3000-2-moon-1".into(),
            gate: Some([0.1, 0.9, 0.2, 4.7]),
            eye: [0.12, 0.98, -0.03, 6_371_123.25, 1.25, -0.125],
            clock: Some([2.95e10, 0.0]),
            held: None,
            walks: true,
            view: 2,
            jumper: Some(Jumper { id: sim::craft::ShipId::own(3000, Craft::Teltak), up: [0.0, 1.0, 0.0], chart, at: [11.0, 3.5, 2.0], q: [0.0, 0.7, 0.0, 0.7], on: true, flies: false, stands: true }),
            seated: true,
            chased: Some(31.5),
            shown: Some(Shown::Options(Page::Sound)),
            panel: true,
        }
    }

    #[test]
    fn a_run_s_second_is_found_in_its_log() {
        let logs = std::env::temp_dir().join(format!("stargate-runs-{}", std::process::id()));
        std::fs::create_dir_all(logs.join("runs")).unwrap();
        let line = |t: f64, k: f64| serde_json::json!({ "t": t, "here": Resume { eye: [k; 6], ..one() }.written() }).to_string();
        let text = ["{\"at\":1}".into(), line(1.0, 1.0), "{\"t\":1.5,\"frames\":60}".into(), line(2.0, 2.0), line(3.0, 3.0)].join("\n");
        std::fs::write(logs.join("runs/01798094635123.jsonl"), text).unwrap();
        let at = |asked: &str| Resume::of_run(asked, &logs).map(|r| r.eye[0]);
        assert_eq!((at("1798094635123:2.9"), at("1798094635123:3"), at("1798094635123:900")), (Ok(2.0), Ok(3.0), Ok(3.0)));
        assert!(at("1798094635123:0.5").is_err() && at("1798094635123").is_err() && at("5:1").is_err());
        let _ = std::fs::remove_dir_all(&logs);
    }

    /// Left in flight, it flies on by its throttle as the run starts again; parked, it stays where it is.
    #[test]
    fn a_jumper_left_in_flight_flies_on() {
        use sim::ship::{Ask, Body, FLIGHT, World, flown};
        let j = Jumper { at: [0.0, 300.0, 0.0], q: [1.0, 0.0, 0.0, 0.0], on: true, flies: true, stands: false, ..one().jumper.unwrap() };
        let after = |j: &Jumper| (0..240).fold(as_it_was(Body::parked([0.0; 3], 0.0), j), |b, _| flown(&b, &Ask { throttle: 1.0, ..Ask::default() }, &World::plain(9.8, &|_, _| 0.0), 1.0 / 120.0, &FLIGHT));
        let gone = |b: Body| (b.at[0] - j.at[0]).hypot(b.at[2] - j.at[2]);
        assert!(gone(after(&j)) > 20.0, "{} m in two seconds", gone(after(&j)));
        assert_eq!(gone(after(&Jumper { on: false, flies: false, stands: true, ..j })), 0.0);
    }
    /// Left hovering in space, W held takes it on at once as the run starts again; hovering but stood on the ground, it stands there, asleep, as it did (ticket 241).
    #[test]
    fn a_jumper_left_hovering_answers_as_it_did() {
        use sim::ship::{Ask, Body, FLIGHT, World, flown};
        let high = Jumper { at: [0.0, 3.6e6, 0.0], q: [1.0, 0.0, 0.0, 0.0], on: true, flies: false, stands: false, ..one().jumper.unwrap() };
        let kept = |j: Jumper| Resume::read(&Resume { jumper: Some(j), ..one() }.written()).unwrap().jumper.unwrap();
        let after = |j: Jumper, ask: Ask| (0..480).fold(as_it_was(Body::parked([0.0; 3], 0.0), &kept(j)), |b, _| flown(&b, &ask, &World::plain(1.6, &|_, _| 0.0), 1.0 / 120.0, &FLIGHT));
        let b = after(high, Ask { throttle: 1.0, ..Ask::default() });
        assert!(b.at[0].hypot(b.at[2]) > 5.0, "{:?} in four seconds", b.at);
        let low = Jumper { at: [0.0; 3], stands: true, ..high };
        let b = after(low, Ask::default());
        assert!(b.on && b.touching && b.asleep && b.at == [0.0; 3], "{b:?}");
        // (A file from before.)
        let old = |j: Jumper| Resume::read(&Resume { jumper: Some(j), ..one() }.written().replace("stands: ", "was: ")).unwrap().jumper.unwrap().stands;
        assert!(old(high) && !old(Jumper { flies: true, ..high }));
    }
    #[test]
    fn a_place_written_is_read_the_same() {
        let r = one();
        assert_eq!(Resume::read(&r.written()), Some(r.clone()));
        let other = Resume { held: Some(1.765e12), clock: None, gate: None, jumper: None, shown: Some(Shown::Map(MapLevel::Galaxy)), ..r };
        assert_eq!(Resume::read(&other.written()), Some(other));
        // (One at the real moment says nothing of its clock, and the next shows the real one, whatever it was told.)
        let live = Resume { clock: None, ..one() };
        let mut t = Told::of(["--world=42", "--hour=10", "--pace=60"].into_iter().map(String::from)).expect("told");
        assert!(live.told(&mut t) && t.from.pace() == Pace::Live && !live.written().contains("clock"));
        assert!(one().told(&mut t) && t.from.kept == Some(2.95e10) && t.from.pace() == Pace::Times(0.0));
        assert_eq!(shown_of("options:Sound"), Some(Shown::Options(Page::Sound)));
        assert_eq!(shown_of("map:system"), Some(Shown::Map(MapLevel::System)));
        assert_eq!(shown_of("options:nowhere"), None);
        for w in [Which::gate(3000), Which { seed: 7, body: Body::Planet(3) }, Which { seed: 9, body: Body::Moon(MoonId { planet: 1, own: false, nth: 2 }) }] {
            assert_eq!(crate::told::which(&named(w)), Some(w));
        }
    }

    #[test]
    fn no_file_or_an_old_one_starts_as_told() {
        let dir = std::env::temp_dir().join(format!("stargate-resume-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let of = |args: &str| Told::of(args.split(' ').map(String::from)).expect("told");
        let mut t = of("--world=42 --hour=10 --resume");
        started(&mut t, &dir);
        assert!(t.resumed.is_none() && t.world == Some(Which::gate(42)) && t.from.hour == Some(10.0));
        std::fs::write(dir.join(FILE), one().written().replace(&first_line(), "stargate resume 1")).expect("written");
        started(&mut t, &dir);
        assert!(t.resumed.is_none() && t.world == Some(Which::gate(42)));
        std::fs::write(dir.join(FILE), one().written()).expect("written");
        let mut kept = of("--world=42 --resume=new");
        started(&mut kept, &dir);
        assert!(kept.resumed.is_none() && kept.resume == Some(false));
        started(&mut t, &dir);
        assert!(t.resumed == Some(one()) && t.world_named.as_deref() == Some("3000,planet-3000-2-moon-1") && t.from.hour.is_none() && t.from.at == Some(one().eye));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A run starts on foot through his eyes (the owner, 2026-12-21), unless told to fly or told a place to fly from.
    #[test]
    fn a_run_starts_on_foot_unless_told_to_fly() {
        let of = |args: &str| Told::of(args.split(' ').map(String::from)).expect("told");
        let walks = |t: &Told| t.walk || !t.fly;
        assert!(walks(&of("--world=3000 --hour=14")) && walks(&of("--world=3000 --walk --from=0,12,2,0,0")));
        assert!(!walks(&of("--world=3000 --fly")) && !walks(&of("--world=3000 --from=0,12,60,0,5")));
        assert_eq!(crate::walking::Walking::default().view, View::Eyes);
    }
}
