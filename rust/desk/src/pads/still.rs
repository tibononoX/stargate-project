//! Where a stick's or a throttle's axes stand before any of them has moved, asked of Windows. gilrs compares each reading with the one before and tells only what
//! changed: a lever resting at its end, or all of a device already heard from, was never told of and read as half way (the owner's throttle, 2026-12-24).
use windows::Gaming::Input::{GameControllerSwitchPosition, RawGameController};

/// Each axis of a device by its vendor and product numbers, 0 to 1 (`nth`: which of several alike); none while Windows has not heard from it: all of them would
/// then be 0.
pub fn axes(vendor: u16, product: u16, nth: usize) -> Option<Vec<f64>> {
    let all = RawGameController::RawGameControllers().ok()?;
    // (Asked for by its place, as gilrs does: walked through, the list has brought the game down when Steam starts it.)
    let mut alike = (0..all.Size().ok()?).filter_map(|i| all.GetAt(i).ok()).filter(|c| c.HardwareVendorId() == Ok(vendor) && c.HardwareProductId() == Ok(product));
    let c = alike.nth(nth)?;
    let count = |n: windows::core::Result<i32>| n.map_or(0, |n| usize::try_from(n).unwrap_or(0));
    let mut axes = vec![0.0; count(c.AxisCount())];
    let mut buttons = vec![false; count(c.ButtonCount())];
    let mut switches = vec![GameControllerSwitchPosition::default(); count(c.SwitchCount())];
    let time = c.GetCurrentReading(&mut buttons, &mut switches, &mut axes).ok()?;
    (time != 0).then_some(axes)
}
