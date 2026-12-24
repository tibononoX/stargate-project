//! The land's rules by eights, in a page's engine: the same test as the computer's (world/tests/rules.rs), run by tools/eights.mjs.
//! On a computer it is empty.
#![cfg(target_arch = "wasm32")]
#![allow(unsafe_code)]

#[path = "../../world/tests/common/mod.rs"]
mod common;

use base::bytemuck;
use base::num::*;
use common::{Point, eight, eights, one, points};
use world::given::{Lattices, World_};
use world::land;

const LIVING: &[u8] = include_bytes!("../../world/tests/given/living.bin");
const AIRLESS: &[u8] = include_bytes!("../../world/tests/given/airless.bin");

pub struct Here {
    world: World_,
    lattices: Lattices,
    all: Vec<Point>,
}
/// A living world, the same with its mountains' ranges, or an airless one; `n` places of it.
#[unsafe(no_mangle)]
pub extern "C" fn made(kind: u32, n: u32) -> *mut Here {
    // (Written before a world's trees were told in its block: 208 bytes of it.)
    let (w, l) = if kind == 2 { AIRLESS } else { LIVING }.split_at(208);
    let mut world: World_ = as_far(w);
    if kind == 1 {
        (world.ranges_, world.gullies_, world.spurs_) = (world::numbers::RANGES as f32, 1.0, world::numbers::SPURS as f32);
    }
    let all = points(&world, n as usize);
    Box::into_raw(Box::new(Here { world, lattices: bytemuck::pod_read_unaligned(l), all }))
}
fn of<'a>(h: *const Here) -> &'a Here {
    // SAFETY: what `made` gave, never let go of.
    unsafe { &*h }
}
/// How many of its places are not the same to the bit, one at a time and by eights, seen so many m at a time.
#[unsafe(no_mangle)]
pub extern "C" fn apart(h: *const Here, px: f32) -> u32 {
    let h = of(h);
    let one = |p: &Point| one(&h.world, &h.lattices, p, px).map(f32::to_bits);
    let differ = |p: &[Point]| eights(&h.world, &h.lattices, p, px).iter().zip(p).filter(|(e, p)| e.map(f32::to_bits) != one(p)).count();
    h.all.chunks_exact(8).map(differ).sum::<usize>() as u32
}
/// Its relief, or its craters, at each place, summed: to be timed.
#[unsafe(no_mangle)]
pub extern "C" fn worked(h: *const Here, craters: u32, by_eights: u32) -> f32 {
    let Here { world: w, lattices: l, all } = of(h);
    let on = M8::all(true);
    match (craters, by_eights) {
        (0, 0) => all.iter().map(|p| land::one::State::new(w, l).reliefHere(p.q, p.land, p.over, p.climate, 2.0, 6.0, p.up, p.lies)).sum(),
        (_, 0) => all.iter().map(|p| land::one::State::new(w, l).cratersHere(p.q, p.up, p.over, 2.0, 7)).sum(),
        (0, _) => sum(all, |p| {
            land::eight::State::new(w, l).reliefHere(
                on,
                eight(p, |p| p.q),
                eight(p, |p| p.land),
                eight(p, |p| p.over),
                eight(p, |p| p.climate),
                2.0,
                6.0,
                eight(p, |p| p.up),
                eight(p, |p| p.lies),
            )
        }),
        _ => sum(all, |p| land::eight::State::new(w, l).cratersHere(on, eight(p, |p| p.q), eight(p, |p| p.up), eight(p, |p| p.over), 2.0, 7)),
    }
}
fn sum(all: &[Point], f: impl Fn(&[Point]) -> F8) -> f32 {
    all.chunks_exact(8).map(|p| f(p).array().iter().sum::<f32>()).sum()
}

/// Each word of the eights (`base::num`) against the same of one, over numbers of any bits: how many answers differ; two that are no number are the same.
#[unsafe(no_mangle)]
pub extern "C" fn words(rounds: u32) -> u32 {
    let mut seed = 0x9e37_79b9_u32;
    let mut any = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    const EDGES: [f32; 12] = [0.0, -0.0, 1.0, -1.0, 0.5, f32::INFINITY, f32::NEG_INFINITY, f32::NAN, 2_147_483_648.0, -2_147_483_648.0, f32::MIN_POSITIVE, 1.0e-42];
    let mut wrong = 0;
    for _ in 0..rounds {
        let bits: [[u32; 8]; 2] = core::array::from_fn(|_| {
            core::array::from_fn(|_| match any() % 4 {
                0 => EDGES[any() as usize % EDGES.len()].to_bits(),
                1 => ((any() as f32 / 65_536.0) - 32_768.0).to_bits(),
                _ => any(),
            })
        });
        let [a, b] = bits.map(|b| b.map(f32::from_bits));
        let (x, y) = (F8::of(a), F8::of(b));
        let mut real = |e: F8, o: fn(f32, f32) -> f32| {
            wrong += e.array().iter().zip(0..8).filter(|(e, k)| e.to_bits() != o(a[*k], b[*k]).to_bits() && !(e.is_nan() && o(a[*k], b[*k]).is_nan())).count()
        };
        real(x + y, |a, b| a + b);
        real(x - y, |a, b| a - b);
        real(x * y, |a, b| a * b);
        real(x / y, |a, b| a / b);
        real(-x, |a, _| -a);
        real(x.least(y), Real::least);
        real(x.most(y), Real::most);
        real(x.floor(), |a, _| a.down());
        real(Real::root(x), |a, _| Real::root(a));
        real(x.abs(), |a, _| a.size());
        let mut mask = |e: M8, o: fn(f32, f32) -> bool| {
            let (each, all): ([bool; 8], u8) = (core::array::from_fn(|k| o(a[k], b[k])), e.bits());
            wrong += (0..8).filter(|k| (all >> k & 1 == 1) != each[*k]).count() + usize::from(e.any() != each.contains(&true)) + usize::from(e.every() == each.contains(&false));
            wrong += usize::from(M8::of(each).bits() != all) + usize::from((!e).bits() != !all);
            wrong += e.f32(x, y).array().iter().enumerate().filter(|(k, v)| v.to_bits() != if each[*k] { a[*k] } else { b[*k] }.to_bits()).count();
        };
        mask(x.lt(y), |a, b| a < b);
        mask(x.le(y), |a, b| a <= b);
        mask(x.eq(y), |a, b| a == b);
        mask(x.ne(y), |a, b| a != b);
        let (i, j) = (I8::of(bits[0].map(u32::cast_signed)), I8::of(bits[1].map(u32::cast_signed)));
        let (u, v) = (U8::of(bits[0]), U8::of(bits[1]));
        let mut whole = |e: U8, o: fn(u32, u32) -> u32| wrong += e.array().iter().zip(0..8).filter(|(e, k)| **e != o(bits[0][*k], bits[1][*k])).count();
        fn s(v: u32) -> i32 {
            v.cast_signed()
        }
        whole(x.to_i32().to_u32(), |a, _| (f32::from_bits(a) as i32).cast_unsigned());
        whole(i.to_f32().bits_u32(), |a, _| (s(a) as f32).to_bits());
        whole(u.real().bits_u32(), |a, _| (a as f32).to_bits());
        whole((i + j).to_u32(), u32::wrapping_add);
        whole(u - v, u32::wrapping_sub);
        whole((i * j).to_u32(), u32::wrapping_mul);
        whole((-i).to_u32(), |a, _| a.wrapping_neg());
        whole((u & v) | (u ^ v), |a, b| a | b);
        whole(i.least(j).to_u32(), |a, b| s(a).min(s(b)).cast_unsigned());
        whole(i.most(j).to_u32(), |a, b| s(a).max(s(b)).cast_unsigned());
        whole(u.least(v), u32::min);
        whole(u.most(v), u32::max);
        whole(i.lt(j).u32(u, v), |a, b| if s(a) < s(b) { a } else { b });
        whole(u.below(v).u32(u, v), u32::min);
        // (By its own each, by one same number, by more than there are.)
        let (few, one) = (v & U8::all(31), U8::all(bits[1][0] % 34));
        whole(u << few, |a, b| a << (b & 31));
        whole(u >> few, |a, b| a >> (b & 31));
        whole((i >> few).to_u32(), |a, b| (s(a) >> (b & 31)).cast_unsigned());
        let by = bits[1][0] % 34;
        let mut same = |e: U8, o: &dyn Fn(u32) -> u32| wrong += e.array().iter().zip(bits[0]).filter(|(e, a)| **e != o(*a)).count();
        same(u << one, &|a| a.checked_shl(by).unwrap_or(0));
        same(u >> one, &|a| a.checked_shr(by).unwrap_or(0));
        same((i << one).to_u32(), &|a| a.checked_shl(by).unwrap_or(0));
        same((i >> one).to_u32(), &|a| (s(a) >> by.min(31)).cast_unsigned());
    }
    wrong as u32
}
