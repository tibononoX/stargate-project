#![allow(unsafe_code)]

use core::alloc::Layout;
use core::cell::{Cell, RefCell};
use core::ptr::NonNull;

const ALIGN: usize = 64;

struct Chunk {
    at: NonNull<u8>,
    size: usize,
}
impl Chunk {
    fn layout(size: usize) -> Layout {
        Layout::from_size_align(size, ALIGN).unwrap_or(Layout::new::<u8>())
    }
    fn new(size: usize) -> Chunk {
        let size = size.max(ALIGN);
        // SAFETY: never of no size.
        let at = unsafe { std::alloc::alloc(Chunk::layout(size)) };
        Chunk { at: NonNull::new(at).unwrap_or_else(|| std::alloc::handle_alloc_error(Chunk::layout(size))), size }
    }
}
// SAFETY: its memory is its own, given back by whoever has it last; an arena cannot pass to another thread while a list of it is lent. (A world is made on
// one thread, played on another: `desk::coming`.)
unsafe impl Send for Chunk {}
impl Drop for Chunk {
    fn drop(&mut self) {
        // SAFETY: asked for with this very layout, and given back once.
        unsafe { std::alloc::dealloc(self.at.as_ptr(), Chunk::layout(self.size)) }
    }
}

/// A frame's own memory: lists asked for as it goes, all let go at once. It asks the computer for more only when a frame needs more than any before.
pub struct Arena {
    main: Chunk,
    used: Cell<usize>,
    more: RefCell<Vec<Chunk>>,
    wanted: Cell<usize>,
}

impl Arena {
    pub fn new(bytes: usize) -> Arena {
        Arena { main: Chunk::new(bytes), used: Cell::new(0), more: RefCell::new(Vec::new()), wanted: Cell::new(0) }
    }

    /// A list of so many, made by their places.
    #[allow(clippy::mut_from_ref)]
    pub fn list<T: Copy>(&self, n: usize, f: impl Fn(usize) -> T) -> &mut [T] {
        const { assert!(align_of::<T>() <= ALIGN) };
        let at = self.room(n * size_of::<T>(), align_of::<T>()).cast::<T>();
        for k in 0..n {
            // SAFETY: room was made for n of them, so aligned, and nobody else has it until `empty`, which asks for the arena alone.
            unsafe { at.add(k).write(f(k)) };
        }
        // SAFETY: as above, all n of them written.
        unsafe { core::slice::from_raw_parts_mut(at.as_ptr(), n) }
    }

    fn room(&self, bytes: usize, align: usize) -> NonNull<u8> {
        let from = self.used.get().next_multiple_of(align);
        self.wanted.set(self.wanted.get() + bytes + align);
        if from + bytes <= self.main.size {
            self.used.set(from + bytes);
            // SAFETY: within the chunk.
            return unsafe { self.main.at.add(from) };
        }
        let chunk = Chunk::new(bytes);
        let at = chunk.at;
        self.more.borrow_mut().push(chunk);
        at
    }

    /// All of it let go; the next frame has room for as much as this one took.
    pub fn empty(&mut self) {
        if !self.more.get_mut().is_empty() {
            self.more.get_mut().clear();
            self.main = Chunk::new(self.wanted.get().next_power_of_two());
        }
        self.used.set(0);
        self.wanted.set(0);
    }
    pub fn size(&self) -> usize {
        self.main.size
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_grows_once_and_no_more() {
        let mut a = Arena::new(128);
        for _ in 0..3 {
            let (x, y) = (a.list(100, |k| k as u64), a.list(3, |k| k as f32));
            assert_eq!((x.iter().sum::<u64>(), y[2]), (4950, 2.0));
            x[0] = 7;
            assert_eq!(y[0], 0.0);
            a.empty();
        }
        let size = a.size();
        let at = a.list(100, |_| 0u64).as_ptr();
        a.empty();
        assert_eq!((a.size(), a.list(100, |_| 1u64).as_ptr()), (size, at));
    }
}
