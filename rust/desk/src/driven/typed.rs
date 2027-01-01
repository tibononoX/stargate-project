//! An order typed in the game's own console, in a build that takes them (docs/rust-plan/36-the-console.md): one at a time, done as a list's are, its owner's hands heard all the same.
use std::task::Poll;

use super::hand::{Hand, Held};
use super::{Drives, Order, State, orders, round};

#[derive(Default)]
pub struct Typed {
    hand: Option<(String, Hand)>,
    held: Held,
    /// How all was before it.
    was: Vec<State>,
}
impl Typed {
    /// One read, and in hand in the place of any other; or why not.
    pub fn given(&mut self, p: &mut impl Drives, line: &str) -> Result<(), String> {
        let order = orders::read(line)?.ok_or("nothing is asked")?;
        if matches!(order, Order::Close | Order::Stay(_) | Order::Stops) {
            return Err("that is for a list of orders, not for a game one plays".into());
        }
        self.held.let_go(p);
        self.was = p.states();
        self.hand = Some((line.to_string(), Hand::new(order, &self.held)));
        Ok(())
    }
    pub fn busy(&self) -> bool {
        self.hand.is_some()
    }
    /// A frame of it, before the frame is made; `now`, the program's clock, s. Once it is done: its line, and what came of it.
    pub fn beat(&mut self, p: &mut impl Drives, now: f64) -> Option<(String, Result<String, String>)> {
        let Poll::Ready(went) = self.hand.as_mut()?.1.beat(p, &mut self.held, now) else { return None };
        let (line, _) = self.hand.take()?;
        if went.is_err() {
            self.held.let_go(p);
        }
        let changed = round::changed(&self.was, &p.states());
        Some((line, went.map(|said| [said, changed].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join("\n"))))
    }
}
