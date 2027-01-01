//! Which ship one is (the owner, 2026-12-28: "make the ships unique entities with an ID"): the gate it was first parked by, its craft, and which of that gate's it is. A ship keeps it
//! wherever it goes.
use super::Craft;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShipId {
    /// The seed of its home gate's world.
    pub home: u32,
    pub craft: Craft,
    /// 1 the one parked by that gate; 0 none of a gate's: a viewer's, or one put on a world that has no gate, kept by nobody.
    pub nth: u8,
}
impl ShipId {
    /// The one a gate has by it.
    pub const fn own(home: u32, craft: Craft) -> ShipId {
        ShipId { home, craft, nth: 1 }
    }
    pub fn lent(home: u32, craft: Craft) -> ShipId {
        ShipId { home, craft, nth: 0 }
    }
    pub fn is_lent(self) -> bool {
        self.nth == 0
    }
    /// As it is told, and kept in a file: `3000-jumper-1`.
    pub fn named(text: &str) -> Option<ShipId> {
        let mut parts = text.split('-');
        let id = ShipId { home: parts.next()?.parse().ok()?, craft: Craft::keyed(parts.next()?)?, nth: parts.next()?.parse().ok()? };
        parts.next().is_none().then_some(id)
    }
}
impl core::fmt::Display for ShipId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}-{}-{}", self.home, self.craft.spec().key, self.nth)
    }
}

#[cfg(test)]
mod tests {
    use super::super::ALL;
    use super::*;

    #[test]
    fn a_ship_is_named_and_known_again() {
        for craft in ALL {
            for id in [ShipId::own(3000, craft), ShipId::lent(7, craft)] {
                assert_eq!(ShipId::named(&id.to_string()), Some(id));
            }
        }
        assert_eq!(ShipId::own(3000, Craft::Jumper).to_string(), "3000-jumper-1");
        assert!(["", "3000", "3000-jumper", "3000-boat-1", "x-jumper-1", "3000-jumper-1-2"].iter().all(|t| ShipId::named(t).is_none()));
    }
}
