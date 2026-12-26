//! A picture written as a PNG, nothing pressed: no library, as `world` has none for it.
use std::error::Error;

fn crc(b: &[u8]) -> u32 {
    !b.iter().fold(!0u32, |c, x| (0..8).fold(c ^ u32::from(*x), |c, _| if c & 1 == 1 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 }))
}
fn part(out: &mut Vec<u8>, name: &[u8; 4], of: &[u8]) {
    out.extend((of.len() as u32).to_be_bytes());
    let at = out.len();
    out.extend(name);
    out.extend(of);
    let c = crc(&out[at..]);
    out.extend(c.to_be_bytes());
}
/// Three bytes a pixel, by rows from the top.
pub fn written(file: &str, wide: usize, tall: usize, rgb: &[u8]) -> Result<(), Box<dyn Error>> {
    let mut raw = Vec::with_capacity(rgb.len() + tall);
    for row in rgb.chunks(wide * 3) {
        raw.push(0);
        raw.extend(row);
    }
    let mut z = vec![0x78, 0x01];
    let blocks = raw.chunks(65535).count();
    for (k, b) in raw.chunks(65535).enumerate() {
        z.push(u8::from(k + 1 == blocks));
        z.extend((b.len() as u16).to_le_bytes());
        z.extend((!(b.len() as u16)).to_le_bytes());
        z.extend(b);
    }
    let (a, b) = raw.iter().fold((1u32, 0u32), |(a, b), x| {
        let a = (a + u32::from(*x)) % 65521;
        (a, (b + a) % 65521)
    });
    z.extend(((b << 16) | a).to_be_bytes());
    let mut out = vec![137, 80, 78, 71, 13, 10, 26, 10];
    let mut head = Vec::new();
    head.extend((wide as u32).to_be_bytes());
    head.extend((tall as u32).to_be_bytes());
    head.extend([8, 2, 0, 0, 0]);
    part(&mut out, b"IHDR", &head);
    part(&mut out, b"IDAT", &z);
    part(&mut out, b"IEND", &[]);
    if let Some(folder) = std::path::Path::new(file).parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(file, out)?;
    println!("{file}");
    Ok(())
}
