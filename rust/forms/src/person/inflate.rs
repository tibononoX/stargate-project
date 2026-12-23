//! A gzipped file opened (RFC 1952, RFC 1951), as the browser's `DecompressionStream('gzip')` does for today's `pack.ts`: the characters' files
//! are sent gzipped. No package. Pure.

/// The bits of a stream, the lowest of each byte first.
struct Bits<'a> {
    from: &'a [u8],
    at: usize,
    held: u32,
    count: u32,
}
impl Bits<'_> {
    fn take(&mut self, n: u32) -> Option<u32> {
        while self.count < n {
            self.held |= u32::from(*self.from.get(self.at)?) << self.count;
            self.at += 1;
            self.count += 8;
        }
        let out = self.held & ((1u32 << n) - 1);
        self.held >>= n;
        self.count -= n;
        Some(out)
    }
}
/// A code's table: how many codes of each length, and the symbols in the order of their codes.
struct Codes {
    counts: [u16; 16],
    symbols: Vec<u16>,
}
impl Codes {
    fn of(lengths: &[u8]) -> Codes {
        let mut counts = [0u16; 16];
        for l in lengths {
            counts[*l as usize] += 1;
        }
        counts[0] = 0;
        let mut starts = [0u16; 16];
        for l in 1..16 {
            starts[l] = starts[l - 1] + counts[l - 1];
        }
        let mut symbols = vec![0u16; lengths.len()];
        for (s, l) in lengths.iter().enumerate().filter(|(_, l)| **l > 0) {
            symbols[starts[*l as usize] as usize] = s as u16;
            starts[*l as usize] += 1;
        }
        Codes { counts, symbols }
    }
    fn read(&self, bits: &mut Bits) -> Option<u16> {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for l in 1..16 {
            code |= bits.take(1)? as i32;
            let count = i32::from(self.counts[l]);
            if code - count < first {
                return self.symbols.get((index + code - first) as usize).copied();
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        None
    }
}
const LENGTHS: [u16; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
const LENGTH_BITS: [u32; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const FARS: [u16; 30] = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
const FAR_BITS: [u32; 30] = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];
const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];

/// A block's two tables as the block itself says them.
fn said(bits: &mut Bits) -> Option<(Codes, Codes)> {
    let (literals, fars, count) = (bits.take(5)? as usize + 257, bits.take(5)? as usize + 1, bits.take(4)? as usize + 4);
    let mut of = [0u8; 19];
    for at in ORDER.iter().take(count) {
        of[*at] = bits.take(3)? as u8;
    }
    let first = Codes::of(&of);
    let mut lengths: Vec<u8> = Vec::with_capacity(literals + fars);
    while lengths.len() < literals + fars {
        let (again, times) = match first.read(bits)? {
            s @ 0..16 => (s as u8, 1),
            16 => (*lengths.last()?, 3 + bits.take(2)?),
            17 => (0, 3 + bits.take(3)?),
            _ => (0, 11 + bits.take(7)?),
        };
        lengths.extend(std::iter::repeat_n(again, times as usize));
    }
    (lengths.len() == literals + fars).then(|| (Codes::of(&lengths[..literals]), Codes::of(&lengths[literals..])))
}
/// A block of codes, into `out`.
fn block(bits: &mut Bits, (literals, fars): &(Codes, Codes), out: &mut Vec<u8>) -> Option<()> {
    loop {
        match literals.read(bits)? as usize {
            s @ 0..256 => out.push(s as u8),
            256 => return Some(()),
            s => {
                let long = usize::from(*LENGTHS.get(s - 257)?) + bits.take(LENGTH_BITS[s - 257])? as usize;
                let d = fars.read(bits)? as usize;
                let far = usize::from(*FARS.get(d)?) + bits.take(FAR_BITS[d])? as usize;
                let from = out.len().checked_sub(far)?;
                for i in 0..long {
                    out.push(out[from + i]);
                }
            }
        }
    }
}
/// What a deflated stream holds.
fn inflated(from: &[u8]) -> Option<Vec<u8>> {
    let mut bits = Bits { from, at: 0, held: 0, count: 0 };
    let mut out = Vec::with_capacity(from.len() * 4);
    let fixed = {
        let lengths: Vec<u8> = (0..288).map(|s| if s < 144 { 8 } else if s < 256 { 9 } else if s < 280 { 7 } else { 8 }).collect();
        (Codes::of(&lengths), Codes::of(&[5u8; 30]))
    };
    loop {
        let last = bits.take(1)? == 1;
        match bits.take(2)? {
            0 => {
                (bits.held, bits.count) = (0, 0);
                let long = usize::from(u16::from_le_bytes([*from.get(bits.at)?, *from.get(bits.at + 1)?]));
                out.extend_from_slice(from.get(bits.at + 4..bits.at + 4 + long)?);
                bits.at += 4 + long;
            }
            1 => block(&mut bits, &fixed, &mut out)?,
            2 => {
                let tables = said(&mut bits)?;
                block(&mut bits, &tables, &mut out)?;
            }
            _ => return None,
        }
        if last {
            return Some(out);
        }
    }
}
/// A gzipped file's content; none if it is not one, or is cut short.
pub fn gunzipped(file: &[u8]) -> Option<Vec<u8>> {
    if file.len() < 18 || file[0] != 0x1f || file[1] != 0x8b || file[2] != 8 {
        return None;
    }
    let flags = file[3];
    let mut at = 10;
    if flags & 4 != 0 {
        at += 2 + usize::from(u16::from_le_bytes([*file.get(at)?, *file.get(at + 1)?]));
    }
    // (A name, a comment: each ends with a 0.)
    for flag in [8, 16] {
        if flags & flag != 0 {
            at += file.get(at..)?.iter().position(|b| *b == 0)? + 1;
        }
    }
    if flags & 2 != 0 {
        at += 2;
    }
    inflated(file.get(at..)?)
}
