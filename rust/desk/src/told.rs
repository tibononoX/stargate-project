use draw::smooth::Edges;
use ui::settings::Level;
use world::worlds::{Stand, Which};

use crate::start::From;

pub const HELP: &str = "cargo run --release -p desk -- [a view, a folder of worlds/: 1km if none] [told]
  --vulkan          by Vulkan, not Direct3D 12
  --fxc             by Direct3D's old compiler
  --by-text         Direct3D's code not kept between starts: made by wgpu from the texts
  --unchecked       the shaders without the checks a page must have
  --full, --free    full screen; as many frames as the card can
  --shot=<file>     the view drawn once, its colours written there, no window
  --time=200        so many frames timed, no window
  --tries=out/tries   the view again with each version of the shaders in that folder (tools/today/tries.mjs), from this one start: with --time
                    each timed, with --shot=out/x each one's picture (out/x-<its name>.rgba); those built in first, and last again;
                    with --views, so at each view of the list: timed with --time, else its pictures
  --weigh=colour.living.7   what each of its functions costs its compiler, no window (colour.living.7:groundAt,iceSeen_: those alone); with --world, of that world's
  --quiet           no sound played
  --load            the game opened as it is played, closed once all of it is in round the eye: how long each part of its load took
  --warm            no window: the shaders compiled and the world's slow parts made and kept, so that the next start is short; after a build (with --resume: where one was)
  --shaders=out/shaders   no window, no world: every shader of every kind of world compiled for DirectX 12, its code laid in that folder (what a release brings)
  --lose            the card lost on purpose, and all made again: after the picture of --shot, or some seconds into the window
  --live=3000       the land made by us from that seed (3000,planet-3000-3-moon-3: another of its bodies), in the place of the view's own
  --world=3000      a world of that seed, whole, flown over freely: no view (its other bodies as with --live)
  --gate=0.1,0.9,0.2,4.7  its gate said to stand there (the way to it from its planet's middle, how it faces, radians): where today's game has it
  --edges=frames    how edges are smoothed: off, simple (in each frame alone), frames (over several frames, as it is without this); F7 in the window
  --new-light       said no more, taken still: the game's own light since 2026-12-25 (docs/rust-plan/15-the-new-light)
  --creepers=0.6    how much of its creeping plant a gate wears, 0 to 1, whatever its world drew; 0.6,7: as world 7 has it
  --glow=1          how much of the glow round what is brighter than the screen can show: 0, none; F2 in the window turns it off or on
  --squeeze=1       how much the brightest parts of a view are brought down toward the rest: 0, not; F2 again
  --new-suns        said no more, taken still: the game's own suns since 2026-12-25 (docs/rust-plan/19-the-suns)
  --rings=out/ring  the near ground as it is kept round where one stands, a picture a ring (out/ring-0.rgba ...), 2048 a side; with --shot
  --from-report=logs/fault-….txt   the world, the place and the moment a report of a fault tells of (with --shot, or in the window)
  --spot='3000 5.08N 29.93E ...'  where the developer's panel says a run was, read off a picture of it: world, place, look, moment, on foot or flying
  --from-run=1798094635123:84.2   all as it was at that second of that run, the jumper and its seat too, from its log (logs/runs/), if it is still there
  --walk            on foot from the start (F6): the window's own, through his eyes, unless --fly or --from is told
  --fly             flying freely from the start (F6), not on foot
  --camera=eyes     on foot, seen so: near, middle, far (behind him), eyes
  --open=options:sound   a screen open from the start: paused, options:<game, graphics, sound, controls, interface>, map:<planet, system, galaxy>
  --resume          from where the last run told so was (resume.txt, kept every 2 s and as it closes); none there: as told (--resume=new: as told, and kept)
  --visit           with --world: as a new game there, the player's save neither read nor written (what the launcher's seed asks)
  --drive=<folder>  given orders by files written there, while open: rust/docs/recipes/driving-an-open-copy.md (a development build's alone); its
                    window behind the others, silent, --size its size; the player's settings read, never written
  --unseen          with --drive: drawn into a picture of its own, for a computer with no screen to be had, reached over the network
  --reads=<file>    a file of such orders read, and no more: each line that is not one said, with why
  --pads            with --drive: the game controllers read too, as in the game played (without it a driven copy hears none)
  --logs=<folder>   where reports of faults are written; without it logs/
  --who=<name>      whose copy it is, in the window's title (a session trying things names its own; <name>, timing if it times)
  --fault=main      a fault made on purpose once its world is drawn, to try its report and its run's log: main, pool (a job's), card (lost for good)
  --from=0,12,60,0,5  from there: east and south of its gate, up, m; turned left and down, degrees
  --at=25.871,41.296  over there instead, its latitude and longitude as the developer's panel tells them (--from's height and turns kept)
  --hour=10, --now=<ms>, --pace=60   the hour its clock shows there; the rules' clock's time, held still; time going so many times as fast as life (60: an
                    Earth's day in 24 minutes); none of them: the real moment, a day on Earth lasting a day
  --tour=20         flown from its ground to space and down, so many seconds, each beat timed, no window; with --shot=out/tour, eight pictures
  --level=10,60,40  level over the land for 10 s, 60 m over its ground, at 40 m/s: what a beat takes the card, standing still there and then flying, no window
  --pops=30         the flight that tells pops: straight down from 3,000 km to standing in so many seconds, and back up, each frame against the one before (30,2000: level at 2000 m instead, ahead for 30 s); with --shot=out/pop, the pictures before and after the worst, or of the frames --pops-see=1068,1102 names
  --pops-finer=24   the second measure: down the same flight, at so many heights, the view drawn as it is and again with its land twice as fine (its
                    pieces, and its map's levels from twice as high), part by part: what the land lacks there, where the first measure sees nothing come
                    at once; with --shot=out/finer, the pictures of each height where it lacks much
                    (both flown over the place --at names, its heights over its ground there, in the place of by the gate)
  --scales=150,400,1000   the ground's detail by its size, 1 to 32 km, an octave apart, on the land's colour before the air: straight down
                    at so many heights (km), over the place --at names or by the gate, a line a height (9b, l: the owner's even rule); with
                    --shot=out/scales, each height's picture
  --reference=250,400,1100   the land as drawn against its reference: straight down at so many heights (km), over the place --at names or by
                    the gate, the same view drawn again 4 x 4 as fine from its map's finest level everywhere, no page baked; ΔE part by part, a line a
                    height (rust-plan/13, step 0); with --shot=out/ref, each height's two pictures; with --again too, its references read from
                    there, as they were written before, not drawn again (minutes each)
  --views=out/list.txt  many pictures from one start: each view of a list, a line each, `name latitude,longitude hour metres,left,down` (`gate` for a
                    place: over the gate), written to --shot's name, -<the view's> and .rgba
                    after these four words, what else is there: on=foot, cave=45 (so far in the cave nearest, m, his flashlight on), world=12, worlds=beside, dialled=9000 (ms), fires=30, jumper=inside or jumper=31 (m), trip=2.5 (s); with --tries, slides=1.4 or 1.4:40 (m/s, and degrees a second);
                    with --time=200 what each pass takes in each, in the place of its picture
  --alike           with --views and --now, each begun as if alone, its world opened anew: the same picture each time, within 1 of 255, whatever was seen
                    before it, for twice the time; and the frame after each, no time gone by
  --no-weather      without its weather as far as it is built: no clouds seen from high up
  --before-air      its land drawn without its air, its colour as it is lit (with --shot)
  --crowns=1km      its woods' colours from afar as a view has them, not as its own trees' pictures do
  --bare            its land alone, no tree on it
  --torch           his flashlight on from the start (with --shot and --walk: its beam on what is before him, at night by --hour)
  --rock-anew       the paint of the cliffs worked out at every frame, not kept from the last: slower beside them, to compare
  --old-look        as today's game had it, to compare: from high up, the eye metered with the black round the planet, the land's air not read from the air's picture alone; its land without its mountains' ranges
  --keep=out/walk.asks  what is asked, beat by beat, written there as the window closes
  --play=out/walk.asks  such a file played from where one starts, before the picture is taken (with --shot)
  --sunmap=185      how far round the eye the sun's near map of its trees reaches, m: as a view of today's had it
  --suns-timed      both sun's maps drawn at every beat, as at their worst in play, their card times with F8's
  --lights=12.5,14  the northern lights held there: their time and their flow, s
  --quality=ultra   with --shot, --time or --views: drawn by that Graphics setting, low, medium, high (as it is without this) or ultra
  --drawn=1920x1080 with those: its world drawn at so many points at the most, the window as large as --size has it (Graphics, Resolution), whatever its quality; in an open window, once a Resolution is chosen there
  --clear           without clouds, fog or rain, at any hour
  --levels          the far land coloured by its map's levels and baked pages (as F4)
  --wide=1.0264     the tangent of half the window's width
  --salt=7          the shaders' texts changed, so that nothing kept is used
  --room=25         the card as if it had but so many hundredths of its memory: what a small one does when it runs short
  --card-has=4      the card as if it had so many GB of its own: what the game gives a small one, on any
  --without=directx as if DirectX 12 found no card here; --without=cards: nor Vulkan (what the player then gets)
  --blocks=64       the card's memory taken so many MB at a time, not as the game has it: to compare
  --size=1280x720   the picture's size
  --eye=30,10,0,200,500   turned right and down, degrees, then carried right, up and ahead, m";

/// What the program is told as it is started.
#[derive(Clone, Default)]
pub struct Told {
    pub help: bool,
    pub view: String,
    pub by: By,
    pub full: bool,
    pub free: bool,
    pub lose: bool,
    pub quiet: bool,
    /// Closed once it is loaded (`--load`); loaded for the next start alone, without a window (`--warm`).
    pub load: bool,
    pub warm: bool,
    /// The folder every shader's code is laid in, for a release to bring (`kept::laid`).
    pub shaders: Option<String>,
    pub shot: Option<String>,
    pub time: Option<usize>,
    /// The folder of the shaders' versions to go through (`tries.rs`).
    pub tries: Option<String>,
    pub live: Option<Which>,
    /// How edges are smoothed; none: over several frames.
    pub edges: Option<Edges>,
    pub quality: Option<Level>,
    /// `--drawn`: how many points its world is drawn at, at the most.
    pub drawn: Option<u32>,
    /// `--squeeze`: how much the range of light is squeezed with it (none: as the game has it, 1; F2).
    pub squeeze: Option<f64>,
    /// `--glow`: how much of the glow round what is brighter than the screen can show is laid with it (none: the eye's own, 1; F2).
    pub glow: Option<f64>,
    /// `--creepers`: how much of its creeping plant a gate wears (0 to 1), whatever its world's own draw, and the seed its habit is drawn from (its world's); none: its own.
    pub creepers: Option<(f64, Option<u32>)>,
    /// Where the rings of the near ground, as they are kept, are written.
    pub rings: Option<String>,
    pub world: Option<Which>,
    /// As it was named.
    pub world_named: Option<String>,
    /// Where its reports of faults go; none: `logs/`.
    pub logs: Option<String>,
    /// Given orders by files written there, while open (`driven`).
    pub drive: Option<std::path::PathBuf>,
    /// Drawn where no screen is to be had (`--unseen`, `window/screen.rs`): a driven copy alone.
    pub unseen: bool,
    /// Its controllers read all the same (`--pads`): to try what they do.
    pub pads: bool,
    /// Whose copy it is, in its window's title (`--who`): a session that opens one to try things names it, so the owner sees whose it is.
    pub who: Option<String>,
    /// A fault made on purpose, once its world is drawn: `main`, `pool`, `card`.
    pub fault: Option<String>,
    pub crowns: Option<String>,
    pub bare: bool,
    /// His flashlight on from the start (`torch.rs`).
    pub torch: bool,
    pub sunmap: Option<f64>,
    pub suns_timed: bool,
    /// What is asked kept beat by beat in this file as the window closes; or such a file played before a picture is taken.
    pub keep: Option<std::path::PathBuf>,
    pub play: Option<std::path::PathBuf>,
    pub lights: Option<[f64; 2]>,
    pub tour: Option<f64>,
    /// `--level`: so many seconds level over the land, so high, so fast.
    pub level: Option<[f64; 3]>,
    pub pops: Option<(f64, Option<f64>)>,
    pub pops_see: Vec<usize>,
    pub pops_finer: Option<usize>,
    /// The heights (km) the ground's detail is measured from, by its size (`scales.rs`).
    pub scales: Option<Vec<f64>>,
    /// `--views`: the list of the views to take one after another (`views.rs`).
    pub views: Option<String>,
    pub alike: bool,
    /// `--reference`: straight down at so many heights (km), each view as drawn against its reference (`reference.rs`).
    pub reference: Option<Vec<f64>>,
    /// `--again`: its references read from where `--shot` wrote them before.
    pub again: bool,
    pub before_air: bool,
    /// The look from high up as today's game had it, not part 11's (the game's own since 2026-12-21).
    pub old_look: bool,
    /// `--levels`: the far land coloured by its levels from the start (F4).
    pub levels: bool,
    pub from: From,
    pub weigh: Option<String>,
    pub size: Option<[u32; 2]>,
    pub eye: Option<Vec<f32>>,
    /// Where it is kept in `resume.txt`: none, not; true, it starts from there.
    pub resume: Option<bool>,
    /// `--visit`: the player's save neither read nor written, whatever is done there.
    pub visit: bool,
    pub walk: bool,
    /// Flying freely from the start (`--fly`, or a place told by `--from` or `--from-report`): else the window starts on foot.
    pub fly: bool,
    /// The view on foot, of `sim::rig::View::ALL`.
    pub camera: Option<usize>,
    pub open: Option<ui::Shown>,
    /// What it started from, put to work once its world is open.
    pub resumed: Option<crate::resume::Resume>,
    /// The world and the moment told before that was read, which Respawn begins again from (`anew.rs`).
    pub home: Option<(Which, crate::start::From)>,
    /// A spot read off a picture (`--spot`), and a run's second (`--from-run`).
    pub spot: Option<crate::spot::Spot>,
    pub run: Option<String>,
}
/// How the card is spoken to.
#[derive(Clone, Copy, Default)]
pub struct By {
    pub vulkan: bool,
    pub fxc: bool,
    pub text: bool,
    pub unchecked: bool,
    pub rock_anew: bool,
    pub salt: Option<u32>,
    /// So many hundredths of the card's memory and no more.
    pub room: Option<u8>,
    /// As if it had so many GB of its own, whatever it has.
    pub has: Option<f64>,
    /// How much of it is taken at a time, MB.
    pub blocks: Option<u64>,
    /// As if so many of the ways to a card, DirectX 12 then Vulkan, found none.
    pub without: u8,
}

/// A world, as it is named: its seed, then its body if it is not its gate's.
pub fn which(named: &str) -> Option<Which> {
    match named.split_once(',') {
        None => Some(Which::gate(named.parse().ok()?)),
        Some((seed, body)) => Which::named(seed.parse().ok()?, body),
    }
}

/// So many numbers, a comma between them.
fn numbers<const N: usize>(value: &str) -> Option<[f64; N]> {
    value.split(',').map(|v| v.parse().ok()).collect::<Option<Vec<f64>>>()?.try_into().ok()
}

#[cfg(feature = "driven")]
pub use crate::driven::reads;

/// What a window is called: a session's copy by whose it is and what it was opened for (the owner, 2026-12-24: "more contextual to describe what the
/// session running it does"), any other by its program's name; then its figures, if there are any.
pub fn title(program: &str, who: Option<&str>, what: Option<&str>, figures: &str) -> String {
    let name = match (who, what.filter(|w| !w.is_empty())) {
        (Some(w), Some(what)) => format!("{w}: {what}"),
        (Some(w), None) => format!("{program} ({w})"),
        (None, _) => program.to_string(),
    };
    if figures.is_empty() { name } else { format!("{name} | {figures}") }
}

/// `2560x1440`.
fn sized(value: &str) -> Option<[u32; 2]> {
    let (w, h) = value.split_once('x')?;
    Some([w.parse().ok()?, h.parse().ok()?])
}
impl By {
    /// One of its words taken, with what it is told; or not one of them, or told what cannot be.
    fn takes(&mut self, word: &str, value: &str) -> bool {
        match word {
            "--salt" => self.salt = value.parse().ok(),
            "--room" => self.room = value.parse().ok().filter(|p| (1..=100).contains(p)),
            "--card-has" => self.has = value.parse().ok().filter(|gb| *gb > 0.0),
            "--without" => match ["", "directx", "cards"].iter().position(|w| *w == value) {
                Some(n) => self.without = n as u8,
                None => return false,
            },
            "--blocks" => self.blocks = value.parse().ok(),
            _ => return self.takes_a_yes(word),
        }
        !matches!((word, self.salt, self.room, self.has, self.blocks), ("--salt", None, ..) | ("--room", _, None, ..) | ("--card-has", _, _, None, _) | ("--blocks", .., None))
    }
    /// One of those that say but yes.
    fn takes_a_yes(&mut self, word: &str) -> bool {
        *match word {
            "--vulkan" => &mut self.vulkan,
            "--fxc" => &mut self.fxc,
            "--by-text" => &mut self.text,
            "--unchecked" => &mut self.unchecked,
            "--rock-anew" => &mut self.rock_anew,
            // (The game's own since 2026-12-25, the last since 2026-12-28: they say nothing any more.)
            "--new-light" | "--new-suns" | "--new-body" => return true,
            _ => return false,
        } = true;
        true
    }
}

impl Told {
    /// The session whose copy it is, and what it opened it for as its turn at the computer says it (`scripts/turn.mjs`), empty if that is not
    /// said; none: the owner's own.
    pub fn session(&self) -> Option<[String; 2]> {
        self.who.clone().map(|who| [who, std::env::var("STARGATE_FOR").unwrap_or_default()])
    }
    /// Its window's title, with these figures.
    pub fn titled(&self, program: &str, figures: &str) -> String {
        let of = self.session();
        title(program, of.as_ref().map(|o| &*o[0]), of.as_ref().map(|o| &*o[1]), figures)
    }
    /// The same of a driven copy, what it is at (`Driver::doing`) by whose it is: at the end it was cut off, what it is for being long.
    pub fn titled_at(&self, program: &str, doing: &str, figures: &str) -> String {
        let of = self.session();
        let who = format!("{}, {doing}", of.as_ref().map_or(program, |o| &o[0]));
        title(program, Some(&who), of.as_ref().map(|o| &*o[1]), figures)
    }
    pub fn of(args: impl Iterator<Item = String>) -> Result<Told, String> {
        let mut t = Told { view: "1km".into(), ..Told::default() };
        t.from.weather = true;
        for a in args {
            let (name, value) = a.split_once('=').unwrap_or((&a, ""));
            let wrong = || format!("{a}?\n{HELP}");
            match name {
                "--help" => t.help = true,
                name if t.by.takes(name, value) => {}
                "--full" => t.full = true,
                "--free" => t.free = true,
                "--lose" => t.lose = true,
                "--quiet" => t.quiet = true,
                "--load" => t.load = true,
                "--warm" => t.warm = true,
                "--shaders" => t.shaders = Some(value.to_string()).filter(|v| !v.is_empty()).map_or_else(|| Err(wrong()), |v| Ok(Some(v)))?,
                "--shot" => t.shot = Some(value.into()),
                "--weigh" => t.weigh = Some(value.into()),
                "--live" => t.live = Some(which(value).ok_or_else(wrong)?),
                "--world" => (t.world, t.world_named) = (Some(which(value).ok_or_else(wrong)?), Some(value.into())),
                "--walk" | "--fly" => *(if name == "--walk" { &mut t.walk } else { &mut t.fly }) = true,
                "--camera" => t.camera = Some(crate::resume::VIEWS.iter().position(|v| *v == value).ok_or_else(wrong)?),
                "--open" => t.open = Some(crate::resume::shown_of(value).ok_or_else(wrong)?),
                "--resume" => t.resume = Some(value != "new"),
                "--visit" => t.visit = true,
                "--logs" => t.logs = Some(value.into()),
                "--who" => t.who = Some(value.into()),
                "--drive" if cfg!(feature = "driven") && !value.is_empty() => t.drive = Some(value.into()),
                "--rings" => t.rings = Some(value.into()),
                "--edges" => t.edges = Some([("off", Edges::Off), ("simple", Edges::Simple), ("frames", Edges::Frames)].into_iter().find(|e| e.0 == value).ok_or_else(wrong)?.1),
                "--quality" => t.quality = Some(Level::ALL.into_iter().find(|l| l.name().eq_ignore_ascii_case(value)).ok_or_else(wrong)?),
                "--creepers" => t.creepers = Some(crate::creepers::told(value).ok_or_else(wrong)?),
                "--glow" | "--squeeze" => *(if name == "--glow" { &mut t.glow } else { &mut t.squeeze }) = Some(value.parse().ok().filter(|v| (0.0..=10.0).contains(v)).ok_or_else(wrong)?),
                "--fault" => t.fault = Some(value.into()),
                "--from-report" => {
                    let was = crate::reports::read(value)?;
                    (t.world, t.world_named) = (Some(which(&was.world).ok_or_else(wrong)?), Some(was.world));
                    (t.from.at, t.from.now) = (Some(was.eye), Some(was.now));
                    t.fly = true;
                    if let Some([x, y, z, facing]) = was.gate {
                        t.from.gate = Stand::At([x, y, z], facing);
                    }
                }
                "--spot" => {
                    let s = crate::spot::Spot::read(value)?;
                    (t.world, t.world_named) = (Some(s.which), Some(crate::resume::named(s.which)));
                    (t.from.on, t.from.place) = (Some(s.on), [0.0, 0.0, s.high, 0.0, -s.up]);
                    (t.from.kept, t.from.pace, t.walk, t.fly) = (Some(s.time * 1000.0), Some(1.0), s.walks, !s.walks);
                    t.spot = Some(s);
                }
                "--from-run" => t.run = Some(value.into()),
                "--gate" => {
                    let [x, y, z, facing] = numbers(value).ok_or_else(wrong)?;
                    t.from.gate = Stand::At([x, y, z], facing);
                }
                "--crowns" => t.crowns = Some(value.into()),
                "--tour" => t.tour = Some(value.parse().map_err(|_| wrong())?),
                "--level" => t.level = Some(numbers(value).ok_or_else(wrong)?),
                "--pops-finer" => t.pops_finer = Some(value.parse().map_err(|_| wrong())?),
                "--scales" => t.scales = Some(value.split(',').map(str::parse).collect::<Result<_, _>>().map_err(|_| wrong())?),
                "--reference" => t.reference = Some(value.split(',').map(str::parse).collect::<Result<_, _>>().map_err(|_| wrong())?),
                "--views" | "--tries" => *(if name == "--views" { &mut t.views } else { &mut t.tries }) = Some(value.into()),
                "--alike" | "--again" => *(if name == "--alike" { &mut t.alike } else { &mut t.again }) = true,
                "--before-air" => t.before_air = true,
                "--no-weather" => t.from.weather = false,
                "--pops-see" => t.pops_see = value.split(',').map(str::parse).collect::<Result<_, _>>().map_err(|_| wrong())?,
                "--pops" => {
                    let (s, high) = value.split_once(',').map_or((value, None), |(s, h)| (s, Some(h)));
                    t.pops = Some((s.parse().map_err(|_| wrong())?, high.map(str::parse).transpose().map_err(|_| wrong())?));
                }
                "--sunmap" => t.sunmap = Some(value.parse().map_err(|_| wrong())?),
                "--keep" => t.keep = Some(value.into()),
                "--play" => t.play = Some(value.into()),
                "--lights" => t.lights = Some(numbers(value).ok_or_else(wrong)?),
                "--clear" => t.from.clear = true,
                "--levels" | "--bare" => *(if name == "--levels" { &mut t.levels } else { &mut t.bare }) = true,
                "--torch" | "--suns-timed" => *(if name == "--torch" { &mut t.torch } else { &mut t.suns_timed }) = true,
                "--pads" | "--unseen" => *(if name == "--pads" { &mut t.pads } else { &mut t.unseen }) = true,
                "--old-look" => (t.old_look, t.from.today_s_land) = (true, true),
                "--dialled" => t.from.dialled = Some(value.parse().map_err(|_| wrong())?),
                "--hour" => t.from.hour = Some(value.parse().map_err(|_| wrong())?),
                "--now" => t.from.now = Some(value.parse().map_err(|_| wrong())?),
                "--pace" => t.from.pace = Some(value.parse().map_err(|_| wrong())?),
                "--wide" => t.from.wide = Some(value.parse().map_err(|_| wrong())?),
                "--from" => (t.from.place, t.fly) = (numbers(value).ok_or_else(wrong)?, true),
                "--at" => (t.from.on, t.fly) = (Some(numbers(value).ok_or_else(wrong)?), true),
                "--time" => t.time = Some(value.parse().map_err(|_| wrong())?),
                "--drawn" => t.drawn = Some(sized(value).map(|s| s[0].saturating_mul(s[1])).ok_or_else(wrong)?),
                "--size" => t.size = Some(sized(value).ok_or_else(wrong)?),
                "--eye" => t.eye = Some(value.split(',').map(str::parse).collect::<Result<_, _>>().map_err(|_| wrong())?),
                view if !view.starts_with("--") => t.view = view.into(),
                _ => return Err(wrong()),
            }
        }
        // (Driven: silent, and where it is is no one's to resume.)
        Ok(if t.drive.is_some() { Told { quiet: true, resume: None, ..t } } else { Told { unseen: false, ..t } })
    }

    pub fn window(&self) -> bool {
        !self.warm && self.shaders.is_none() && self.shot.is_none() && self.time.is_none() && self.tour.is_none() && self.level.is_none() && self.pops.is_none() && self.pops_finer.is_none() && self.scales.is_none() && self.reference.is_none() && self.views.is_none() && self.weigh.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_s_window_says_what_it_was_opened_for() {
        let of = |who, what| title("Stargate Galaxy", who, what, "moon: 10 frames a second");
        assert_eq!(of(Some("UI - Jumper HUD"), Some("The jumper from outside")), "UI - Jumper HUD: The jumper from outside | moon: 10 frames a second");
        assert_eq!(of(Some("UI - Jumper HUD"), Some("")), "Stargate Galaxy (UI - Jumper HUD) | moon: 10 frames a second");
        assert_eq!(of(None, Some("The sea")), "Stargate Galaxy | moon: 10 frames a second", "the owner's own");
        assert_eq!(title("Ascended Editor", Some("A trial"), None, ""), "Ascended Editor (A trial)");
        let driven = Told { who: Some("A trial".into()), ..Told::default() }.titled_at("Stargate Galaxy", "wait settled (3 of 9, 0:12)", "3000");
        assert!(driven.contains("A trial, wait settled (3 of 9, 0:12)") && driven.ends_with(" | 3000"), "before what it was opened for: {driven}");
    }
    #[test]
    fn what_is_not_known_is_refused() {
        let of = |a: &str| Told::of(a.split(' ').map(String::from));
        assert!(of("--world=3000 --load").is_ok_and(|t| t.window()) && of("--world=3000 --warm").is_ok_and(|t| !t.window()));
        assert!(of("--shaders=out").is_ok_and(|t| !t.window() && t.shaders.as_deref() == Some("out")) && of("--shaders").is_err());
        assert!(of("moon --vulkan --size=1280x720").is_ok_and(|t| t.view == "moon" && t.by.vulkan && t.size == Some([1280, 720]) && t.window()));
        assert!(of("--vulcan").is_err() && of("--size=12").is_err() && of("--time=").is_err());
        assert!(of("--world=3000 --suns-timed").is_ok_and(|t| t.suns_timed && t.window()));
        assert!(of("--drive").is_err());
        assert!(of("--world=3000 --new-light").is_ok_and(|t| t.window()) && of("--world=3000 --old-light").is_err());
        assert!(of("--world=3000 --glow=0").is_ok_and(|t| t.glow == Some(0.0)) && of("--world=3000 --glow=-1").is_err() && of("--world=3000 --glow=x").is_err());
        assert!(of("--world=3000 --quality=ultra").is_ok_and(|t| t.quality == Some(Level::Ultra)) && of("--world=3000 --quality=best").is_err());
        assert!(of("--world=3000 --new-suns").is_ok_and(|t| t.window()));
        assert!(of("--world=3000").is_ok_and(|t| t.from.weather) && of("--world=3000 --no-weather").is_ok_and(|t| !t.from.weather));
    }
    /// The game's and the editor's, whose options are read here too (the owner, 2026-12-23: "Sound should be disabled in a driven copy").
    #[test]
    fn a_driven_copy_is_silent_and_resumes_nothing() {
        let of = |a: &str| Told::of(a.split(' ').map(String::from)).expect("its options");
        assert!(["--drive=out", "--drive=out --resume", "--resume --world=3000 --drive=out"].iter().all(|a| of(a).window() && of(a).quiet && of(a).resume.is_none()));
        assert!(!of("--world=3000").quiet, "the game played is heard");
        assert!(of("--drive=out --unseen").unseen && !of("--unseen --world=3000").unseen, "only who gives it orders can do without its screen");
    }
    /// The flights that tell pops over a place told by `--at` (shot.rs flies them over it): its latitude and longitude kept, no window.
    #[test]
    fn the_pops_are_flown_over_a_place() {
        let of = |a: &str| Told::of(a.split(' ').map(String::from));
        assert!(of("--world=3000 --at=-45.952,-43.094 --pops=30").is_ok_and(|t| t.pops == Some((30.0, None)) && t.from.on == Some([-45.952, -43.094]) && !t.window()));
        assert!(of("--world=3000 --pops-finer=31 --at=-75,10").is_ok_and(|t| t.pops_finer == Some(31) && t.from.on == Some([-75.0, 10.0]) && !t.window()));
        assert!(of("--pops=30 --at=-75").is_err());
        assert!(of("--world=3000 --scales=150,400 --at=-75,10").is_ok_and(|t| t.scales == Some(vec![150.0, 400.0]) && !t.window()));
        assert!(of("--world=3000 --views=out/list.txt --shot=out/v").is_ok_and(|t| t.views.is_some() && !t.window() && !t.alike));
        assert!(of("--world=3000 --views=out/list.txt --alike --shot=out/v").is_ok_and(|t| t.alike));
        assert!(of("--world=3000 --reference=250,1100 --at=0.71,41.05").is_ok_and(|t| t.reference == Some(vec![250.0, 1100.0]) && !t.window()));
    }
}
