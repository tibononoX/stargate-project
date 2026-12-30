//! Frames in step with the screen (2026-12-25). It takes a picture at each of its refreshes alone, so that one ready a hair after one waits for the next: at
//! 60 frames a second on a screen of 119, each is to be seen for two refreshes, and as their ends slid over a refresh some were seen for one, some for
//! three, though every one of them had taken its 16.7 ms. What was shown when is read from the screen's own count (Direct3D's); with a limit
//! that is near a whole number of refreshes, each frame begins that many after the last, and ends about halfway between two.
use std::time::Duration;

use web_time::Instant;

/// How near a whole number of refreshes a limit is, to be taken for it; how far a beginning is moved at a time, and from how far off (of a refresh).
const NEAR: f64 = 0.03;
const MOVED: f64 = 0.03;
const OFF: f64 = 0.08;

/// One look at the screen's count: pictures shown so far, the refresh the last of them came at; the last refresh, and when that was.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Look {
    shown: u32,
    at: u32,
    last: u32,
    when: Instant,
}
/// How many frames were seen, and for how many refreshes each.
pub(crate) type Seen = Option<(u32, u32)>;
#[derive(Default)]
pub(crate) struct InStep {
    was: Option<Look>,
    /// Looked at some while ago, for how long a refresh is.
    from: Option<Look>,
    each: Option<Duration>,
    /// How long a frame takes from its beginning till it could be shown, s, evened out.
    takes: f64,
}
impl InStep {
    /// A frame sent: what the screen says it has shown since the last; `took`, how long this one took, the card with it.
    pub fn sent(&mut self, surface: Option<&wgpu::Surface<'_>>, took: Duration) -> Seen {
        let took = took.as_secs_f64();
        self.takes = if self.takes > 0.0 { self.takes + (took - self.takes) * 0.05 } else { took };
        self.looked(surface.and_then(look))
    }
    fn looked(&mut self, now: Option<Look>) -> Seen {
        let Some(now) = now else {
            (self.was, self.from, self.each) = Default::default();
            return None;
        };
        let mut seen = None;
        if let Some(was) = self.was {
            let (shown, over) = (now.shown.wrapping_sub(was.shown), now.at.wrapping_sub(was.at));
            // (Two come at once are told by their mean; many, or none for long, are a window hidden or moved.)
            if (1..=4).contains(&shown) {
                seen = Some((shown, (f64::from(over) / f64::from(shown)).round() as u32));
            }
        }
        let from = *self.from.get_or_insert(now);
        let (many, long) = (now.last.wrapping_sub(from.last), now.when.saturating_duration_since(from.when));
        if (60..100_000).contains(&many) {
            self.each = Some(long / many);
        }
        if many > 1200 {
            self.from = Some(now);
        }
        self.was = Some(now);
        seen
    }
    /// When the next frame is to begin: `last`, when this one was to; `limit`, how long each is to take.
    pub fn next(&self, last: Instant, limit: Duration) -> Instant {
        let (Some(each), Some(was)) = (self.each, self.was) else { return last + limit };
        let (e, l) = (each.as_secs_f64(), limit.as_secs_f64());
        let many = (l / e).round().max(1.0);
        if e <= 0.0 || (many * e / l - 1.0).abs() > NEAR {
            return last + limit;
        }
        let next = |by: f64| last + Duration::from_secs_f64((many + by) * e);
        // (Where between two refreshes it would end, from halfway: moved there by little steps.)
        let ends = (next(0.0).saturating_duration_since(was.when).as_secs_f64() + self.takes) / e;
        let off = ends - ends.floor() - 0.5;
        next(if off.abs() < OFF { 0.0 } else { -MOVED * off.signum() })
    }
}

/// What the screen's count says; none where it is not told (another way to the card than Direct3D 12, a window hidden).
#[cfg(windows)]
#[allow(unsafe_code)] // (Direct3D's own count of what was shown: no other way to it.)
fn look(surface: &wgpu::Surface<'_>) -> Option<Look> {
    use windows::Win32::Graphics::Dxgi::DXGI_FRAME_STATISTICS;
    use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
    let mut s = DXGI_FRAME_STATISTICS::default();
    let (mut now, mut each) = (0i64, 0i64);
    // SAFETY: the surface's own swap chain, held while it is asked; places for the answers.
    let at = unsafe {
        let chain = surface.as_hal::<wgpu::hal::api::Dx12>()?.swap_chain()?;
        chain.GetFrameStatistics(&raw mut s).ok()?;
        QueryPerformanceCounter(&raw mut now).ok()?;
        QueryPerformanceFrequency(&raw mut each).ok()?;
        Instant::now()
    };
    let ago = Duration::from_secs_f64((now - s.SyncQPCTime).max(0) as f64 / each.max(1) as f64);
    Some(Look { shown: s.PresentCount, at: s.PresentRefreshCount, last: s.SyncRefreshCount, when: at.checked_sub(ago)? })
}
#[cfg(not(windows))]
fn look(_: &wgpu::Surface<'_>) -> Option<Look> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A screen of 119 refreshes a second and a limit of 60: each frame begins two refreshes after the last, and comes to end halfway between two; a limit
    /// that is no whole number of them is kept as it is.
    #[test]
    fn frames_come_in_step_with_the_screen() {
        let (zero, each) = (Instant::now(), Duration::from_secs_f64(1.0 / 119.0));
        let at = |k: u32| Look { shown: k / 2, at: k, last: k, when: zero + each * k };
        let mut s = InStep { takes: 0.011, ..InStep::default() };
        assert_eq!(s.looked(Some(at(0))), None);
        for k in (2..200).step_by(2) {
            assert_eq!(s.looked(Some(at(k))), Some((1, 2)));
        }
        let limit = Duration::from_secs_f64(1.0 / 60.0);
        let mut next = s.next(zero + each * 200, limit);
        for _ in 0..60 {
            let after = s.next(next, limit);
            let gone = (after - next).as_secs_f64() * 119.0;
            assert!((gone - 2.0).abs() < 0.04, "{gone} refreshes after the last");
            next = after;
        }
        let ends = ((next - zero).as_secs_f64() + 0.011) * 119.0;
        assert!((ends - ends.floor() - 0.5).abs() < 0.12, "ends {ends}");
        let odd = Duration::from_secs_f64(1.0 / 48.0);
        assert_eq!(s.next(next, odd), next + odd);
        s.looked(None);
        assert_eq!(s.next(next, limit), next + limit);
    }
}
