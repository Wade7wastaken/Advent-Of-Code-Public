use std::ops::{Add, Range as RustRange, RangeInclusive as RustInclusiveRange, Sub};

use num::One;

/// Trait for any ranged data structure.
pub trait Ranged: Copy {
    type T: Copy;

    /// Returns whether the range is empty.
    #[must_use]
    fn is_empty(self) -> bool;

    /// Returns whether the range contains a value.
    #[must_use]
    fn contains(self, x: Self::T) -> bool;

    /// Returns whether or not this range completely covers another range. In
    /// other words, everything in r is also in self.
    #[must_use]
    fn covers(self, r: Self) -> bool;

    /// Returns whether this range overlaps with another range. In other words,
    /// r and self have a common value.
    #[must_use]
    fn overlaps(self, r: Self) -> bool;

    /// Returns whether this range touches another range. Touching ranges don't
    /// necessarily have common values, but there are no values between them.
    #[must_use]
    fn touches(self, r: Self) -> bool
    where
        Self::T: Add<Output = Self::T> + One;

    /// Returns the union of two ranges. If the ranges don't touch, None is
    /// returned.
    #[must_use]
    fn union(self, r: Self) -> Option<Self>
    where
        Self::T: Ord + Add<Output = Self::T> + One;

    /// Combines two ranges and fills in the space between them, if any.
    #[must_use]
    fn combine(self, r: Self) -> Self
    where
        Self::T: Ord;

    /// Returns the intersection of two ranges. If the ranges don't overlap,
    /// None is returned.
    #[must_use]
    fn intersection(self, r: Self) -> Option<Self>
    where
        Self::T: Ord;

    /// Removes a range from this range.
    #[must_use]
    fn remove(self, other: Self) -> RangeRemoval<Self>
    where
        Self::T: Add<Output = Self::T> + Sub<Output = Self::T> + One;
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RangeRemoval<R: Ranged> {
    Covered,     // other completely covered self
    Missed(R),   // other did not overlap self
    Leaked(R),   // other's endpoints aligned with self's
    Split(R, R), // other was completely inside self, and split self into two ordered pieces
}

impl<R: Ranged> RangeRemoval<R> {
    pub fn into_vec(self) -> Vec<R> {
        match self {
            Self::Covered => vec![],
            Self::Missed(range) | Self::Leaked(range) => vec![range],
            Self::Split(lower, upper) => vec![lower, upper],
        }
    }

    // pub fn into_range_set(self) -> RangeSet<R>
    // where
    //     R::T: Ord,
    // {
    //     let vec = self.into_vec();
    //     unsafe { RangeSet::new_unchecked(vec) }
    // }
}

// Represents [a, b). If a and b are the same, the range is empty, but it can
// still overlap and touch with other ranges.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Range<T: Copy> {
    start: T,
    end: T,
}

impl<T: Copy> Range<T> {
    /// Creates a new `Range` without ensuring start <= end.
    ///
    /// # Safety
    /// Caller is responsible for ensuring start <= end.
    pub const unsafe fn new_unchecked(start: T, end: T) -> Self {
        Self { start, end }
    }

    /// Creates a new `Range` and returns None if start is greater than end.
    pub fn try_new(start: T, end: T) -> Option<Self>
    where
        T: PartialOrd,
    {
        (start <= end).then_some(unsafe { Self::new_unchecked(start, end) })
    }

    /// Creates a new `Range` and panics if start is greater than end.
    pub fn new(start: T, end: T) -> Self
    where
        T: PartialOrd,
    {
        Self::try_new(start, end).expect("Range::new: start can't be larger than end")
    }

    /// Creates a new `Range` from a start and a length.
    pub fn new_by_len(start: T, len: T) -> Self
    where
        T: PartialOrd + Add<Output = T>,
    {
        Self::new(start, start + len)
    }

    /// Returns the start of the `Range`.
    pub const fn start(self) -> T {
        self.start
    }

    /// Returns the end of the `Range`.
    pub const fn end(&self) -> T {
        self.end
    }

    /// Converts the range into an `InclusiveRange` without converting the endpoints.
    pub const fn into_inclusive_range(self) -> InclusiveRange<T> {
        unsafe { InclusiveRange::new_unchecked(self.start, self.end) }
    }
}

impl<T: Copy + PartialOrd> Ranged for Range<T> {
    type T = T;

    fn is_empty(self) -> bool {
        self.start == self.end
    }

    /// Range is non-inclusive, so start is included, but end is not.
    fn contains(self, x: Self::T) -> bool {
        self.start <= x && x < self.end
    }

    fn covers(self, r: Self) -> bool {
        if self.is_empty() || r.is_empty() {
            return true;
        }
        self.start <= r.start && r.end <= self.end
    }

    /// If self is empty, contains is used to check for an overlap.
    fn overlaps(self, r: Self) -> bool {
        if self.is_empty() || r.is_empty() {
            return false;
        }
        self.start < r.end && r.start < self.end
    }

    fn touches(self, r: Self) -> bool {
        if self.is_empty() || r.is_empty() {
            return false;
        }
        self.start <= r.end && r.start <= self.end
    }

    fn union(self, r: Self) -> Option<Self>
    where
        T: Ord + Add<Output = Self::T> + One,
    {
        if self.is_empty() {
            return Some(r);
        }
        if r.is_empty() {
            return Some(self);
        }

        self.touches(r).then(|| {
            let start = self.start.min(r.start);
            let end = self.end.max(r.end);
            unsafe { Self::new_unchecked(start, end) }
        })
    }

    fn combine(self, r: Self) -> Self
    where
        T: Ord,
    {
        if self.is_empty() {
            return r;
        }
        if r.is_empty() {
            return self;
        }
        let start = self.start.min(r.start);
        let end = self.end.max(r.end);
        unsafe { Self::new_unchecked(start, end) }
    }

    fn intersection(self, r: Self) -> Option<Self>
    where
        T: Ord,
    {
        self.overlaps(r).then(|| {
            let start = self.start.max(r.start);
            let end = self.end.min(r.end);
            unsafe { Self::new_unchecked(start, end) }
        })
    }

    fn remove(self, other: Self) -> RangeRemoval<Self> {
        if !self.overlaps(other) {
            return RangeRemoval::Missed(self);
        }

        if other.covers(self) {
            return RangeRemoval::Covered;
        }

        match (self.start < other.start, self.end > other.end) {
            (true, true) => RangeRemoval::Split(
                unsafe { Self::new_unchecked(self.start, other.start) },
                unsafe { Self::new_unchecked(other.end, self.end) },
            ),
            (true, false) => {
                RangeRemoval::Leaked(unsafe { Self::new_unchecked(self.start, other.start) })
            }
            (false, true) => {
                RangeRemoval::Leaked(unsafe { Self::new_unchecked(other.end, self.end) })
            }
            (false, false) => RangeRemoval::Covered, // should be unreachable
        }
    }
}

impl<T: Copy + PartialOrd> From<RustRange<T>> for Range<T> {
    fn from(val: RustRange<T>) -> Self {
        Self::new(val.start, val.end)
    }
}

impl<T: Add<Output = T> + Copy> Add<T> for Range<T> {
    type Output = Self;
    fn add(self, rhs: T) -> Self::Output {
        unsafe { Self::new_unchecked(self.start + rhs, self.end + rhs) }
    }
}

impl<T: Sub<Output = T> + Copy> Sub<T> for Range<T> {
    type Output = Self;
    fn sub(self, rhs: T) -> Self::Output {
        unsafe { Self::new_unchecked(self.start - rhs, self.end - rhs) }
    }
}

#[must_use]
pub fn range<T: Copy + Ord>(start: T, end: T) -> Range<T> {
    Range::new(start, end)
}

// Represents [a, b]. This range can never be empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InclusiveRange<T: Copy> {
    start: T,
    end: T,
}

impl<T: Copy> InclusiveRange<T> {
    /// Creates a new `InclusiveRange` without ensuring start <= end.
    ///
    /// # Safety
    /// Caller is responsible for ensuring start <= end.
    pub const unsafe fn new_unchecked(start: T, end: T) -> Self {
        Self { start, end }
    }

    /// Creates a new `InclusiveRange` and returns None if start is greater than
    /// end.
    pub fn try_new(start: T, end: T) -> Option<Self>
    where
        T: PartialOrd,
    {
        (start <= end).then_some(unsafe { Self::new_unchecked(start, end) })
    }

    /// Creates a new `InclusiveRange` and panics if start is greater than
    /// end.
    pub fn new(start: T, end: T) -> Self
    where
        T: PartialOrd,
    {
        Self::try_new(start, end).expect("start can't be larger than end")
    }

    /// Returns the start of the `InclusiveRange`.
    pub const fn start(self) -> T {
        self.start
    }

    /// Returns the end of the `InclusiveRange`.
    pub const fn end(self) -> T {
        self.end
    }
}

impl<T: Copy + PartialOrd> Ranged for InclusiveRange<T> {
    type T = T;

    fn is_empty(self) -> bool {
        false
    }

    fn contains(self, x: T) -> bool {
        self.start <= x && self.end >= x
    }

    fn covers(self, r: Self) -> bool {
        self.start <= r.start && self.end >= r.end
    }

    fn overlaps(self, r: Self) -> bool {
        self.start <= r.end && r.start <= self.end
    }

    fn touches(self, r: Self) -> bool
    where
        T: Add<Output = T> + One,
    {
        if r.is_empty() {
            return self.contains(r.start);
        }
        self.start <= r.end + T::one() && r.start <= self.end + T::one()
    }

    fn union(self, r: Self) -> Option<Self>
    where
        T: Ord + Add<Output = Self::T> + One,
    {
        (self.touches(r))
            .then_some(unsafe { Self::new_unchecked(self.start.min(r.start), self.end.max(r.end)) })
    }

    fn combine(self, r: Self) -> Self
    where
        T: Ord,
    {
        let start = self.start.min(r.start);
        let end = self.end.max(r.end);
        unsafe { Self::new_unchecked(start, end) }
    }

    fn intersection(self, r: Self) -> Option<Self>
    where
        T: Ord,
    {
        self.overlaps(r)
            .then_some(unsafe { Self::new_unchecked(self.start.max(r.start), self.end.min(r.end)) })
    }

    fn remove(self, other: Self) -> RangeRemoval<Self>
    where
        Self::T: Add<Output = Self::T> + Sub<Output = Self::T> + One,
    {
        if !self.overlaps(other) {
            return RangeRemoval::Missed(self);
        }

        if other.covers(self) {
            return RangeRemoval::Covered;
        }

        match (self.start < other.start, self.end > other.end) {
            (true, true) => RangeRemoval::Split(
                unsafe { Self::new_unchecked(self.start, other.start.sub(T::one())) },
                unsafe { Self::new_unchecked(other.end.add(T::one()), self.end) },
            ),
            (true, false) => RangeRemoval::Leaked(unsafe {
                Self::new_unchecked(self.start, other.start.sub(T::one()))
            }),
            (false, true) => RangeRemoval::Leaked(unsafe {
                Self::new_unchecked(other.end.add(T::one()), self.end)
            }),
            (false, false) => RangeRemoval::Covered, // should be unreachable
        }
    }
}

impl<T: Copy + PartialOrd> From<RustInclusiveRange<T>> for InclusiveRange<T> {
    fn from(val: RustInclusiveRange<T>) -> Self {
        let (start, end) = val.into_inner();
        Self::new(start, end)
    }
}

impl<T: Copy> From<Range<T>> for InclusiveRange<T> {
    fn from(val: Range<T>) -> Self {
        unsafe { InclusiveRange::new_unchecked(val.start, val.end) }
    }
}

impl<T: Add<Output = T> + Copy> Add<T> for InclusiveRange<T> {
    type Output = Self;
    fn add(self, rhs: T) -> Self::Output {
        unsafe { Self::new_unchecked(self.start + rhs, self.end + rhs) }
    }
}

impl<T: Sub<Output = T> + Copy> Sub<T> for InclusiveRange<T> {
    type Output = Self;
    fn sub(self, rhs: T) -> Self::Output {
        unsafe { Self::new_unchecked(self.start - rhs, self.end - rhs) }
    }
}

#[must_use]
pub fn inclusive_range<T: Copy + Ord>(start: T, end: T) -> InclusiveRange<T> {
    InclusiveRange::new(start, end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_rust_range() {
        let r: Range<i32> = (0..100).into();
        assert_eq!(r, range(0, 100));

        let r: InclusiveRange<i32> = (0..=100).into();
        assert_eq!(r, inclusive_range(0, 100));
    }

    #[test]
    fn contains() {
        let r = range(0, 100);
        assert!(!r.contains(-1));
        assert!(r.contains(0));
        assert!(r.contains(50));
        assert!(r.contains(99));
        assert!(!r.contains(100));
        assert!(!r.contains(101));

        let r = inclusive_range(0, 100);
        assert!(!r.contains(-1));
        assert!(r.contains(0));
        assert!(r.contains(50));
        assert!(r.contains(99));
        assert!(r.contains(100));
        assert!(!r.contains(101));
    }

    #[test]
    fn covers() {
        let r = range(0, 100);
        assert!(r.covers(range(0, 100))); // same

        assert!(r.covers(range(0, 25))); // inner low
        assert!(r.covers(range(50, 75))); // inner middle
        assert!(r.covers(range(75, 100))); // inner high

        assert!(r.covers(range(-1, -1))); // unit outside low
        assert!(range(-1, -1).covers(r));
        assert!(r.covers(range(0, 0))); // unit low
        assert!(range(0, 0).covers(r));
        assert!(r.covers(range(50, 50))); // unit middle
        assert!(range(50, 50).covers(r));
        assert!(r.covers(range(100, 100))); // unit high
        assert!(range(100, 100).covers(r));
        assert!(r.covers(range(101, 101))); // unit outside high
        assert!(range(101, 101).covers(r));

        assert!(!r.covers(range(-1, 101))); // outside both
        assert!(!r.covers(range(-5, -1))); // outside low
        assert!(!r.covers(range(101, 105))); // outside high

        assert!(!r.covers(range(-5, 0))); // touching low
        assert!(!r.covers(range(100, 105))); // touching high

        assert!(!r.covers(range(-1, 99))); // leaking low
        assert!(!r.covers(range(1, 101))); // leaking high

        let r = inclusive_range(0, 100);
        assert!(r.covers(inclusive_range(0, 100))); // same

        assert!(r.covers(inclusive_range(0, 25))); // inner low
        assert!(r.covers(inclusive_range(50, 75))); // inner middle
        assert!(r.covers(inclusive_range(75, 100))); // inner high

        assert!(!r.covers(inclusive_range(-5, -5))); // unit outside lower
        assert!(!r.covers(inclusive_range(-1, -1))); // unit outside low
        assert!(r.covers(inclusive_range(0, 0))); // unit low
        assert!(r.covers(inclusive_range(50, 50))); // unit middle
        assert!(r.covers(inclusive_range(100, 100))); // unit high
        assert!(!r.covers(inclusive_range(101, 101))); // unit outside high
        assert!(!r.covers(inclusive_range(105, 105))); // unit outside higher

        assert!(!r.covers(inclusive_range(-1, 101))); // outside both
        assert!(!r.covers(inclusive_range(-10, -5))); // outside lower
        assert!(!r.covers(inclusive_range(-5, -1))); // outside low
        assert!(!r.covers(inclusive_range(101, 105))); // outside high
        assert!(!r.covers(inclusive_range(105, 110))); // outside higher

        assert!(!r.covers(inclusive_range(-5, 0))); // touching low
        assert!(!r.covers(inclusive_range(100, 105))); // touching high

        assert!(!r.covers(inclusive_range(-1, 99))); // leaking low
        assert!(!r.covers(inclusive_range(1, 101))); // leaking high
    }

    #[test]
    fn overlaps() {
        let r = range(0, 100);
        assert!(r.overlaps(range(0, 100))); // same

        assert!(r.overlaps(range(0, 25))); // inner low
        assert!(r.overlaps(range(50, 75))); // inner middle
        assert!(r.overlaps(range(75, 100))); // inner high

        assert!(!r.overlaps(range(-1, -1))); // unit outside low
        assert!(!range(-1, -1).overlaps(r));
        assert!(!r.overlaps(range(0, 0))); // unit low
        assert!(!range(0, 0).overlaps(r));
        assert!(!r.overlaps(range(50, 50))); // unit middle
        assert!(!range(50, 50).overlaps(r));
        assert!(!r.overlaps(range(100, 100))); // unit high
        assert!(!range(100, 100).overlaps(r));
        assert!(!r.overlaps(range(101, 101))); // unit outside high
        assert!(!range(101, 101).overlaps(r));

        assert!(r.overlaps(range(-1, 101))); // outside both
        assert!(!r.overlaps(range(-5, -1))); // outside low
        assert!(!r.overlaps(range(101, 105))); // outside high

        assert!(!r.overlaps(range(-5, 0))); // touching low
        assert!(!r.overlaps(range(100, 105))); // touching high

        assert!(r.overlaps(range(-1, 99))); // leaking low
        assert!(r.overlaps(range(1, 101))); // leaking high

        let r = inclusive_range(0, 100);
        assert!(r.overlaps(inclusive_range(0, 100))); // same

        assert!(r.overlaps(inclusive_range(0, 25))); // inner low
        assert!(r.overlaps(inclusive_range(50, 75))); // inner middle
        assert!(r.overlaps(inclusive_range(75, 100))); // inner high

        assert!(!r.overlaps(inclusive_range(-5, -5))); // unit outside lower
        assert!(!r.overlaps(inclusive_range(-1, -1))); // unit outside low
        assert!(r.overlaps(inclusive_range(0, 0))); // unit low
        assert!(r.overlaps(inclusive_range(50, 50))); // unit middle
        assert!(r.overlaps(inclusive_range(100, 100))); // unit high
        assert!(!r.overlaps(inclusive_range(101, 101))); // unit outside high
        assert!(!r.overlaps(inclusive_range(105, 105))); // unit outside higher

        assert!(r.overlaps(inclusive_range(-1, 101))); // outside both
        assert!(!r.overlaps(inclusive_range(-10, -5))); // outside lower
        assert!(!r.overlaps(inclusive_range(-5, -1))); // outside low
        assert!(!r.overlaps(inclusive_range(101, 105))); // outside high
        assert!(!r.overlaps(inclusive_range(105, 110))); // outside higher

        assert!(r.overlaps(inclusive_range(-5, 0))); // touching low
        assert!(r.overlaps(inclusive_range(100, 105))); // touching high

        assert!(r.overlaps(inclusive_range(-1, 99))); // leaking low
        assert!(r.overlaps(inclusive_range(1, 101))); // leaking high
    }

    #[test]
    fn touches() {
        let r = range(0, 100);
        assert!(r.touches(range(0, 100))); // same

        assert!(r.touches(range(0, 25))); // inner low
        assert!(r.touches(range(50, 75))); // inner middle
        assert!(r.touches(range(75, 100))); // inner high

        assert!(!r.touches(range(-1, -1))); // unit outside low
        assert!(!range(-1, -1).touches(r));
        assert!(!r.touches(range(0, 0))); // unit low
        assert!(!range(0, 0).touches(r));
        assert!(!r.touches(range(50, 50))); // unit middle
        assert!(!range(50, 50).touches(r));
        assert!(!r.touches(range(100, 100))); // unit high
        assert!(!range(100, 100).touches(r));
        assert!(!r.touches(range(101, 101))); // unit outside high
        assert!(!range(101, 101).touches(r));

        assert!(r.touches(range(-1, 101))); // outside both
        assert!(!r.touches(range(-5, -1))); // outside low
        assert!(!r.touches(range(101, 105))); // outside high

        assert!(r.touches(range(-5, 0))); // touching low
        assert!(r.touches(range(100, 105))); // touching high

        assert!(r.touches(range(-1, 99))); // leaking low
        assert!(r.touches(range(1, 101))); // leaking high

        let r = inclusive_range(0, 100);
        assert!(r.touches(inclusive_range(0, 100))); // same

        assert!(r.touches(inclusive_range(0, 25))); // inner low
        assert!(r.touches(inclusive_range(50, 75))); // inner middle
        assert!(r.touches(inclusive_range(75, 100))); // inner high

        assert!(!r.touches(inclusive_range(-5, -5))); // unit outside lower
        assert!(r.touches(inclusive_range(-1, -1))); // unit outside low
        assert!(r.touches(inclusive_range(0, 0))); // unit low
        assert!(r.touches(inclusive_range(50, 50))); // unit middle
        assert!(r.touches(inclusive_range(100, 100))); // unit high
        assert!(r.touches(inclusive_range(101, 101))); // unit outside high
        assert!(!r.touches(inclusive_range(105, 105))); // unit outside higher

        assert!(r.touches(inclusive_range(-1, 101))); // outside both
        assert!(!r.touches(inclusive_range(-10, -5))); // outside lower
        assert!(r.touches(inclusive_range(-5, -1))); // outside low
        assert!(r.touches(inclusive_range(101, 105))); // outside high
        assert!(!r.touches(inclusive_range(105, 110))); // outside higher

        assert!(r.touches(inclusive_range(-5, 0))); // touching low
        assert!(r.touches(inclusive_range(100, 105))); // touching high

        assert!(r.touches(inclusive_range(-1, 99))); // leaking low
        assert!(r.touches(inclusive_range(1, 101))); // leaking high
    }

    #[test]
    fn union() {
        let r = range(0, 100);
        assert_eq!(r.union(range(0, 100)), Some(r)); // same

        assert_eq!(r.union(range(0, 25)), Some(r)); // lower middle
        assert_eq!(r.union(range(50, 75)), Some(r)); // inner middle
        assert_eq!(r.union(range(75, 100)), Some(r)); // upper middle

        assert_eq!(r.union(range(-1, -1)), Some(r)); // unit outside low
        assert_eq!(range(-1, -1).union(r), Some(r));
        assert_eq!(r.union(range(0, 0)), Some(r)); // unit low
        assert_eq!(range(0, 0).union(r), Some(r));
        assert_eq!(r.union(range(50, 50)), Some(r)); // unit middle
        assert_eq!(range(50, 50).union(r), Some(r));
        assert_eq!(r.union(range(100, 100)), Some(r)); // unit high
        assert_eq!(range(100, 100).union(r), Some(r));
        assert_eq!(r.union(range(101, 101)), Some(r)); // unit outside high
        assert_eq!(range(101, 101).union(r), Some(r));

        assert_eq!(r.union(range(-1, 101)), Some(range(-1, 101))); // outside both
        assert_eq!(r.union(range(-5, -1)), None); // outside low
        assert_eq!(r.union(range(101, 105)), None); // outside high

        assert_eq!(r.union(range(-5, 0)), Some(range(-5, 100))); // touching low
        assert_eq!(r.union(range(100, 105)), Some(range(0, 105))); // touching high

        assert_eq!(r.union(range(-1, 99)), Some(range(-1, 100))); // leaking low
        assert_eq!(r.union(range(1, 101)), Some(range(0, 101))); // leaking high

        let i_range = inclusive_range::<i32>;
        let r = i_range(0, 100);
        assert_eq!(r.union(i_range(0, 100)), Some(r)); // same

        assert_eq!(r.union(i_range(0, 25)), Some(r)); // lower middle
        assert_eq!(r.union(i_range(50, 75)), Some(r)); // inner middle
        assert_eq!(r.union(i_range(75, 100)), Some(r)); // upper middle

        assert_eq!(r.union(i_range(-5, -5)), None); // unit outside lower
        assert_eq!(r.union(i_range(-1, -1)), Some(i_range(-1, 100))); // unit outside low
        assert_eq!(r.union(i_range(0, 0)), Some(r)); // unit low
        assert_eq!(r.union(i_range(50, 50)), Some(r)); // unit middle
        assert_eq!(r.union(i_range(100, 100)), Some(r)); // unit high
        assert_eq!(r.union(i_range(101, 101)), Some(i_range(0, 101))); // unit outside high
        assert_eq!(r.union(i_range(105, 105)), None); // unit outside higher

        assert_eq!(r.union(i_range(-1, 101)), Some(i_range(-1, 101))); // outside both
        assert_eq!(r.union(i_range(-10, -5)), None); // outside lower
        assert_eq!(r.union(i_range(-5, -1)), Some(i_range(-5, 100))); // outside low
        assert_eq!(r.union(i_range(101, 105)), Some(i_range(0, 105))); // outside high
        assert_eq!(r.union(i_range(105, 110)), None); // outside higher

        assert_eq!(r.union(i_range(-5, 0)), Some(i_range(-5, 100))); // touching low
        assert_eq!(r.union(i_range(100, 105)), Some(i_range(0, 105))); // touching hig h

        assert_eq!(r.union(i_range(-1, 99)), Some(i_range(-1, 100))); // leaking low
        assert_eq!(r.union(i_range(1, 101)), Some(i_range(0, 101))); // leaking high
    }

    #[test]
    fn combine() {
        let r = range(0, 100);
        assert_eq!(r.combine(range(0, 100)), r); // same

        assert_eq!(r.combine(range(0, 25)), r); // lower middle
        assert_eq!(r.combine(range(50, 75)), r); // inner middle
        assert_eq!(r.combine(range(75, 100)), r); // upper middle

        assert_eq!(r.combine(range(-1, -1)), r); // unit outside low
        assert_eq!(range(-1, -1).combine(r), r);
        assert_eq!(r.combine(range(0, 0)), r); // unit low
        assert_eq!(range(0, 0).combine(r), r);
        assert_eq!(r.combine(range(50, 50)), r); // unit middle
        assert_eq!(range(50, 50).combine(r), r);
        assert_eq!(r.combine(range(100, 100)), r); // unit high
        assert_eq!(range(100, 100).combine(r), r);
        assert_eq!(r.combine(range(101, 101)), r); // unit outside high
        assert_eq!(range(101, 101).combine(r), r);

        assert_eq!(r.combine(range(-1, 101)), range(-1, 101)); // outside both
        assert_eq!(r.combine(range(-5, -1)), range(-5, 100)); // outside low
        assert_eq!(r.combine(range(101, 105)), range(0, 105)); // outside high

        assert_eq!(r.combine(range(-5, 0)), range(-5, 100)); // touching low
        assert_eq!(r.combine(range(100, 105)), range(0, 105)); // touching high

        assert_eq!(r.combine(range(-1, 99)), range(-1, 100)); // leaking low
        assert_eq!(r.combine(range(1, 101)), range(0, 101)); // leaking high

        let i_range = inclusive_range::<i32>;
        let r = i_range(0, 100);
        assert_eq!(r.combine(i_range(0, 100)), r); // same

        assert_eq!(r.combine(i_range(0, 25)), r); // lower middle
        assert_eq!(r.combine(i_range(50, 75)), r); // inner middle
        assert_eq!(r.combine(i_range(75, 100)), r); // upper middle

        assert_eq!(r.combine(i_range(-5, -5)), i_range(-5, 100)); // unit outside lower
        assert_eq!(r.combine(i_range(-1, -1)), i_range(-1, 100)); // unit outside low
        assert_eq!(r.combine(i_range(0, 0)), r); // unit low
        assert_eq!(r.combine(i_range(50, 50)), r); // unit middle
        assert_eq!(r.combine(i_range(100, 100)), r); // unit high
        assert_eq!(r.combine(i_range(101, 101)), i_range(0, 101)); // unit outside high
        assert_eq!(r.combine(i_range(105, 105)), i_range(0, 105)); // unit outside higher

        assert_eq!(r.combine(i_range(-1, 101)), i_range(-1, 101)); // outside both
        assert_eq!(r.combine(i_range(-10, -5)), i_range(-10, 100)); // outside lower
        assert_eq!(r.combine(i_range(-5, -1)), i_range(-5, 100)); // outside low
        assert_eq!(r.combine(i_range(101, 105)), i_range(0, 105)); // outside high
        assert_eq!(r.combine(i_range(105, 110)), i_range(0, 110)); // outside higher

        assert_eq!(r.combine(i_range(-5, 0)), i_range(-5, 100)); // touching low
        assert_eq!(r.combine(i_range(100, 105)), i_range(0, 105)); // touching hig h

        assert_eq!(r.combine(i_range(-1, 99)), i_range(-1, 100)); // leaking low
        assert_eq!(r.combine(i_range(1, 101)), i_range(0, 101)); // leaking high
    }

    #[test]
    fn intersection() {
        let r = range(0, 100);
        assert_eq!(r.intersection(range(0, 100)), Some(r)); // same

        assert_eq!(r.intersection(range(0, 25)), Some(range(0, 25))); // lower middle
        assert_eq!(r.intersection(range(50, 75)), Some(range(50, 75))); // inner middle
        assert_eq!(r.intersection(range(75, 100)), Some(range(75, 100))); // upper middle

        assert_eq!(r.intersection(range(-1, -1)), None); // unit outside low
        assert_eq!(range(-1, -1).intersection(r), None);
        assert_eq!(r.intersection(range(0, 0)), None); // unit low
        assert_eq!(range(0, 0).intersection(r), None);
        assert_eq!(r.intersection(range(50, 50)), None); // unit middle
        assert_eq!(range(50, 50).intersection(r), None);
        assert_eq!(r.intersection(range(100, 100)), None); // unit high
        assert_eq!(range(100, 100).intersection(r), None);
        assert_eq!(r.intersection(range(101, 101)), None); // unit outside high
        assert_eq!(range(101, 101).intersection(r), None);

        assert_eq!(r.intersection(range(-1, 101)), Some(r)); // outside both
        assert_eq!(r.intersection(range(-5, -1)), None); // outside low
        assert_eq!(r.intersection(range(101, 105)), None); // outside high

        assert_eq!(r.intersection(range(-5, 0)), None); // touching low
        assert_eq!(r.intersection(range(100, 105)), None); // touching high

        assert_eq!(r.intersection(range(-1, 99)), Some(range(0, 99))); // leaking low
        assert_eq!(r.intersection(range(1, 101)), Some(range(1, 100))); // leaking high

        let i_range = inclusive_range::<i32>;
        let r = i_range(0, 100);
        assert_eq!(r.intersection(i_range(0, 100)), Some(r)); // same

        assert_eq!(r.intersection(i_range(0, 25)), Some(i_range(0, 25))); // lower middle
        assert_eq!(r.intersection(i_range(50, 75)), Some(i_range(50, 75))); // inner middle
        assert_eq!(r.intersection(i_range(75, 100)), Some(i_range(75, 100))); // upper middle

        assert_eq!(r.intersection(i_range(-5, -5)), None); // unit outside lower
        assert_eq!(r.intersection(i_range(-1, -1)), None); // unit outside low
        assert_eq!(r.intersection(i_range(0, 0)), Some(i_range(0, 0))); // unit low
        assert_eq!(r.intersection(i_range(50, 50)), Some(i_range(50, 50))); // unit middle
        assert_eq!(r.intersection(i_range(100, 100)), Some(i_range(100, 100))); // unit high
        assert_eq!(r.intersection(i_range(101, 101)), None); // unit outside high
        assert_eq!(r.intersection(i_range(105, 105)), None); // unit outside higher

        assert_eq!(r.intersection(i_range(-1, 101)), Some(i_range(0, 100))); // outside both
        assert_eq!(r.intersection(i_range(-10, -5)), None); // outside lower
        assert_eq!(r.intersection(i_range(-5, -1)), None); // outside low
        assert_eq!(r.intersection(i_range(101, 105)), None); // outside high
        assert_eq!(r.intersection(i_range(105, 110)), None); // outside higher

        assert_eq!(r.intersection(i_range(-5, 0)), Some(i_range(0, 0))); // touching low
        assert_eq!(r.intersection(i_range(100, 105)), Some(i_range(100, 100))); // touching hig h

        assert_eq!(r.intersection(i_range(-1, 99)), Some(i_range(0, 99))); // leaking low
        assert_eq!(r.intersection(i_range(1, 101)), Some(i_range(1, 100))); // leaking high
    }

    #[test]
    fn remove() {
        use RangeRemoval as R;
        let r = range(0, 100);
        assert_eq!(r.remove(range(0, 100)), R::Covered); // same

        assert_eq!(r.remove(range(0, 25)), R::Leaked(range(25, 100))); // lower middle
        assert_eq!(
            r.remove(range(50, 75)),
            R::Split(range(0, 50), range(75, 100))
        ); // inner middle
        assert_eq!(r.remove(range(75, 100)), R::Leaked(range(0, 75))); // upper middle

        assert_eq!(r.remove(range(-1, -1)), R::Missed(r)); // unit outside low
        assert_eq!(range(-1, -1).remove(r), R::Missed(range(-1, -1)));
        assert_eq!(r.remove(range(0, 0)), R::Missed(r)); // unit low
        assert_eq!(range(0, 0).remove(r), R::Missed(range(0, 0)));
        assert_eq!(r.remove(range(50, 50)), R::Missed(r)); // unit middle
        assert_eq!(range(50, 50).remove(r), R::Missed(range(50, 50)));
        assert_eq!(r.remove(range(100, 100)), R::Missed(r)); // unit high
        assert_eq!(range(100, 100).remove(r), R::Missed(range(100, 100)));
        assert_eq!(r.remove(range(101, 101)), R::Missed(r)); // unit outside high
        assert_eq!(range(101, 101).remove(r), R::Missed(range(101, 101)));

        assert_eq!(r.remove(range(-1, 101)), R::Covered); // outside both
        assert_eq!(r.remove(range(-5, -1)), R::Missed(r)); // outside low
        assert_eq!(r.remove(range(101, 105)), R::Missed(r)); // outside high

        assert_eq!(r.remove(range(-1, 0)), R::Missed(r)); // touching low
        assert_eq!(r.remove(range(100, 105)), R::Missed(r)); // touching high

        assert_eq!(r.remove(range(-1, 99)), R::Leaked(range(99, 100))); // leaking low
        assert_eq!(r.remove(range(1, 101)), R::Leaked(range(0, 1))); // leaking high

        let i_range = inclusive_range::<i32>;
        let r = i_range(0, 100);
        assert_eq!(r.remove(i_range(0, 100)), R::Covered); // same

        assert_eq!(r.remove(i_range(0, 25)), R::Leaked(i_range(26, 100))); // lower middle
        assert_eq!(
            r.remove(i_range(50, 75)),
            R::Split(i_range(0, 49), i_range(76, 100))
        ); // inner middle
        assert_eq!(r.remove(i_range(75, 100)), R::Leaked(i_range(0, 74))); // upper middle

        assert_eq!(r.remove(i_range(-5, -5)), R::Missed(r)); // unit outside lower
        assert_eq!(r.remove(i_range(-1, -1)), R::Missed(r)); // unit outside low
        assert_eq!(r.remove(i_range(0, 0)), R::Leaked(i_range(1, 100))); // unit low
        assert_eq!(
            r.remove(i_range(50, 50)),
            R::Split(i_range(0, 49), i_range(51, 100))
        ); // unit middle
        assert_eq!(r.remove(i_range(100, 100)), R::Leaked(i_range(0, 99))); // unit high
        assert_eq!(r.remove(i_range(101, 101)), R::Missed(r)); // unit outside high
        assert_eq!(r.remove(i_range(105, 105)), R::Missed(r)); // unit outside higher

        assert_eq!(r.remove(i_range(-1, 101)), R::Covered); // outside both
        assert_eq!(r.remove(i_range(-10, -5)), R::Missed(r)); // outside lower
        assert_eq!(r.remove(i_range(-5, -1)), R::Missed(r)); // outside low
        assert_eq!(r.remove(i_range(101, 105)), R::Missed(r)); // outside high
        assert_eq!(r.remove(i_range(105, 110)), R::Missed(r)); // outside higher

        assert_eq!(r.remove(i_range(-5, 0)), R::Leaked(i_range(1, 100))); // touching low
        assert_eq!(r.remove(i_range(100, 105)), R::Leaked(i_range(0, 99))); // touching high

        assert_eq!(r.remove(i_range(-1, 99)), R::Leaked(i_range(100, 100))); // leaking low
        assert_eq!(r.remove(i_range(1, 101)), R::Leaked(i_range(0, 0))); // leaking high
    }

    #[test]
    fn ops() {
        let r = range(0, 100);
        assert_eq!(r + 5, range(5, 105));
        assert_eq!(r - 5, range(-5, 95));

        let r = inclusive_range(0, 100);
        assert_eq!(r + 5, inclusive_range(5, 105));
        assert_eq!(r - 5, inclusive_range(-5, 95));
    }
}
