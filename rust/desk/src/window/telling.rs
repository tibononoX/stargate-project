//! What a window tells as it runs: its title, the run's log and its marks, where it is kept for the next start.
use std::time::Duration;

use web_time::Instant;

use super::{Opened, Running};
use crate::flown::Flown;
use draw::scene::Scene;

/// How often the title is told anew.
const TELL: Duration = Duration::from_millis(500);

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
        let flown = self.flown.as_ref();
        self.telemetry.told(self.screen.times.as_ref().map(|t| &t.last[..]), &self.profiler, || crate::telemetry::Place {
            world: flown.map_or_else(|| view.clone(), |f| f.over.place().mapped.facts.seed.to_string()),
            high,
            foot: flown.is_some_and(Flown::on_the_land),
        });
        if self.screened.ui.dev.0 {
            let s = &self.screen;
            self.screened.watch.frames_told((&s.card.name, [s.config.width, s.config.height]), s.times.as_ref().map(|t| &t.last[..]), (frames, self.longest.0));
        }
        self.longest.0 = Duration::ZERO;
        self.kept(o, false);
        self.logged(o, false);
        self.told = Instant::now();
        self.frames = 0;
    }

    /// `--resume`: where it is written, if it is time (`now`: it closes).
    pub(super) fn kept(&mut self, o: &Opened, now: bool) {
        if let (Some(k), Some(f)) = (&mut self.keeper, &self.flown) {
            k.beat(f, &mut self.screened, &o.told, now);
        }
    }

    /// Where it is kept in the run's log too, in a development build: `--from-run` starts there. With a mark of the player's (`mark`), told in the panel.
    fn logged(&mut self, o: &Opened, mark: bool) {
        let Some(f) = self.flown.as_ref().filter(|f| self.screened.ui.dev.1 && f.loading().is_none()) else { return };
        let here = crate::resume::Resume::logged(f, &self.screened, &o.told);
        let mark = mark.then(|| (self.screened.watch.marked(), crate::spot::Spot::of(f).told().join(" ")));
        if let Some((n, spot)) = &mark {
            says(&format!("mark {n}: {spot}"));
        }
        self.telemetry.here(&here, mark);
    }
}
