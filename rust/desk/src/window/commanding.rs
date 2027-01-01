//! What is typed in the game's console done (`commands`; docs/rust-plan/36-the-console.md), a frame at a time; and the developer's panel turned on and off by it.
use std::task::Poll;

use super::{Opened, Running};
use crate::commands::{self, Command, Doer};

/// The command in hand.
#[derive(Default)]
pub(super) struct Commanding {
    /// A line given, not read yet.
    pub typed: Option<String>,
    hand: Option<(String, Command)>,
    first: bool,
    doer: Doer,
    /// A line that is no command, of a build whose console takes the driving tool's orders too.
    #[cfg(feature = "driven")]
    pub order: Option<String>,
    #[cfg(feature = "driven")]
    pub typing: Option<super::driven::Typing>,
}

impl Running {
    /// What was asked of the console, and what may be typed in it next.
    pub(super) fn commanded(&mut self, o: &Opened) {
        if let (Some(line), Some(f)) = (self.screened.ui.console.wants().map(String::from), &mut self.flown) {
            f.freed_told();
            let (fits, whole) = commands::fits(f, &line);
            self.screened.ui.console.told(fits, whole);
        }
        if let Some(line) = self.commanding.typed.take() {
            self.reads(line);
        }
        let Some((line, command)) = self.commanding.hand.take() else { return };
        let went = match (&command, &mut self.flown) {
            (Command::Dev(on), _) => Poll::Ready(Ok(self.dev_turned(*on, o))),
            (_, Some(f)) => self.commanding.doer.does(f, &o.pool, &command, self.commanding.first).unwrap_or(Poll::Pending),
            (_, None) => Poll::Ready(Err("no world is there yet".into())),
        };
        self.commanding.first = false;
        match went {
            Poll::Ready(went) => self.screened.ui.console.answered(&line, went),
            Poll::Pending => self.commanding.hand = Some((line, command)),
        }
    }
    /// A line given, in the place of the one still in hand.
    fn reads(&mut self, line: String) {
        match commands::line(&line) {
            Ok(None) => {}
            Ok(Some(command)) => {
                // (By its name alone, in a run's log: never what was typed.)
                self.telemetry.said(&format!("the console was used: {}", line.split_whitespace().next().unwrap_or_default().to_lowercase()));
                (self.commanding.hand, self.commanding.first) = (Some((line, command)), true);
            }
            #[cfg(feature = "driven")]
            Err(why) if why.contains("no command") => self.commanding.order = Some(line),
            Err(why) => self.screened.ui.console.answered(&line, Err(why)),
        }
    }

    /// The developer's panel and its keys on, or off: kept with the settings.
    pub(super) fn dev_turned(&mut self, on: bool, o: &Opened) -> String {
        self.screened.ui.dev = (on, on);
        self.screened.dev_kept(on);
        self.dev_watched(&o.root);
        if on { "F3 shuts its panel and opens it again".into() } else { String::new() }
    }
    /// What that panel tells of the run and of the build, once it may be opened.
    pub(super) fn dev_watched(&mut self, root: &std::path::Path) {
        if self.screened.ui.dev.1 && self.screened.watch.run.is_none() {
            (self.screened.watch.run, self.screened.watch.build) = (Some(self.telemetry.run()), crate::built::Built::found(root));
        }
    }
}
