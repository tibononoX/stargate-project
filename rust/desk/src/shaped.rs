//! A window's own shape: the corners its frame draws cut (`ui::chrome`) cut off the window itself, so that what stands behind it is seen there, and is what
//! is clicked there (the owner, 2026-12-23: "AE window's cornerss are black"). By Windows' own way for it (a window's region) and not by a picture that can be
//! seen through: Direct3D 12 gives none to a window made as ours are. Windows alone; elsewhere they keep the ground's colour.
#![allow(unsafe_code)]
use winit::window::Window;

/// A window's shape as it was last given: its size, how much of each corner is off, px.
#[derive(Debug, Default)]
pub struct Shaped(Option<([u32; 2], u32)>);
impl Shaped {
    /// Its corners cut off by `cut` px along both sides. Asked at each frame, given again only when its size or its scale is another.
    pub fn cut(&mut self, window: &Window, cut: f32) {
        let size = window.inner_size();
        let now = ([size.width, size.height], cut.max(0.0) as u32);
        if size.width == 0 || size.height == 0 || self.0.replace(now) == Some(now) {
            return;
        }
        #[cfg(windows)]
        {
            // (A region is told from the window's own corner, its frame's if it has one, not from what we draw in.)
            let from = window.inner_position().ok().zip(window.outer_position().ok()).map_or([0; 2], |(i, o)| [i.x - o.x, i.y - o.y]);
            given(window, &corners(now, from));
        }
    }
}

/// The shape's eight points, clockwise from the top left, `from` where it begins.
#[cfg(any(windows, test))]
fn corners(([w, h], cut): ([u32; 2], u32), from: [i32; 2]) -> [[i32; 2]; 8] {
    let [w, h] = [w, h].map(|v| i32::try_from(v).unwrap_or(i32::MAX / 2));
    let c = i32::try_from(cut).unwrap_or(0).min(w / 2).min(h / 2);
    [[c, 0], [w - c, 0], [w, c], [w, h - c], [w - c, h], [c, h], [0, h - c], [0, c]].map(|[x, y]| [x + from[0], y + from[1]])
}

#[cfg(windows)]
fn given(window: &Window, points: &[[i32; 2]; 8]) {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::{CreatePolygonRgn, DeleteObject, SetWindowRgn, WINDING};
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let Ok(RawWindowHandle::Win32(w)) = window.window_handle().map(|h| h.as_raw()) else { return };
    let points = points.map(|[x, y]| POINT { x, y });
    // SAFETY: eight points that live through the call; the window is ours and alive. The region is the window's once taken, else let go of here.
    unsafe {
        let region = CreatePolygonRgn(points.as_ptr(), 8, WINDING);
        if !region.is_null() && SetWindowRgn(w.hwnd.get() as _, region, 1) == 0 {
            DeleteObject(region);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_four_corners_are_off_and_no_more() {
        let p = super::corners(([800, 600], 20), [0, 0]);
        assert_eq!(p, [[20, 0], [780, 0], [800, 20], [800, 580], [780, 600], [20, 600], [0, 580], [0, 20]]);
        // (Never past the middle of a small one; moved by the frame Windows gives it.)
        assert_eq!(super::corners(([30, 600], 20), [8, 31])[0], [23, 31]);
    }
}
