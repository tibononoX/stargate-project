#![allow(unsafe_code)]

use super::{M8, Pick, Real, Wide};
use core::ops::{Add, BitAnd, BitOr, BitXor, Div, Mul, Neg, Not, Shl, Shr, Sub};

macro_rules! vector {
    ($v:ident $n:literal $($f:ident)*) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        #[repr(C)]
        pub struct $v<T> { $(pub $f: T),* }
        impl<T> $v<T> {
            #[inline(always)]
            pub fn new($($f: T),*) -> $v<T> { $v { $($f),* } }
            #[inline(always)]
            pub fn map<R>(self, f: impl Fn(T) -> R) -> $v<R> { $v { $($f: f(self.$f)),* } }
            #[inline(always)]
            pub fn with<U, R>(self, o: $v<U>, f: impl Fn(T, U) -> R) -> $v<R> { $v { $($f: f(self.$f, o.$f)),* } }
        }
        impl<T: Copy> $v<T> {
            #[inline(always)]
            pub fn all(v: T) -> $v<T> { $v { $($f: v),* } }
        }
        vector!(@ops $v Add add, Sub sub, Mul mul, Div div, BitAnd bitand, BitOr bitor, BitXor bitxor, Shl shl, Shr shr);
        impl<T: Neg<Output = T>> Neg for $v<T> {
            type Output = $v<T>;
            #[inline(always)]
            fn neg(self) -> $v<T> { self.map(|a| -a) }
        }
        impl<T: Not<Output = T>> Not for $v<T> {
            type Output = $v<T>;
            #[inline(always)]
            fn not(self) -> $v<T> { self.map(|a| !a) }
        }
        impl<T: Copy> Pick<$v<T>> for M8 where M8: Pick<T> {
            #[inline(always)]
            fn pick(self, yes: $v<T>, no: $v<T>) -> $v<T> { yes.with(no, |a, b| self.pick(a, b)) }
        }
        impl<T: Wide + Copy> Wide for $v<T> {
            type W = $v<T::W>;
            #[inline(always)]
            fn wide(self) -> $v<T::W> { self.map(T::wide) }
            #[inline(always)]
            fn lanes(f: impl Fn(usize) -> $v<T>) -> $v<T::W> { $v { $($f: T::lanes(|k| f(k).$f)),* } }
        }
        impl<T> From<[T; $n]> for $v<T> {
            #[inline(always)]
            fn from([$($f),*]: [T; $n]) -> $v<T> { $v { $($f),* } }
        }
        impl<T> $v<T> {
            #[inline(always)]
            pub fn array(self) -> [T; $n] { [$(self.$f),*] }
        }
    };
    (@ops $v:ident $($op:ident $f:ident),*) => { $(
        impl<T: $op<U>, U> $op<$v<U>> for $v<T> {
            type Output = $v<T::Output>;
            #[inline(always)]
            fn $f(self, o: $v<U>) -> $v<T::Output> { self.with(o, |a, b| a.$f(b)) }
        }
    )* };
}
vector!(V2 2 x y);
vector!(V3 3 x y z);
vector!(V4 4 x y z w);

/// Three numbers as a block has them, a hole after.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Pad<T = f32> {
    pub v: V3<T>,
    pub pad: f32,
}
macro_rules! plain {
    ($($v:ident)*) => { $(
        // SAFETY: numbers of one kind, one after another, nothing between.
        unsafe impl<T: bytemuck::Zeroable> bytemuck::Zeroable for $v<T> {}
        // SAFETY: the same.
        unsafe impl<T: bytemuck::Pod> bytemuck::Pod for $v<T> {}
    )* };
}
plain!(V2 V3 V4);
// SAFETY: numbers of four bytes, one after another.
unsafe impl bytemuck::Pod for Pad {}
// SAFETY: the same.
unsafe impl bytemuck::Zeroable for Pad {}
// SAFETY: the same.
unsafe impl bytemuck::Pod for Pad<i32> {}
// SAFETY: the same.
unsafe impl bytemuck::Zeroable for Pad<i32> {}

impl<T> From<V3<T>> for Pad<T> {
    fn from(v: V3<T>) -> Pad<T> {
        Pad { v, pad: 0.0 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct M3<T> {
    pub c: [V3<T>; 3],
}
#[inline(always)]
pub fn m3(m: &[Pad; 3]) -> M3<f32> {
    M3 { c: m.map(|p| p.v) }
}
impl<T: Real> M3<T> {
    #[inline(always)]
    pub fn new(a: V3<T>, b: V3<T>, c: V3<T>) -> M3<T> {
        M3 { c: [a, b, c] }
    }
    #[inline(always)]
    pub fn scaled(self, k: T) -> M3<T> {
        M3 { c: self.c.map(|c| c * V3::all(k)) }
    }
}
impl<T: Real> Add for M3<T> {
    type Output = M3<T>;
    #[inline(always)]
    fn add(self, o: M3<T>) -> M3<T> {
        M3 { c: core::array::from_fn(|k| self.c[k] + o.c[k]) }
    }
}
impl<T: Real> Mul<V3<T>> for M3<T> {
    type Output = V3<T>;
    #[inline(always)]
    fn mul(self, v: V3<T>) -> V3<T> {
        self.c[0] * V3::all(v.x) + self.c[1] * V3::all(v.y) + self.c[2] * V3::all(v.z)
    }
}
impl<T: Real> Mul<M3<T>> for V3<T> {
    type Output = V3<T>;
    #[inline(always)]
    fn mul(self, m: M3<T>) -> V3<T> {
        V3 { x: dot(self, m.c[0]), y: dot(self, m.c[1]), z: dot(self, m.c[2]) }
    }
}
impl<T: Real> Mul for M3<T> {
    type Output = M3<T>;
    #[inline(always)]
    fn mul(self, o: M3<T>) -> M3<T> {
        M3 { c: o.c.map(|c| self * c) }
    }
}
impl<T: Copy> Pick<M3<T>> for M8
where
    M8: Pick<T>,
{
    #[inline(always)]
    fn pick(self, yes: M3<T>, no: M3<T>) -> M3<T> {
        M3 { c: <M8 as Pick<[V3<T>; 3]>>::pick(self, yes.c, no.c) }
    }
}
impl<T: Wide + Copy> Wide for M3<T> {
    type W = M3<T::W>;
    #[inline(always)]
    fn wide(self) -> M3<T::W> {
        M3 { c: self.c.map(V3::wide) }
    }
    #[inline(always)]
    fn lanes(f: impl Fn(usize) -> M3<T>) -> M3<T::W> {
        M3 { c: core::array::from_fn(|n| V3::lanes(|k| f(k).c[n])) }
    }
}
#[inline(always)]
pub fn transpose<T: Real>(m: M3<T>) -> M3<T> {
    let [a, b, c] = m.c;
    M3 { c: [V3 { x: a.x, y: b.x, z: c.x }, V3 { x: a.y, y: b.y, z: c.y }, V3 { x: a.z, y: b.z, z: c.z }] }
}

pub trait Dot<T> {
    fn dot(self, o: Self) -> T;
}
impl<T: Real> Dot<T> for V2<T> {
    #[inline(always)]
    fn dot(self, o: V2<T>) -> T {
        self.x * o.x + self.y * o.y
    }
}
impl<T: Real> Dot<T> for V3<T> {
    #[inline(always)]
    fn dot(self, o: V3<T>) -> T {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
}
impl<T: Real> Dot<T> for V4<T> {
    #[inline(always)]
    fn dot(self, o: V4<T>) -> T {
        self.x * o.x + self.y * o.y + self.z * o.z + self.w * o.w
    }
}
#[inline(always)]
pub fn dot<T: Real, V: Dot<T>>(a: V, b: V) -> T {
    a.dot(b)
}
#[inline(always)]
pub fn length<T: Real, V: Dot<T> + Copy>(a: V) -> T {
    dot(a, a).root()
}
#[inline(always)]
pub fn length2<T: Real, V: Dot<T> + Copy>(a: V) -> T {
    dot(a, a)
}
#[inline(always)]
pub fn normalize<T: Real>(a: V3<T>) -> V3<T> {
    let k = length(a);
    a.map(|v| v / k)
}
#[inline(always)]
pub fn cross<T: Real>(a: V3<T>, b: V3<T>) -> V3<T> {
    V3 { x: a.y * b.z - a.z * b.y, y: a.z * b.x - a.x * b.z, z: a.x * b.y - a.y * b.x }
}

/// A part by its number, as the card's vectors have them.
macro_rules! parts {
    ($($v:ident $n:expr;)*) => { $(
        impl<T> core::ops::Deref for $v<T> {
            type Target = [T];
            #[inline(always)]
            fn deref(&self) -> &[T] {
                // SAFETY: so many of one type, one after another, nothing between (repr C).
                unsafe { core::slice::from_raw_parts(core::ptr::from_ref(self).cast(), $n) }
            }
        }
        impl<T> core::ops::DerefMut for $v<T> {
            #[inline(always)]
            fn deref_mut(&mut self) -> &mut [T] {
                // SAFETY: as above.
                unsafe { core::slice::from_raw_parts_mut(core::ptr::from_mut(self).cast(), $n) }
            }
        }
    )* };
}
parts!(V2 2; V3 3; V4 4;);
