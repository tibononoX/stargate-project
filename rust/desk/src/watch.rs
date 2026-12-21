use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use web_time::Instant;

use base::jobs::{Asked, Need, Pool, State};
use draw::bound::made;
use draw::given::Given;
use draw::programs::Texts;
use draw::scene::Scene;
use make::programs::Programs;

use crate::card::Card;
use crate::files::{Folder, newest};

/// How often the folders are looked at.
const LOOK: Duration = Duration::from_millis(50);

/// The shaders, their tables and the view's numbers, taken in again as their files change.
pub struct Watch {
    shaders: [PathBuf; 2],
    view: PathBuf,
    looked: Instant,
    seen: [Option<SystemTime>; 2],
    reading: Option<Asked<Result<Programs, String>>>,
    given: Option<Asked<Result<Given, String>>>,
    /// As last read: which module and line is wrong is looked for in it.
    last: Option<Programs>,
    tables: Vec<u8>,
    /// When what was asked for was saved: told once it is drawn with.
    since: Option<SystemTime>,
}

impl Watch {
    pub fn new(root: &std::path::Path, view: PathBuf) -> Watch {
        let shaders = [root.join("draw/shaders"), root.join("world/rules")];
        let mut w = Watch { shaders, view, looked: Instant::now(), seen: [None; 2], reading: None, given: None, last: None, tables: made::TABLES.to_vec(), since: None };
        w.seen = w.changed();
        w
    }
    fn changed(&self) -> [Option<SystemTime>; 2] {
        [self.shaders.iter().filter_map(|d| newest(d)).max(), newest(&self.view)]
    }

    pub fn look(&mut self, card: &Card, pool: &Pool, scene: &mut Scene) {
        if self.looked.elapsed() > LOOK {
            self.looked = Instant::now();
            let [shaders, view] = self.changed();
            if shaders != self.seen[0] {
                let [a, b] = self.shaders.clone();
                self.reading = Some(pool.ask(Need::UnderTheFeet, move |_| Programs::read(&a, &b)));
            }
            if view != self.seen[1] {
                let view = Folder(self.view.clone());
                self.given = Some(pool.ask(Need::Ahead, move |_| Given::read(&view)));
            }
            self.seen = [shaders, view];
        }
        match self.reading.as_mut().map(Asked::take) {
            None | Some(State::Waiting) => {}
            Some(State::Failed) => self.reading = None,
            Some(State::Done(read)) => {
                self.reading = None;
                let taken = read.and_then(|p| {
                    let taken = self.take(card, pool, scene, &p);
                    self.last = Some(p);
                    taken
                });
                told(taken);
            }
        }
        match self.given.as_mut().map(Asked::take) {
            None | Some(State::Waiting) => {}
            Some(State::Failed) => self.given = None,
            Some(State::Done(g)) => {
                self.given = None;
                told(g.and_then(|g| scene.give(&card.device, &card.queue, g)));
                println!("the view's numbers taken in again");
            }
        }
        let (done, wrong) = scene.programs.take();
        for (name, e) in wrong {
            let where_ = self.last.as_ref().and_then(|p| p.get(name)?.checked().err());
            told(Err(where_.unwrap_or(e)));
        }
        if let Some(since) = self.since {
            for name in done {
                println!("{name} made again, {:.2} s after it was saved", since.elapsed().unwrap_or_default().as_secs_f64());
            }
            self.since = scene.programs.waiting().then_some(since);
        }
    }

    fn take(&mut self, card: &Card, pool: &Pool, scene: &mut Scene, p: &Programs) -> Result<(), String> {
        if make::bound::sum(&make::bound::shared(p)?) != made::SUM || p.library.tables.bytes.len() != self.tables.len() {
            return Err("what the shaders bind has changed, or a table's length: the program is to be built again".into());
        }
        if p.library.tables.bytes != self.tables {
            self.tables.clone_from(&p.library.tables.bytes);
            scene.tables(&card.queue, &self.tables);
            println!("the tables taken in again, {:.2} s after they were saved", self.seen[0].and_then(|t| t.elapsed().ok()).unwrap_or_default().as_secs_f64());
        }
        let texts = |name: &str| {
            let of = p.get(name)?;
            let text = |j: &Option<make::join::Joined>| j.as_ref().map(|j| Arc::from(j.text.as_str()));
            Some(Texts { corners: text(&of.corners), pixels: text(&of.pixels), run: text(&of.run) })
        };
        if scene.programs.ask(&card.device, pool, &scene.trust, Some(&texts)) > 0 {
            self.since = self.seen[0];
        }
        Ok(())
    }
}

fn told(what: Result<(), String>) {
    if let Err(e) = what {
        eprintln!("{e}\n(drawn as before)");
    }
}
