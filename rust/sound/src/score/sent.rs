//! What the hearing says to its mixer, over a ring that neither waits on: what is said once is never lost, what is said again each beat may be.
use super::Hearing;
use crate::mixer::Order;
use crate::ride;

/// Orders kept for a mixer that took none yet.
const OWED: usize = 1024;

impl Hearing {
    /// To the mixer. What is said again next beat is dropped where the mixer is behind, a part of the ring kept free of it for what is said once; that waits its turn.
    pub(super) fn send(&mut self, o: Order) {
        if self.tx.is_abandoned() {
            return;
        }
        // (More room than there was: something takes them.)
        self.mixed |= self.tx.slots() > self.room;
        self.told_to(o);
        self.room = self.tx.slots();
    }
    fn told_to(&mut self, o: Order) {
        let again = matches!(o, Order::Place(..) | Order::Drive(..) | Order::BedSides(..) | Order::BedDrive(..) | Order::Head(_) | Order::Room(_) | Order::Ride(ride::Told::Goes(_)));
        if again {
            if !self.behind() {
                let _ = self.tx.push(o);
            }
            return;
        }
        if self.mixed || self.owed.len() < OWED {
            self.owed.push_back(o);
        }
        self.pay();
    }
    /// What was said once and did not reach the mixer yet, in its order.
    pub(super) fn pay(&mut self) {
        while let Some(o) = self.owed.pop_front() {
            if let Err(rtrb::PushError::Full(o)) = self.tx.push(o) {
                self.owed.push_front(o);
                return;
            }
        }
    }
    /// The mixer takes nothing just now (its device stands still a while). (One that never took any is none: a tool's, that asks only what would be heard.)
    pub(super) fn behind(&self) -> bool {
        !self.tx.is_abandoned() && self.mixed && (!self.owed.is_empty() || self.tx.slots() < self.tx.buffer().capacity() / 4)
    }
    /// A device plays it: what it does not take yet, it will. (Unsaid, one that never took any is taken for none.)
    pub fn is_played(&mut self) {
        self.mixed = true;
    }
}
