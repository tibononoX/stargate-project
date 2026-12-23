// A list put in order as the browser's `sort` does it (V8's, after Python's: runs found, short ones filled by halving, runs merged, galloping where one side
// keeps winning), asking the same pairs in the same order. Needed where what is asked draws from a seed's numbers at each asking: another way of sorting
// would draw otherwise, and leave another order.

/// What is asked of two: whether the first goes before the second.
pub(crate) type Before<'a, T> = &'a mut dyn FnMut(&T, &T) -> bool;

struct Sorting<'a, T> {
    a: Vec<T>,
    before: Before<'a, T>,
    /// The runs waiting to be merged: where each begins, how long it is.
    runs: Vec<(usize, usize)>,
    min_gallop: usize,
}
const GALLOP: usize = 7;

pub(crate) fn sorted<T: Copy>(list: Vec<T>, before: Before<T>) -> Vec<T> {
    let n = list.len();
    if n < 2 {
        return list;
    }
    let mut s = Sorting { a: list, before, runs: Vec::new(), min_gallop: GALLOP };
    let (mut low, mut left) = (0, n);
    let least = {
        let (mut n, mut r) = (n, 0);
        while n >= 64 {
            r |= n & 1;
            n >>= 1;
        }
        n + r
    };
    while left != 0 {
        let mut run = s.run(low, low + left);
        if run < least {
            let forced = least.min(left);
            s.inserted(low, low + run, low + forced);
            run = forced;
        }
        s.runs.push((low, run));
        s.collapse();
        low += run;
        left -= run;
    }
    while s.runs.len() > 1 {
        let mut n = s.runs.len() - 2;
        if n > 0 && s.runs[n - 1].1 < s.runs[n + 1].1 {
            n -= 1;
        }
        s.merge_at(n);
    }
    s.a
}

impl<T: Copy> Sorting<'_, T> {
    fn lt(&mut self, x: T, y: T) -> bool {
        (self.before)(&x, &y)
    }
    /// The run that begins at `low`: how long; a falling one turned round.
    fn run(&mut self, from: usize, high: usize) -> usize {
        let low = from + 1;
        if low == high {
            return 1;
        }
        let mut long = 2;
        let falling = self.lt(self.a[low], self.a[low - 1]);
        let mut last = self.a[low];
        for at in low + 1..high {
            let now = self.a[at];
            if self.lt(now, last) != falling {
                break;
            }
            last = now;
            long += 1;
        }
        if falling {
            self.a[from..from + long].reverse();
        }
        long
    }
    fn inserted(&mut self, low: usize, start: usize, high: usize) {
        for start in (if low == start { start + 1 } else { start })..high {
            let (mut left, mut right) = (low, start);
            let pivot = self.a[right];
            while left < right {
                let mid = left + ((right - left) >> 1);
                if self.lt(pivot, self.a[mid]) {
                    right = mid;
                } else {
                    left = mid + 1;
                }
            }
            self.a.copy_within(left..start, left + 1);
            self.a[left] = pivot;
        }
    }
    fn collapse(&mut self) {
        let long = |s: &Self, k: usize| s.runs[k].1;
        let held = |s: &Self, n: usize| n < 2 || long(s, n - 2) > long(s, n - 1) + long(s, n);
        while self.runs.len() > 1 {
            let mut n = self.runs.len() - 2;
            if !held(self, n + 1) || !held(self, n) {
                if n > 0 && long(self, n - 1) < long(self, n + 1) {
                    n -= 1;
                }
                self.merge_at(n);
            } else if long(self, n) <= long(self, n + 1) {
                self.merge_at(n);
            } else {
                break;
            }
        }
    }
    fn merge_at(&mut self, i: usize) {
        let ((mut base_a, mut long_a), (base_b, mut long_b)) = (self.runs[i], self.runs[i + 1]);
        self.runs[i].1 = long_a + long_b;
        self.runs.remove(i + 1);
        // Where does b start in a? Where does a end in b?
        let all = self.a.clone();
        let k = self.gallop_right(&all, self.a[base_b], base_a, long_a, 0);
        (base_a, long_a) = (base_a + k, long_a - k);
        if long_a == 0 {
            return;
        }
        long_b = self.gallop_left(&all, self.a[base_a + long_a - 1], base_b, long_b, long_b - 1);
        if long_b == 0 {
            return;
        }
        if long_a <= long_b { self.merge_low(base_a, long_a, base_b, long_b) } else { self.merge_high(base_a, long_a, base_b, long_b) }
    }
    /// Where `key` goes in a sorted stretch, before any equal to it.
    fn gallop_left(&mut self, of: &[T], key: T, base: usize, long: usize, hint: usize) -> usize {
        let (mut last, mut offset) = (0, 1);
        if self.lt(of[base + hint], key) {
            let most = long - hint;
            while offset < most {
                if !self.lt(of[base + hint + offset], key) {
                    break;
                }
                (last, offset) = (offset, (offset << 1) + 1);
            }
            offset = offset.min(most);
            (last, offset) = (last + hint + 1, offset + hint);
        } else {
            let most = hint + 1;
            while offset < most {
                if self.lt(of[base + hint - offset], key) {
                    break;
                }
                (last, offset) = (offset, (offset << 1) + 1);
            }
            offset = offset.min(most);
            // (One past `hint - offset`, which may be one before the first.)
            (last, offset) = (hint + 1 - offset, hint - last);
        }
        while last < offset {
            let m = last + ((offset - last) >> 1);
            if self.lt(of[base + m], key) {
                last = m + 1;
            } else {
                offset = m;
            }
        }
        offset
    }
    /// The same, after any equal to it.
    fn gallop_right(&mut self, of: &[T], key: T, base: usize, long: usize, hint: usize) -> usize {
        let (mut last, mut offset) = (0, 1);
        if self.lt(key, of[base + hint]) {
            let most = hint + 1;
            while offset < most {
                if !self.lt(key, of[base + hint - offset]) {
                    break;
                }
                (last, offset) = (offset, (offset << 1) + 1);
            }
            offset = offset.min(most);
            (last, offset) = (hint + 1 - offset, hint - last);
        } else {
            let most = long - hint;
            while offset < most {
                if self.lt(key, of[base + hint + offset]) {
                    break;
                }
                (last, offset) = (offset, (offset << 1) + 1);
            }
            offset = offset.min(most);
            (last, offset) = (last + hint + 1, offset + hint);
        }
        while last < offset {
            let m = last + ((offset - last) >> 1);
            if self.lt(key, of[base + m]) {
                offset = m;
            } else {
                last = m + 1;
            }
        }
        offset
    }
    fn merge_low(&mut self, base_a: usize, mut long_a: usize, base_b: usize, mut long_b: usize) {
        let temp: Vec<T> = self.a[base_a..base_a + long_a].to_vec();
        let (mut dest, mut at_temp, mut at_b) = (base_a, 0, base_b);
        let put = |a: &mut Vec<T>, dest: &mut usize, v: T| {
            a[*dest] = v;
            *dest += 1;
        };
        let v = self.a[at_b];
        put(&mut self.a, &mut dest, v);
        at_b += 1;
        long_b -= 1;
        // (How it ends: all of b placed, what is left of a after it; or one of a left, which goes last.)
        let ends_b = 'merge: {
            if long_b == 0 || long_a == 1 {
                break 'merge long_b != 0;
            }
            let mut min_gallop = self.min_gallop;
            loop {
                let (mut wins_a, mut wins_b) = (0, 0);
                loop {
                    if self.lt(self.a[at_b], temp[at_temp]) {
                        let v = self.a[at_b];
                        put(&mut self.a, &mut dest, v);
                        (at_b, wins_b, long_b, wins_a) = (at_b + 1, wins_b + 1, long_b - 1, 0);
                        if long_b == 0 {
                            break 'merge false;
                        }
                        if wins_b >= min_gallop {
                            break;
                        }
                    } else {
                        put(&mut self.a, &mut dest, temp[at_temp]);
                        (at_temp, wins_a, long_a, wins_b) = (at_temp + 1, wins_a + 1, long_a - 1, 0);
                        if long_a == 1 {
                            break 'merge true;
                        }
                        if wins_a >= min_gallop {
                            break;
                        }
                    }
                }
                min_gallop += 1;
                let mut first = true;
                while wins_a >= GALLOP || wins_b >= GALLOP || first {
                    first = false;
                    min_gallop = 1.max(min_gallop - 1);
                    self.min_gallop = min_gallop;
                    wins_a = self.gallop_right(&temp, self.a[at_b], at_temp, long_a, 0);
                    if wins_a > 0 {
                        self.a[dest..dest + wins_a].copy_from_slice(&temp[at_temp..at_temp + wins_a]);
                        (dest, at_temp, long_a) = (dest + wins_a, at_temp + wins_a, long_a - wins_a);
                        if long_a == 1 {
                            break 'merge true;
                        }
                        if long_a == 0 {
                            break 'merge false;
                        }
                    }
                    let v = self.a[at_b];
                    put(&mut self.a, &mut dest, v);
                    at_b += 1;
                    long_b -= 1;
                    if long_b == 0 {
                        break 'merge false;
                    }
                    let all = self.a.clone();
                    wins_b = self.gallop_left(&all, temp[at_temp], at_b, long_b, 0);
                    if wins_b > 0 {
                        self.a.copy_within(at_b..at_b + wins_b, dest);
                        (dest, at_b, long_b) = (dest + wins_b, at_b + wins_b, long_b - wins_b);
                        if long_b == 0 {
                            break 'merge false;
                        }
                    }
                    put(&mut self.a, &mut dest, temp[at_temp]);
                    at_temp += 1;
                    long_a -= 1;
                    if long_a == 1 {
                        break 'merge true;
                    }
                }
                min_gallop += 1;
                self.min_gallop = min_gallop;
            }
        };
        if ends_b {
            self.a.copy_within(at_b..at_b + long_b, dest);
            self.a[dest + long_b] = temp[at_temp];
        } else if long_a > 0 {
            self.a[dest..dest + long_a].copy_from_slice(&temp[at_temp..at_temp + long_a]);
        }
    }
    fn merge_high(&mut self, base_a: usize, mut long_a: usize, base_b: usize, mut long_b: usize) {
        let temp: Vec<T> = self.a[base_b..base_b + long_b].to_vec();
        // (One past each place, so that none goes under 0.)
        let (mut dest, mut at_temp, mut at_a) = (base_b + long_b, long_b, base_a + long_a);
        let put = |a: &mut Vec<T>, dest: &mut usize, v: T| {
            *dest -= 1;
            a[*dest] = v;
        };
        at_a -= 1;
        let v = self.a[at_a];
        put(&mut self.a, &mut dest, v);
        long_a -= 1;
        let ends_a = 'merge: {
            if long_a == 0 || long_b == 1 {
                break 'merge long_a != 0;
            }
            let mut min_gallop = self.min_gallop;
            loop {
                let (mut wins_a, mut wins_b) = (0, 0);
                loop {
                    if self.lt(temp[at_temp - 1], self.a[at_a - 1]) {
                        at_a -= 1;
                        let v = self.a[at_a];
                        put(&mut self.a, &mut dest, v);
                        (wins_a, long_a, wins_b) = (wins_a + 1, long_a - 1, 0);
                        if long_a == 0 {
                            break 'merge false;
                        }
                        if wins_a >= min_gallop {
                            break;
                        }
                    } else {
                        at_temp -= 1;
                        put(&mut self.a, &mut dest, temp[at_temp]);
                        (wins_b, long_b, wins_a) = (wins_b + 1, long_b - 1, 0);
                        if long_b == 1 {
                            break 'merge true;
                        }
                        if wins_b >= min_gallop {
                            break;
                        }
                    }
                }
                min_gallop += 1;
                let mut first = true;
                while wins_a >= GALLOP || wins_b >= GALLOP || first {
                    first = false;
                    min_gallop = 1.max(min_gallop - 1);
                    self.min_gallop = min_gallop;
                    let all = self.a.clone();
                    let k = self.gallop_right(&all, temp[at_temp - 1], base_a, long_a, long_a - 1);
                    wins_a = long_a - k;
                    if wins_a > 0 {
                        (dest, at_a) = (dest - wins_a, at_a - wins_a);
                        self.a.copy_within(at_a..at_a + wins_a, dest);
                        long_a -= wins_a;
                        if long_a == 0 {
                            break 'merge false;
                        }
                    }
                    at_temp -= 1;
                    put(&mut self.a, &mut dest, temp[at_temp]);
                    long_b -= 1;
                    if long_b == 1 {
                        break 'merge true;
                    }
                    let k = self.gallop_left(&temp, self.a[at_a - 1], 0, long_b, long_b - 1);
                    wins_b = long_b - k;
                    if wins_b > 0 {
                        (dest, at_temp) = (dest - wins_b, at_temp - wins_b);
                        self.a[dest..dest + wins_b].copy_from_slice(&temp[at_temp..at_temp + wins_b]);
                        long_b -= wins_b;
                        if long_b == 1 {
                            break 'merge true;
                        }
                        if long_b == 0 {
                            break 'merge false;
                        }
                    }
                    at_a -= 1;
                    let v = self.a[at_a];
                    put(&mut self.a, &mut dest, v);
                    long_a -= 1;
                    if long_a == 0 {
                        break 'merge false;
                    }
                }
                min_gallop += 1;
                self.min_gallop = min_gallop;
            }
        };
        if ends_a {
            // (The first of b goes at the front of what is merged.)
            (dest, at_a) = (dest - long_a, at_a - long_a);
            self.a.copy_within(at_a..at_a + long_a, dest);
            self.a[dest - 1] = temp[at_temp - 1];
        } else if long_b > 0 {
            self.a[dest - long_b..dest].copy_from_slice(&temp[..long_b]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::sorted;

    #[test]
    fn any_list_comes_out_in_order() {
        let mut seed = 7u32;
        let mut next = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            seed >> 8
        };
        for long in [0, 1, 2, 3, 17, 63, 64, 65, 200, 1000, 5000] {
            for shape in 0..4 {
                let list: Vec<u32> = (0..long)
                    .map(|k| {
                        if shape == 0 {
                            next()
                        } else if shape == 1 {
                            k / 7
                        } else if shape == 2 {
                            9000 - k
                        } else {
                            (k % 97) * 13 + next() % 40
                        }
                    })
                    .collect();
                let mut by_ours = list.clone();
                by_ours.sort();
                assert_eq!(sorted(list, &mut |a, b| a < b), by_ours, "{long} of shape {shape}");
            }
        }
    }
}
