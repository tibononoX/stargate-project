//! The trip's numbers (today's `WORMHOLE_DEFAULTS`, the tool's sliders: src/tuner/wormhole).

/// The trip's numbers by name, with today's names in the same order.
macro_rules! params {
    ($($(#[$doc:meta])* $field:ident $today:literal = $v:expr,)*) => {
        /// The trip's numbers, as the owner has them (today's `WORMHOLE_DEFAULTS` with `defaults/wormhole.ts` over them: the saved ones are the
        /// code's own, all of them). Lengths in the tube's radii.
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct WormholeParams {
            $($(#[$doc])* pub $field: f64,)*
        }
        /// What the game runs by.
        pub const WORMHOLE: WormholeParams = WormholeParams { $($field: $v,)* };
        impl WormholeParams {
            /// Today's names.
            pub const KEYS: &[&str] = &[$($today),*];
            /// Each of them, by today's names' order.
            pub fn values(&self) -> Vec<f64> {
                vec![$(self.$field),*]
            }
            /// By today's names' order; none where there are too few.
            pub fn from_values(of: &[f64]) -> Option<WormholeParams> {
                let mut of = of.iter().copied();
                Some(WormholeParams { $($field: of.next()?,)* })
            }
        }
    };
}
params! {
    /// How fast the wall goes by, radii a second.
    speed "speed" = 25.0,
    /// The least time in the tunnel itself, s; the most its turns may make it last, s (past that, the smallest are eased).
    least "least" = 10.0,
    most "most" = 15.0,
    /// The sharpest the tube bends, its bend's radius; how long it runs straight between its bends, in all.
    tightest "tightest" = 16.0,
    straights "straights" = 90.0,
    /// Its own sway: how far, over how long.
    sway_far "swayFar" = 1.2,
    sway_long "swayLong" = 60.0,
    /// How soon the eye turns after a bend, s; how far it leans into the sharpest, degrees; how much it trembles, degrees.
    turns "turns" = 0.16,
    leans "leans" = 24.0,
    trembles "trembles" = 0.2,
    /// How wide the view is, degrees, up and down.
    wide "wide" = 72.0,
    /// The bands of light: from one passing the eye to the next, s at least and at most; how bright, how long; how fast they come at the eye, how
    /// fast they leave it behind, radii a second.
    apart_least "apartLeast" = 0.7,
    apart_most "apartMost" = 1.3,
    bright "bright" = 1.0,
    long "long" = 2.0,
    comes "comes" = 22.0,
    overtakes "overtakes" = 18.0,
    /// Its wall at rest: how much it glows, how thick it is, how much finer its clouds are along it than round it.
    glow "glow" = 0.34,
    thick "thick" = 0.62,
    ribs "ribs" = 1.2,
    /// How much the wall is drawn out by the speed: a camera's exposure, s.
    exposure "exposure" = 0.018,
    /// The stars outside it, how bright; the specks of light rushing past one, how bright.
    stars "stars" = 0.9,
    specks "specks" = 0.6,
    /// The stars that close in to a slit: the soonest the first may come, s after one stepped in (0: never); how fast, of the show's pace; how
    /// bright, how thick.
    slit_at "slitAt" = 5.0,
    slit_pace "slitPace" = 1.3,
    slit_bright "slitBright" = 1.0,
    slit_thick "slitThick" = 1.0,
    /// How many of them go on streaming past between the bands, of the first ones.
    stream "stream" = 1.0,
    /// The bands above and below that come with them: how long they last at least, s; how many times wider the way's bends are drawn meanwhile;
    /// how wide; how bright; how pale a blue (0: the tunnel's own, 1: season 1's steel blue).
    bands_last "bandsLast" = 5.0,
    bands_bends "bandsBends" = 1.6,
    bands_wide "bandsWide" = 1.0,
    bands_glow "bandsGlow" = 1.0,
    bands_pale "bandsPale" = 0.8,
    /// While the world still isn't there: the stars again so long after the tunnel is whole again, s.
    slit_again "slitAgain" = 14.0,
    /// How straight the way is drawn ahead while the stars close in and spread, till the bands stand above and below (0: none of it, as in the 2D game's;
    /// the owner, 2026-12-25: "spread as the top and bottom bands go straight, then the stars disappear gradually as the bands starts bending").
    straight "straight" = 1.0,
}
