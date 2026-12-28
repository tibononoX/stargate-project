//! A device as it stands this very moment, asked of Windows as each frame begins, to its last bit. gilrs asks it on a thread of its own, every 8 ms, and tells only what
//! changed: a stick moved smoothly was up to 8 ms old, never the same from frame to frame; a lever resting at its end, or all of a device already heard from, was never
//! told of and read as half way (the owner's throttle, 2026-12-24).
use windows::Gaming::Input::{GameControllerSwitchPosition, Gamepad, RawGameController};

/// One, kept while it is plugged in: what it is asked into made once.
pub struct Live {
    c: RawGameController,
    pad: Option<Gamepad>,
    axes: Vec<f64>,
    buttons: Vec<bool>,
    switches: Vec<GameControllerSwitchPosition>,
    /// Its axes gilrs turns over.
    pub turned: Vec<usize>,
}
impl Live {
    /// The device of these vendor and product numbers (`nth`: which of several alike); none while Windows has not heard from it: all of its axes would then be 0.
    pub fn of(vendor: u16, product: u16, nth: usize, turned: Vec<usize>) -> Option<Live> {
        let all = RawGameController::RawGameControllers().ok()?;
        // (Asked for by its place, as gilrs does: walked through, the list has brought the game down when Steam starts it.)
        let mut alike = (0..all.Size().ok()?).filter_map(|i| all.GetAt(i).ok()).filter(|c| c.HardwareVendorId() == Ok(vendor) && c.HardwareProductId() == Ok(product));
        let c = alike.nth(nth)?;
        let count = |n: windows::core::Result<i32>| n.map_or(0, |n| usize::try_from(n).unwrap_or(0));
        let mut live = Live {
            pad: Gamepad::FromGameController(&c).ok(),
            axes: vec![0.0; count(c.AxisCount())],
            buttons: vec![false; count(c.ButtonCount())],
            switches: vec![GameControllerSwitchPosition::default(); count(c.SwitchCount())],
            turned,
            c,
        };
        live.axes()?;
        Some(live)
    }
    /// Each of its axes now, 0 to 1.
    pub fn axes(&mut self) -> Option<&[f64]> {
        let time = self.c.GetCurrentReading(&mut self.buttons, &mut self.switches, &mut self.axes).ok()?;
        (time != 0).then_some(&self.axes)
    }
    /// A standard pad's now: its left stick across and up, its right one, -1 to 1; its triggers, 0 to 1.
    pub fn sticks(&self) -> Option<[f64; 6]> {
        let r = self.pad.as_ref()?.GetCurrentReading().ok().filter(|r| r.Timestamp != 0)?;
        Some([r.LeftThumbstickX, r.LeftThumbstickY, r.RightThumbstickX, r.RightThumbstickY, r.LeftTrigger, r.RightTrigger])
    }
}
