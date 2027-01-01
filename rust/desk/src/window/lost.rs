//! A lost card met: another had, all made again on it, the eye where it was. One that runs out of memory is taken as lost too (`Card::met`), and what
//! is made again is less: fewer worlds ahead (`Flown::thrifty`).
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::time::Duration;

use base::profile::Lane;
use web_time::Instant;

use super::{Opened, Running, Screen};
use crate::flown::Flown;
use crate::open;
use crate::screened::Wishes;

/// A card lost twice within it is not asked for a third time; one that ran short, not more than `TRIES` times with no more between them.
const SOON: Duration = Duration::from_secs(5);
const TRIES: u32 = 3;
/// What the player reads when all of it was tried.
pub(crate) const NONE_LEFT: &str = "The graphics card has no memory left for the game. Close what else uses it, or play in a smaller window.";

/// The cards lost: when the last was, how many since one was kept.
#[derive(Default)]
pub(super) struct Again {
    last: Option<Instant>,
    tries: u32,
    /// How large the picture was and how much of it was drawn, kept apart from the scene: that is let go of before another is made, which may fail too.
    seen: Option<([u32; 2], draw::glow::Much)>,
}
impl Again {
    pub fn once(&self) -> bool {
        self.last.is_some()
    }
    /// One lost now, for want of memory or not: whether another is asked for.
    fn one_more(&mut self, short: bool, now: Instant) -> bool {
        let soon = self.last.is_some_and(|t| now.saturating_duration_since(t) < SOON);
        self.tries = if soon { self.tries + 1 } else { 1 };
        self.last = Some(now);
        self.tries <= if short { TRIES } else { 1 }
    }
}

impl Running {
    /// A frame's beat. What goes wrong in one whose card is lost meanwhile went wrong for that: the next makes all of it again.
    pub(super) fn goes_on(&mut self, o: &Opened) -> Result<Wishes, String> {
        let done = catch_unwind(AssertUnwindSafe(|| self.beat(o)));
        let (lost, short) = (self.screen.card.lost(), self.screen.card.short());
        match done {
            Ok(Err(_)) if short && self.again.tries <= TRIES => Ok(Wishes::default()),
            Err(_) if lost && self.again.tries <= TRIES => Ok(Wishes::default()),
            Ok(done) => done,
            Err(_) if short => Err(NONE_LEFT.into()),
            Err(why) => resume_unwind(why),
        }
    }

    pub(super) fn again(&mut self, o: &Opened) -> Result<(), String> {
        let _open = self.profiler.span(Lane::Frame, &"another card");
        let none = "no card could be had again";
        self.again.seen = self.scene.as_ref().map(|s| (s.size(), s.much())).or(self.again.seen);
        let (seen, much) = self.again.seen.ok_or(none)?;
        let (from, short, words) = (Instant::now(), self.screen.card.short(), self.screen.card.words().to_string());
        if short {
            // (Its own words, for a report: it may be out of something else than memory; and what was held then, of how much.)
            let card = &self.screen.card;
            let words = format!("the card had no room: {words}; {}", crate::memory::in_words(&card.name));
            o.reports.black.say(format_args!("{words}"));
            self.telemetry.said(&words);
            println!("{words}\n{}", crate::memory::by_name(&card.device, 24).unwrap_or_default());
        }
        if !self.again.one_more(short, from) {
            return Err(if short { NONE_LEFT.into() } else { "the card is lost again as soon as it is had".into() });
        }
        self.screen.card.queue.shut();
        // (A world's is let go of first, so that the two are never held at once.)
        if self.flown.is_some() {
            self.scene = None;
        }
        if short {
            self.screen.card.empties();
        }
        self.flown.iter_mut().filter(|_| short).for_each(Flown::thrifty);
        self.screen.let_go();
        self.screen = Screen::new(&o.told, &self.window, None)?;
        let card = &self.screen.card;
        o.reports.card(card);
        card.met();
        let (format, trust) = (self.screen.config.format, open::trust(card, o.told.by, &crate::files::cache(&o.root)));
        self.scene = Some(match &mut self.flown {
            Some(f) => {
                let mut next = f.again(card, &o.pool, (seen, format), trust)?;
                next.much_as(much);
                next
            }
            None => self.scene.take().ok_or(none)?.again(&card.device, &card.queue, &o.pool, (format, trust))?,
        });
        self.screened.lost();
        self.screened.mapping.ask(&self.screen.card, &o.pool, format);
        self.grounds.afar.lost();
        self.scene.iter_mut().for_each(|s| o.reports.watch(s));
        let why = if short { "the card had no memory left" } else { "the card was lost" };
        let told = format!("{why}; another in {:.2} s", from.elapsed().as_secs_f64());
        o.reports.black.say(format_args!("{told}"));
        self.telemetry.said(&told);
        self.screened.watch.said(why);
        println!("{why}; another, and all that was on it, in {:.2} s: the picture is back once its programs are", from.elapsed().as_secs_f64());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One lost by itself is had again once; one that runs short, three times in a row; long after the last, as the first time.
    #[test]
    fn a_card_is_asked_for_again_so_many_times() {
        let now = Instant::now();
        let at = |s: u64| now + Duration::from_secs(s);
        let mut a = Again::default();
        assert!(!a.once() && a.one_more(false, at(0)) && a.once());
        assert!(!a.one_more(false, at(1)) && a.one_more(false, at(20)));
        let mut a = Again::default();
        assert_eq!([0, 1, 2, 3].map(|s| a.one_more(true, at(s))), [true, true, true, false]);
        assert!(a.one_more(true, at(60)));
    }
}
