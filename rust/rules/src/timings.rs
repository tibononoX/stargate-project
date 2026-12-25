/// ms, all of them: what the gate's engine and the pictures of its steps both keep to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timings {
    /// The ring, from one glyph to the next.
    pub roll_per_slot: f64,
    pub earth_encode: EarthEncode,
    pub dhd_encode: f64,
    /// Until its destination locks; until it is done.
    pub earth_lock_there: f64,
    pub earth_lock: f64,
    pub earth_lock_fail: f64,
    pub dhd_lock: f64,
    /// From the red button.
    pub open_sound: f64,
    pub open: f64,
    /// Then its vortex, out and in again.
    pub kawoosh: f64,
    pub close: f64,
    pub fail: f64,
    pub chev_end_before_roll_end: f64,
    pub iris_close: f64,
    pub iris_open: f64,
    /// From the sound of going through.
    pub travel_death: f64,
    pub iris_hit: f64,
    pub auto_dial_first: f64,
    pub auto_dial_next: f64,
    pub idle_dial_timeout: f64,
    pub locked_timeout: f64,
    pub inbound_locked_timeout: f64,
    pub wormhole_max: f64,
    /// Where a gate leads nowhere.
    pub nowhere_max: f64,
}
/// One glyph, from where the ring stops.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EarthEncode {
    pub sound_before_roll_end: f64,
    pub engage_after_roll: f64,
    pub lit_after_roll: f64,
    pub done_after_roll: f64,
}

pub const TIMINGS: Timings = Timings {
    roll_per_slot: 330.0,
    earth_encode: EarthEncode { sound_before_roll_end: 50.0, engage_after_roll: 370.0, lit_after_roll: 1170.0, done_after_roll: 1720.0 },
    dhd_encode: 300.0,
    earth_lock_there: 400.0,
    earth_lock: 1200.0,
    earth_lock_fail: 1000.0,
    dhd_lock: 800.0,
    open_sound: 380.0,
    open: 1610.0,
    kawoosh: 2360.0,
    close: 2920.0,
    fail: 1200.0,
    chev_end_before_roll_end: 200.0,
    iris_close: 2600.0,
    iris_open: 2800.0,
    travel_death: 100.0,
    iris_hit: 500.0,
    auto_dial_first: 1400.0,
    auto_dial_next: 1000.0,
    idle_dial_timeout: 30_000.0,
    locked_timeout: 15_000.0,
    inbound_locked_timeout: 15_800.0,
    wormhole_max: 2_280_000.0,
    nowhere_max: 1500.0,
};
