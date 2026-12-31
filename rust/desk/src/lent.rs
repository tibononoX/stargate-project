//! A part of a thing taken out while something else has it and all the rest of that thing, then put back.
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

/// `part` of `of`, lent to `act` with all else of it; put back also where that stops short: a frame whose card is lost in the middle of it is left there and
/// all is made again (`window/lost.rs`), and the gate or the ship would be gone from then on.
pub(crate) fn lent<F, T: Default, R>(of: &mut F, part: fn(&mut F) -> &mut T, act: impl FnOnce(&mut F, &mut T) -> R) -> R {
    let mut out = std::mem::take(part(of));
    let done = catch_unwind(AssertUnwindSafe(|| act(of, &mut out)));
    *part(of) = out;
    done.unwrap_or_else(|why| resume_unwind(why))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_lent_is_put_back_however_it_ends() {
        let mut of = (vec![1], 0);
        lent(&mut of, |f| &mut f.0, |f, v| (f.1, _) = (f.0.len() + 5, v.push(2)));
        assert_eq!(of, (vec![1, 2], 5));
        let left = catch_unwind(AssertUnwindSafe(|| lent(&mut of, |f| &mut f.0, |_, _| resume_unwind(Box::new("left there")))));
        assert!(left.is_err() && of.0 == [1, 2]);
    }
}
