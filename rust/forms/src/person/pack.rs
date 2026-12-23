//! The characters' files as they are sent (today's `lib/character/pack.ts`): gzipped, their tables of numbers first laid out so that they shrink
//! far more: each number as what it adds to the one a row above (or, for what moves, to where the two above lead), a column at a time, low bytes
//! and high bytes apart; a mesh's triangles as how far back each of their corners is from the newest. Undone exactly here. Pure.
use super::inflate::gunzipped;
use serde::Deserialize;

/// A table in a file: `rows` of `width` numbers of `bytes` bytes. `corners`: a mesh's, its triangles' corners in the order they are first met;
/// `moves`: what moves from row to row.
#[derive(Deserialize)]
struct Table {
    at: usize,
    rows: usize,
    width: usize,
    bytes: usize,
    #[serde(default)]
    corners: bool,
    #[serde(default)]
    moves: bool,
}
#[derive(Deserialize)]
struct Head {
    size: usize,
    tables: Vec<Table>,
}
const MAGIC: u32 = 0x4b43_4150;

/// Every column of the tables, in the order they are laid out: its table, where its first number is, how far each is from the last, how many.
fn columns(tables: &[Table]) -> Vec<(&Table, usize, usize, usize)> {
    let mut out = Vec::new();
    for t in tables {
        if t.corners {
            out.push((t, t.at, 2, t.rows * t.width));
        } else {
            out.extend((0..t.width).map(|c| (t, t.at + c * t.bytes, t.width * t.bytes, t.rows)));
        }
    }
    out
}
/// Today's `putBack`: a laid out file as it was made.
fn put_back(packed: &[u8]) -> Option<Vec<u8>> {
    let long = u32::from_le_bytes(packed.get(4..8)?.try_into().ok()?) as usize;
    let Head { size, tables } = serde_json::from_slice(packed.get(8..8 + long)?).ok()?;
    let mut out = vec![0u8; size];
    let mut o = 8 + long;
    // (What lies between the tables, as it is.)
    let mut at = 0;
    for (a, b) in tables.iter().map(|t| (t.at, t.at + t.rows * t.width * t.bytes)).chain([(size, size)]) {
        out.get_mut(at..a)?.copy_from_slice(packed.get(o..o + a - at)?);
        o += a - at;
        at = b;
    }
    for (t, mut at, step, count) in columns(&tables) {
        let (mut above, mut over, mut newest) = (0i32, 0i32, 0i32);
        let codes = packed.get(o..o + count * t.bytes)?;
        for i in 0..count {
            let code = i32::from(codes[i]) | if t.bytes == 2 { i32::from(codes[count + i]) << 8 } else { 0 };
            let guess = if i == 0 { 0 } else if t.moves && i > 1 { 2 * above - over } else { above };
            let mut n = if t.corners {
                let n = newest - code;
                newest += i32::from(code == 0);
                n
            } else {
                guess + if t.bytes == 1 { code } else { (code >> 1) ^ -(code & 1) }
            };
            if t.bytes == 1 {
                n &= 255;
                *out.get_mut(at)? = n as u8;
            } else {
                n &= 0xffff;
                out.get_mut(at..at + 2)?.copy_from_slice(&(n as u16).to_le_bytes());
            }
            (over, above) = (above, n);
            at += step;
        }
        o += count * t.bytes;
    }
    Some(out)
}
/// A file as it was made, whether it came packed or not (today's `unpacked`); none: a gzipped file that cannot be read.
pub fn unpacked(file: &[u8]) -> Option<Vec<u8>> {
    if file.len() < 2 || file[0] != 0x1f || file[1] != 0x8b {
        return Some(file.to_vec());
    }
    let out = gunzipped(file)?;
    if out.len() > 8 && u32::from_le_bytes([out[0], out[1], out[2], out[3]]) == MAGIC { put_back(&out) } else { Some(out) }
}
