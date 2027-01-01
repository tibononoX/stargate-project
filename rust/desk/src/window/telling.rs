//! What a window tells as it runs: its title, the run's log and its marks, where it is kept for the next start.
use std::time::Duration;

use web_time::Instant;
use winit::event_loop::EventLoop;

use super::{App, Opened, Running};
use crate::flown::Flown;
use draw::scene::Scene;

/// With so little of the card's memory left to the game, fewer worlds are made ahead: one takes some 400 MB.
const TIGHT: u64 = 700 << 20;
/// How often the title is told anew.
const TELL: Duration = Duration::from_millis(500);

/// A page's events are the browser's: the loop is handed to it, and this returns at once.
#[cfg(target_arch = "wasm32")]
pub(super) fn run(events: EventLoop<()>, app: App) -> Result<(), String> {
    winit::platform::web::EventLoopExtWebSys::spawn_app(events, app);
    Ok(())
}
/// Played till it is closed; then all that is the player's is written, and nothing else is waited for. Not the jobs in hand: a shader left for later may be 20 s from its end, and the
/// window stood there all that time, answering nothing (what they write is there whole or not at all). Nor the card: its driver goes over the shaders again on two threads of its own, and
/// let go of the card only once done, 15 s and more, the next start told that the game is open already (ticket 256). They end with the program.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn run(events: EventLoop<()>, mut app: App) -> Result<(), String> {
    events.run_app(&mut app).map_err(|e| e.to_string())?;
    std::mem::forget(app.o.clone());
    if let Some(mut r) = app.running.take() {
        println!("{}", r.title);
        r.window.set_visible(false);
        r.leaves();
        std::mem::forget(r);
    }
    app.failed.take().map_or(Ok(()), Err)
}
/// What a key prints: a page has no terminal, its console alone.
pub(super) fn says(text: &str) {
    #[cfg(target_arch = "wasm32")]
    crate::web::logged(text);
    #[cfg(not(target_arch = "wasm32"))]
    println!("{text}");
}

impl Running {
    /// Every half second: the title, the black box, the run's log, the panel's figures; a mark asked for, at once.
    pub(super) fn tell(&mut self, o: &Opened) {
        let view = &o.told.view;
        let since = self.told.elapsed();
        if std::mem::take(&mut self.marks) {
            self.logged(o, true);
        }
        if since < TELL {
            return;
        }
        let land: f64 = self.screen.times.iter().flat_map(|t| &t.last).filter(|(n, _)| *n != "sky").map(|(_, ms)| ms).sum();
        let high = self.flown.as_ref().map_or_else(|| f64::from(self.scene.as_ref().map_or(0.0, Scene::height) + self.fly.eye.at[1]), Flown::high);
        let goes = if self.flown.is_some() { "of its height a second" } else { "m/s" };
        // (An eye put far off by `--at` is not yet over its own ground till that is read: no height said, so that whoever waits for it to stand
        // there is not told the height asked.)
        let height = if self.flown.as_ref().is_some_and(|f| f.landing.is_some()) {
            "its ground not read yet, so far".into()
        } else if high < 1000.0 {
            format!("{high:.1} m")
        } else {
            format!("{:.1} km", high / 1000.0)
        };
        let (c, frames) = (&self.screen.config, f64::from(self.frames) / since.as_secs_f64());
        let beside = self.flown.as_ref().and_then(Flown::beside_took).map_or_else(String::new, |ms| format!(", the world beside {ms:.1} ms"));
        let took = if crate::bench::counts() { format!("{frames:.0} frames a second, the land {land:.1} ms{beside}, ") } else { String::new() };
        let figures = format!("{view}: {took}{} x {}, {}, {height} up, {:.2} {goes}", c.width, c.height, self.screen.card.name, self.fly.speed);
        self.title = o.told.titled("Stargate Galaxy", &figures);
        #[cfg(feature = "driven")]
        if let Some(d) = &self.driven {
            self.title = o.told.titled_at("Stargate Galaxy", &d.doing(), &figures);
        }
        o.reports.black.say(format_args!("{took}{height} up{}", if self.flown.as_ref().is_some_and(|f| f.walks) { ", on foot" } else { "" }));
        self.window.set_title(&self.title);
        #[cfg(target_arch = "wasm32")]
        crate::web::titled(&self.title);
        if let Some(s) = &self.scene {
            self.telemetry.sized(s.size(), s.drawn_size());
        }
        let mut flown = self.flown.as_mut();
        self.telemetry.told(self.screen.times.as_ref().map(|t| &t.all[..]), &self.profiler, || crate::telemetry::Place {
            world: flown.as_ref().map_or_else(|| view.clone(), |f| f.over.place().mapped.facts.seed.to_string()),
            high,
            foot: flown.as_ref().is_some_and(|f| f.on_the_land()),
            land: flown.as_mut().map_or_else(Default::default, |f| f.land_made.told()),
        });
        if self.screened.ui.dev.0 {
            let s = &self.screen;
            self.screened.watch.frames_told((&s.card.name, [s.config.width, s.config.height]), s.times.as_ref().map(|t| &t.all[..]), (frames, self.longest.0));
        }
        self.longest.0 = Duration::ZERO;
        self.kept(o, false);
        self.logged(o, false);
        self.watched();
        if self.telemetry.left() < TIGHT {
            self.flown.iter_mut().for_each(Flown::thrifty);
        }
        self.fails(o);
        self.told = Instant::now();
        self.frames = 0;
    }

    /// All that is written beside the frames is on the disk, and what was said is printed.
    #[cfg(not(target_arch = "wasm32"))]
    fn leaves(&mut self) {
        if let Some(f) = &mut self.flown {
            f.tracks.ends();
            f.fleet.ends();
        }
        self.telemetry.closes();
        self.aside.ends();
    }
    /// `--resume`: where it is written, if it is time (`now`: it closes).
    pub(super) fn kept(&mut self, o: &Opened, now: bool) {
        if let (Some(k), Some(f)) = (&mut self.keeper, &self.flown) {
            if f.loading().is_none() {
                o.reports.plays(self.playing.get_or_insert_with(Instant::now).elapsed().as_secs_f64());
            }
            k.beat(f, &mut self.screened, &o.told, now);
        }
    }

    /// What the run's log is told of how things stand, and of what failed.
    fn watched(&mut self) {
        use crate::telemetry::did::{Looks, Seen};
        let t = &mut self.telemetry;
        t.faults();
        t.set(&self.screened.ui.settings, (self.pads.list.len(), || self.pads.models()));
        let Some(f) = &self.flown else { return };
        let looks = match () {
            () if self.window.is_minimized() == Some(true) => Looks::Away,
            () if !self.window.has_focus() => Looks::Elsewhere,
            () => Looks::Here,
        };
        let (loading, making) = (f.loading().is_some(), self.scene.as_ref().map_or(0, |s| s.programs.making()));
        t.watched(f, loading, || {
            let mut seen = Seen { open: self.screened.ui.shown(), looks, heard: self.heard.as_ref().map(|h| (h.played(), h.through())), shaders: making, ..Seen::of(f) };
            seen.unkept[0] = self.screened.unkept;
            seen
        });
    }

    /// `--fault`: one made on purpose once its world is there, to try what a run leaves of it (`main`; `pool`, a job's; `card`, lost again and again).
    fn fails(&mut self, o: &Opened) {
        if o.told.fault.is_none() || self.flown.as_ref().is_none_or(|f| f.loading().is_some()) {
            return;
        }
        match o.told.fault.as_deref() {
            Some("main") => panic!("a fault made on purpose"),
            Some("pool") if self.failing.is_none() => self.failing = Some(o.pool.ask(base::jobs::Need::Ahead, |_| panic!("a fault made on purpose, in a job"))),
            Some("card") => self.screen.card.lose(),
            _ => {}
        }
    }

    /// Where it is kept in the run's log too: `--from-run` starts there. In a development build twice a second, and with a mark of the player's (`mark`), told
    /// in the panel; a player's own every ten seconds, dev mode on or not: it goes with the run, as they were told.
    fn logged(&mut self, o: &Opened, mark: bool) {
        let Some(f) = self.flown.as_ref().filter(|f| f.loading().is_none()) else { return };
        if !super::dev() && !self.telemetry.placed_long_ago() {
            return;
        }
        let here = crate::resume::Resume::logged(f, &self.screened, &o.told);
        let mark = mark.then(|| (self.screened.watch.marked(), crate::spot::Spot::of(f).told().join(" ")));
        if let Some((n, spot)) = &mark {
            says(&format!("mark {n}: {spot}"));
        }
        self.telemetry.here(&here, mark);
    }
}
