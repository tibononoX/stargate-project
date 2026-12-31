//! The controllers read on a thread of their own. What a device costs to ask is its driver's: 0.1 ms on Windows, 3 to 20 under Proton while a stick moves
//! (ticket 296), all of it the frame's as long as the window's thread asked. Now a frame asks for them as they stand this moment and waits half a
//! millisecond at the most for the answer; one that is late, it has them as they last stood, and what was pressed is kept till a frame takes it.
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use web_time::Instant;

use super::{Held, Met};

/// So long at the most a frame waits for them. A reading longer than that is not waited for the next time.
const WAITS: Duration = Duration::from_micros(500);
/// Read again after so long with no frame that asks (Windows may make it some ms more), for one whose answer comes late.
const EACH: Duration = Duration::from_millis(4);
/// With no frame that asks for so long, not read till one does.
const RESTS: Duration = Duration::from_secs(1);

/// What reads them.
pub trait Reads {
    /// As they stand now: whether more of what they did is left to be heard.
    fn read(&mut self) -> bool;
    /// What was read put there: the list as it is, what was pressed after what no frame has taken yet.
    fn tells(&mut self, told: &mut Told);
}
/// What was read, for the window's thread.
#[derive(Default)]
pub struct Told {
    pub list: Vec<Held>,
    pub pressed: Vec<(Option<String>, usize)>,
    pub met: Vec<(String, Met)>,
    pub models: Vec<String>,
    /// How many times a frame asked; how long the last reading took; whether it is over.
    asked: u64,
    took: Duration,
    ends: bool,
}
#[derive(Default)]
struct Shared {
    told: Mutex<Told>,
    asks: Condvar,
    /// The last asking whose reading, begun after it, is told.
    answered: AtomicU64,
}
impl Shared {
    fn told(&self) -> MutexGuard<'_, Told> {
        self.told.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub struct Aside {
    shared: Arc<Shared>,
    /// None where no thread could be had: no device then.
    hand: Option<JoinHandle<()>>,
}
impl Aside {
    /// `reads` is made there too: the devices are found by who reads them.
    pub fn new<R: Reads>(reads: impl FnOnce() -> R + Send + 'static) -> Aside {
        let shared = Arc::new(Shared::default());
        let own = shared.clone();
        let hand = std::thread::Builder::new().name("the controllers".into()).spawn(move || goes_on(reads(), &own)).ok();
        Aside { shared, hand }
    }
    pub fn models(&self) -> Vec<String> {
        self.shared.told().models.clone()
    }
    /// The devices as they stand now, into `list`; what was pressed since the last time, after what is there.
    pub fn take(&self, list: &mut Vec<Held>, pressed: &mut Vec<(Option<String>, usize)>, met: &mut Vec<(String, Met, Instant)>) {
        // (Its thread gone, by a fault of a driver's: no stick is held for ever as it last stood.)
        if self.hand.as_ref().is_none_or(JoinHandle::is_finished) {
            return list.clear();
        }
        let (now, waits) = {
            let mut t = self.shared.told();
            t.asked += 1;
            (t.asked, t.took <= WAITS)
        };
        self.shared.asks.notify_one();
        // (Looked at, not slept for: Windows wakes a sleeper up to 15 ms late.)
        let from = Instant::now();
        while waits && self.shared.answered.load(Ordering::Acquire) < now && from.elapsed() < WAITS {
            std::hint::spin_loop();
        }
        let mut t = self.shared.told();
        list.truncate(t.list.len());
        list.resize_with(t.list.len(), Held::default);
        list.iter_mut().zip(&t.list).for_each(|(to, h)| to.stands(h));
        pressed.append(&mut t.pressed);
        met.extend(t.met.drain(..).map(|(id, m)| (id, m, Instant::now())));
    }
}
impl Drop for Aside {
    fn drop(&mut self) {
        self.shared.told().ends = true;
        self.shared.asks.notify_one();
        if let Some(h) = self.hand.take() {
            let _ = h.join();
        }
    }
}

fn goes_on(mut reads: impl Reads, shared: &Shared) {
    let (mut last, mut since) = (0, Instant::now());
    loop {
        let asked = {
            let t = shared.told();
            if t.ends {
                return;
            }
            t.asked
        };
        if asked != last {
            (last, since) = (asked, Instant::now());
        }
        let from = Instant::now();
        let left = reads.read();
        let mut t = shared.told();
        reads.tells(&mut t);
        t.took = from.elapsed();
        shared.answered.store(asked, Ordering::Release);
        if left {
            continue;
        }
        let nobody = |t: &mut Told| t.asked == asked && !t.ends;
        if since.elapsed() < RESTS {
            drop(shared.asks.wait_timeout_while(t, EACH, nobody));
        } else {
            drop(shared.asks.wait_while(t, nobody));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{Receiver, channel};

    use super::*;

    /// A stick that stands further each time it is read, its button pressed at the first; read once for each word it is sent, where it waits for one.
    struct Stick(f64, Option<Receiver<()>>);
    impl Reads for Stick {
        fn read(&mut self) -> bool {
            if let Some(w) = &self.1 {
                let _ = w.recv();
            }
            self.0 += 1.0;
            false
        }
        fn tells(&mut self, told: &mut Told) {
            told.list.resize_with(1, Held::default);
            told.list[0].stands(&Held { id: "Stick".into(), axes: vec![self.0], ..Held::default() });
            if self.0 == 1.0 {
                told.pressed.push((Some("Stick".into()), 3));
                told.met.push(("Stick".into(), Met::Button(3)));
            }
        }
    }

    /// However long a device takes to answer, a frame goes on, with the device as it last stood; what was pressed comes once, to the first frame after it is told.
    #[test]
    fn a_device_slow_to_answer_holds_no_frame() {
        let (word, waits) = channel();
        let aside = Aside::new(move || Stick(0.0, Some(waits)));
        let (mut list, mut pressed, mut met) = (Vec::new(), Vec::new(), Vec::new());
        let mut take = || {
            aside.take(&mut list, &mut pressed, &mut met);
            (list.first().map(|h: &Held| h.axes[0]), pressed.len(), met.len())
        };
        // (It never answers: were it waited for, this would never end.)
        assert_eq!((0..5).map(|_| take()).last(), Some((None, 0, 0)));
        word.send(()).expect("it reads");
        while aside.shared.told().list.is_empty() {
            std::thread::yield_now();
        }
        assert_eq!([take(), take()], [(Some(1.0), 1, 1); 2], "as it last stood, its press once");
        drop(word);
    }
    /// A frame's answer was read after it asked, where the device is quick: as fresh as if the frame had read it.
    #[test]
    fn a_quick_device_is_read_as_the_frame_asks() {
        let aside = Aside::new(|| Stick(0.0, None));
        let (mut list, mut pressed, mut met) = (Vec::new(), Vec::new(), Vec::new());
        let mut fresh = 0;
        for _ in 0..200 {
            let was = aside.shared.told().list.first().map_or(0.0, |h| h.axes[0]);
            aside.take(&mut list, &mut pressed, &mut met);
            fresh += usize::from(list.first().is_some_and(|h: &Held| h.axes[0] > was));
        }
        // (Beside other programs its thread may be woken late, now and then.)
        assert!(fresh > 100, "{fresh} of 200");
        assert_eq!((pressed.len(), met.len()), (1, 1));
    }
}
