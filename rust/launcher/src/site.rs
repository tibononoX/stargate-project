//! The site asked, by Windows' own way to it (WinHTTP): its certificates, its proxies.
#![allow(unsafe_code)] // (Windows' own calls, each handle let go of as its holder is.)
use std::ffi::c_void;
use std::io;

use windows::Win32::Networking::WinHttp::*;
use windows::core::{HSTRING, PCWSTR, w};

use crate::brings::{Fault, Piece, Site};
use crate::list::Branch;
use crate::runs::Takes;

/// The site's address, as `https://name[:port]`: told to the build by who makes the release; else the test site's.
pub const ADDRESS: &str = match option_env!("STARGATE_SITE") {
    Some(a) => a,
    None => "http://localhost:8000",
};
/// How long each step is waited for, ms: its name found, reached, asked, answering.
const WAITS: [i32; 4] = [10_000, 15_000, 30_000, 30_000];

/// The longest answer to what is sent.
const SAID: usize = 1 << 12;

/// A handle of Windows' own, let go of with this.
struct Open(*mut c_void);
impl Open {
    fn of(h: *mut c_void) -> Option<Open> {
        (!h.is_null()).then_some(Open(h))
    }
}
impl Drop for Open {
    fn drop(&mut self) {
        // SAFETY: it was opened, by the only one that holds it.
        unsafe { WinHttpCloseHandle(self.0) }.ok();
    }
}
// SAFETY: WinHTTP's handles may be used from any thread.
unsafe impl Send for Open {}
// SAFETY: the same; each asking is its own, only the way to the site is shared.
unsafe impl Sync for Open {}

pub struct Web {
    // (In this order: the way to the site is let go of before what it goes by.)
    to: Open,
    _by: Open,
    safe: bool,
}
/// An address in its parts: whether it is kept safe on its way, whom, by which door.
pub fn parts(address: &str) -> Option<(bool, &str, u16)> {
    let (safe, rest) = address.strip_prefix("https://").map(|r| (true, r)).or_else(|| address.strip_prefix("http://").map(|r| (false, r)))?;
    let rest = rest.trim_end_matches('/');
    let (name, door) = rest.split_once(':').map_or(Some((rest, if safe { 443 } else { 80 })), |(n, d)| Some((n, d.parse().ok()?)))?;
    (!name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')).then_some((safe, name, door))
}
impl Web {
    pub fn to(address: &str) -> Option<Web> {
        let (safe, name, door) = parts(address)?;
        // SAFETY: the texts outlive the calls, and end with a zero.
        unsafe {
            let by = Open::of(WinHttpOpen(w!("Stargate-Galaxy-Launcher"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0))?;
            WinHttpSetTimeouts(by.0, WAITS[0], WAITS[1], WAITS[2], WAITS[3]).ok()?;
            let to = Open::of(WinHttpConnect(by.0, &HSTRING::from(name), door, 0))?;
            Some(Web { to, _by: by, safe })
        }
    }
    /// Asked: the answer's number, and where its bytes are to be read from. `head`: its own lines, each with its end.
    fn asked(&self, verb: &str, path: &str, fresh: bool, head: &str, body: &[u8]) -> Result<(Open, u32), Fault> {
        let nobody = |_| Fault::Nobody;
        let mut flags = if self.safe { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) };
        if fresh {
            flags |= WINHTTP_FLAG_REFRESH;
        }
        let head: Vec<u16> = head.encode_utf16().collect();
        let long_body = u32::try_from(body.len()).map_err(|_| Fault::Wrong("too much at once".into()))?;
        let (mut number, mut long) = (0u32, 4u32);
        // SAFETY: the texts, the body and the places written to outlive the calls; the handle is let go of by who holds it.
        unsafe {
            let r = Open::of(WinHttpOpenRequest(self.to.0, &HSTRING::from(verb), &HSTRING::from(path), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), flags)).ok_or(Fault::Nobody)?;
            WinHttpSendRequest(r.0, (!head.is_empty()).then_some(&head[..]), (!body.is_empty()).then_some(body.as_ptr().cast()), long_body, long_body, 0).map_err(nobody)?;
            WinHttpReceiveResponse(r.0, std::ptr::null_mut()).map_err(nobody)?;
            let what = WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER;
            WinHttpQueryHeaders(r.0, what, PCWSTR::null(), Some((&raw mut number).cast()), &mut long, std::ptr::null_mut()).map_err(nobody)?;
            Ok((r, number))
        }
    }
    /// Asks for what is at `path` from so many bytes on: the answer's number, then its bytes piece by piece.
    fn ask(&self, path: &str, from: u64, fresh: bool, answered: &mut dyn FnMut(u32) -> Result<bool, Fault>, take: &mut dyn FnMut(&[u8]) -> io::Result<()>) -> Result<(), Fault> {
        let head = if from > 0 { format!("Range: bytes={from}-\r\n") } else { String::new() };
        let (r, number) = self.asked("GET", path, fresh, &head, &[])?;
        if answered(number)? { Web::read(&r, take) } else { Ok(()) }
    }
    fn read(r: &Open, take: &mut dyn FnMut(&[u8]) -> io::Result<()>) -> Result<(), Fault> {
        let mut piece = vec![0u8; 1 << 16];
        loop {
            let mut n = 0u32;
            // SAFETY: no more is written than the piece holds.
            unsafe { WinHttpReadData(r.0, piece.as_mut_ptr().cast(), piece.len() as u32, &mut n) }.map_err(|_| Fault::Nobody)?;
            if n == 0 {
                return Ok(());
            }
            take(&piece[..n as usize])?;
        }
    }
}
/// The list of what is new comes within this, or the site is as good as away.
const NOW: std::time::Duration = std::time::Duration::from_secs(20);
/// Where a branch's releases are on the site (server/src/releases.ts).
fn line(branch: Branch) -> &'static str {
    ["/galaxy", "/galaxy/dev"][branch as usize]
}
impl Site for Web {
    fn now(&self, branch: Branch, most: usize) -> Result<Vec<u8>, Fault> {
        let (mut all, began, late) = (Vec::new(), std::time::Instant::now(), std::cell::Cell::new(false));
        let mut take = |b: &[u8]| {
            all.extend(b);
            // (One that gives a few bytes at a time would hold the player for as long as it likes.)
            late.set(began.elapsed() > NOW);
            if all.len() > most || late.get() { Err(io::ErrorKind::InvalidData.into()) } else { Ok(()) }
        };
        let mut answered = |number| match number {
            200 => Ok(true),
            404 => Err(Fault::None),
            _ => Err(Fault::Nobody),
        };
        self.ask(&format!("{}/now.json", line(branch)), 0, true, &mut answered, &mut take).map_err(|e| if late.get() { Fault::Nobody } else { e })?;
        Ok(all)
    }
    fn file(&self, branch: Branch, sum: &str, from: u64, take: &mut dyn FnMut(Piece) -> io::Result<()>) -> Result<(), Fault> {
        let anew = std::cell::Cell::new(false);
        let mut answered = |number| match number {
            206 if from > 0 => Ok(true),
            200 => {
                anew.set(from > 0);
                Ok(true)
            }
            404 => Err(Fault::None),
            _ => Err(Fault::Nobody),
        };
        self.ask(&format!("{}/files/{sum}", line(branch)), from, false, &mut answered, &mut |b| {
            if anew.take() {
                take(Piece::Anew)?;
            }
            take(Piece::Of(b))
        })
    }
}
impl Takes for Web {
    fn asks(&self, verb: &str, path: &str, secret: &str, body: &[u8]) -> Result<(u32, Vec<u8>), Fault> {
        // (Never in the address: those are written down on the way.)
        let head = format!("X-Player: {secret}\r\nContent-Type: application/octet-stream\r\n");
        let (r, number) = self.asked(verb, path, true, &head, body)?;
        let mut all = Vec::new();
        Web::read(&r, &mut |b| {
            all.extend(b);
            if all.len() > SAID { Err(io::ErrorKind::InvalidData.into()) } else { Ok(()) }
        })?;
        Ok((number, all))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_taken_apart() {
        assert_eq!(parts("https://a.b-c.fr"), Some((true, "a.b-c.fr", 443)));
        assert_eq!(parts("http://127.0.0.1:8097/"), Some((false, "127.0.0.1", 8097)));
        for no in ["ftp://a", "a.fr", "https://", "https://a/b", "https://a:x", "https://u@a.fr"] {
            assert_eq!(parts(no), None, "{no}");
        }
    }
}
