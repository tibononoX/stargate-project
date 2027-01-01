//! The picture the garments wear (`man.dots`, `woman.dots` beside this file; `tools/garments.mjs` writes them, `tailor` draws them): at each dot which way the cloth looks beside the light mesh, how open
//! to the sky it is, how worn. Square, four bytes a dot, its rows as the corners' places on it go.
use super::super::pack::unpacked;

#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    /// How many dots a side it has, and how many a metre of cloth.
    pub side: u32,
    pub each: f32,
    pub dots: Vec<u8>,
}
impl Picture {
    pub fn read(file: &[u8]) -> Option<Picture> {
        let all = unpacked(file)?;
        let (each, told) = all.split_first_chunk::<4>()?;
        let many = told.len() / 4;
        let side = many.isqrt();
        if side == 0 || side * side * 4 != told.len() {
            return None;
        }
        let mut dots = vec![0u8; told.len()];
        for (k, plane) in told.chunks_exact(many).enumerate() {
            for (row, to) in plane.chunks_exact(side).zip(dots.chunks_exact_mut(side * 4)) {
                let mut was = 0u8;
                for (v, dot) in row.iter().zip(to.as_chunks_mut::<4>().0) {
                    was = was.wrapping_add(*v);
                    dot[k] = was;
                }
            }
        }
        Some(Picture { side: side as u32, each: f32::from_le_bytes(*each), dots })
    }
}
