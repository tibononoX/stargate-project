//! The suns behind a ship's walls: seen from its rooms, one out of the window is in the eye by whether a wall is before it.
use sim::aboard::in_view::along;

/// A sun gone behind a ship's wall out of the window, or come from it, goes or comes in the eye in so long, s.
const WALLED: f64 = 0.15;

impl crate::flown::Flown {
    /// A sun out of the window, from a ship's rooms: in the eye by whether a wall is before it or a way out, not as it was last seen (the owner, 2026-12-29: "in orbit I
    /// could see the sun's glare through the tel'tak"). By the moment last told, `s` seconds on; in the window, as the card counts it.
    pub(crate) fn suns_behind_walls(&mut self, s: f64) {
        let see = self.moment.see;
        for (k, sun) in self.moment.suns().into_iter().enumerate() {
            let way = [0, 1, 2].map(|i| f64::from(sun[i]));
            if sun[3] <= 0.0 || draw::sunseen::in_window(&see, way) {
                continue;
            }
            let eye = along(self.eye_there(), rules::vec3::unit3(way));
            let Some((c, _)) = self.vessels().filter_map(|v| self.cabin_of(v, &eye)).reduce(|a, b| if b.0.share > a.0.share { b } else { a }).filter(|c| c.0.share > 0.0) else { continue };
            let seen = &mut self.over.back.sun_seen.get_or_insert([1.0; 3])[k];
            *seen += (c.out - *seen) * (1.0 - (-s.max(0.0) / WALLED).exp());
        }
    }
}
