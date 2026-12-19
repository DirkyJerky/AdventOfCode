use std::{cmp::Ordering, collections::BTreeMap, ops::Neg};

use itertools::Itertools;
use num_traits::{CheckedAdd, CheckedNeg, PrimInt, Signed};

/// A set of integers in any integer space
/// Provides efficient math operations when values are co-located.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntegerSet<T: PrimInt> {
    /// Each entry corresponds to a an inclusive range of values (key..=value)
    /// whose members are all considered to be included by this set
    ///
    /// This struct will ensure that the minimum number of ranges will be used at all times.
    /// I.e. any ranges that can be combined will be combined.
    ranges_in_set: BTreeMap<T, T>,
}

impl<T: PrimInt> FromIterator<T> for IntegerSet<T> {
    fn from_iter<IT: IntoIterator<Item = T>>(iter: IT) -> Self {
        let mut set = Self::new();
        iter.into_iter().for_each(|item| set.add(item));
        set
    }
}

impl<T: PrimInt> IntegerSet<T> {
    pub fn new() -> Self {
        Self {
            ranges_in_set: BTreeMap::new(),
        }
    }

    pub fn add(&mut self, val: T) {
        // Get the first range that starts before or at the value
        let first_range_before_or_including = self.ranges_in_set.range(..=val).next_back();

        // Check if the value is already included
        if let Some((first_range_start, first_range_end)) = first_range_before_or_including {
            if *first_range_start <= val && val <= *first_range_end {
                return;
            }
        }

        // Get the first range that starts after the value
        let first_range_after = val
            .checked_add(&T::one())
            .map(|lower| self.ranges_in_set.range(lower..).next_back())
            .flatten();

        // Get the before/after ranges, only if they are directly adjacent to the value
        let adj_before_range = first_range_before_or_including
            .filter(|range| *range.1 == val - T::one())
            .map(|(v1, v2)| (*v1, *v2));
        let adj_after_range = first_range_after
            .filter(|range| *range.0 == val + T::one())
            .map(|(v1, v2)| (*v1, *v2));

        // Merge/insert ranges
        match (adj_before_range, adj_after_range) {
            (Some(before), Some(after)) => {
                // Combine before + val + after into one range
                self.ranges_in_set.remove(&after.0);
                self.ranges_in_set.insert(before.0, after.1);
            }
            (Some(before), None) => {
                // Combine with before
                self.ranges_in_set.insert(before.0, val);
            }
            (None, Some(after)) => {
                // Combine with after
                self.ranges_in_set.remove(&after.0);
                self.ranges_in_set.insert(val, after.1);
            }
            (None, None) => {
                // Insert new range
                self.ranges_in_set.insert(val, val);
            }
        };
    }

    /// The lower and higher bounds (inclusive) of values in this set
    pub fn bounds(&self) -> Option<(T, T)> {
        let lower = self
            .ranges_in_set
            .iter()
            .next()
            .map(|(start, _)| start)
            .copied();
        let upper = self
            .ranges_in_set
            .iter()
            .next_back()
            .map(|(_, end)| end)
            .copied();

        match (lower, upper) {
            (Some(lower), Some(upper)) => Some((lower, upper)),
            (None, None) => None,
            _ => unreachable!(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.ranges_in_set.is_empty()
    }

    pub fn includes(&self, val: &T) -> bool {
        let first_range_before_or_including = self.ranges_in_set.range(..=val).next_back();
        first_range_before_or_including
            .map(|range| (*range.0..=*range.1).contains(val))
            .unwrap_or(false)
    }

    /// Split this set into 3 sets of ranges
    /// - The ranges before the value
    /// - A range possibly containing the value
    /// - The ranges after the value
    fn split_components(
        &self,
        val: &T,
    ) -> (
        impl Iterator<Item = (&T, &T)>,
        Option<(&T, &T)>,
        impl Iterator<Item = (&T, &T)>,
    ) {
        let ranges_before_or_including = self.ranges_in_set.range(..=val);
        let ranges_after = val
            .checked_add(&T::one())
            .map(|lower| self.ranges_in_set.range(lower..))
            .into_iter()
            .flatten()
            .peekable();

        let mut rev_ranges_before_or_including = ranges_before_or_including.rev().peekable();
        let range_possibling_containing = rev_ranges_before_or_including.peek().copied();

        let range_containing =
            range_possibling_containing.filter(|range| (*range.0..=*range.1).contains(val));

        if range_containing.is_some() {
            rev_ranges_before_or_including.next();
        }

        let ranges_before_or_including = rev_ranges_before_or_including.rev();

        (ranges_before_or_including, range_containing, ranges_after)
    }

    /// Build a set from parts.
    /// It is a logic error if any ranges are adjacent or overlap.
    /// I.e. the distinct range invarient must still be upheld
    fn from_distint_ranges<I: Iterator<Item = (T, T)>>(iter: I) -> Self {
        Self {
            ranges_in_set: iter.collect(),
        }
    }

    pub fn filtered_clone(&self, order: &Ordering, relative_to: &T) -> IntegerSet<T> {
        match order {
            Ordering::Equal => {
                let mut set = IntegerSet::new();
                if self.includes(relative_to) {
                    set.add(*relative_to)
                }
                set
            }
            Ordering::Greater => {
                let (_before, including, after) = self.split_components(relative_to);
                let including = including.and_then(|including| {
                    if *including.1 == *relative_to {
                        None
                    } else {
                        Some((*relative_to + T::one(), *including.1))
                    }
                });
                Self::from_distint_ranges(
                    including
                        .into_iter()
                        .chain(after.into_iter().map(|(a, b)| (*a, *b))),
                )
            }
            Ordering::Less => {
                let (before, including, _after) = self.split_components(relative_to);
                let including = including.and_then(|including| {
                    if *including.0 == *relative_to {
                        None
                    } else {
                        Some((*including.0, *relative_to - T::one()))
                    }
                });
                Self::from_distint_ranges(
                    before
                        .into_iter()
                        .map(|(a, b)| (*a, *b))
                        .chain(including.into_iter()),
                )
            }
        }
    }

    pub fn join(self, other: Self) -> Self {
        Self {
            ranges_in_set: self
                .ranges_in_set
                .into_iter()
                // Zipper merge the iterators, ordering by the first value in the range
                .merge_join_by(
                    other.ranges_in_set.into_iter(),
                    |(first1, _), (first2, _)| first1.cmp(first2),
                )
                // Combine ranges with the same first value,
                // so every range has a distinct first value
                .map(|range| match range {
                    itertools::EitherOrBoth::Both(r1, r2) => (r1.0, r1.1.max(r2.1)),
                    itertools::EitherOrBoth::Left(r) => r,
                    itertools::EitherOrBoth::Right(r) => r,
                })
                // Merge all overlapping ranges
                .coalesce(|range1, range2| {
                    if range1.1 >= range2.0 || range1.1.checked_add(&T::one()) == Some(range2.0) {
                        Ok((range1.0, range1.1.max(range2.1)))
                    } else {
                        Err((range1, range2))
                    }
                })
                .collect(),
        }
    }
}

impl IntegerSet<i64> {
    /// Number of represented integers, including both endpoints of every range.
    pub fn len(&self) -> u128 {
        self.ranges_in_set
            .iter()
            .map(|(&low, &high)| (i128::from(high) - i128::from(low) + 1) as u128)
            .sum()
    }
}

impl<T: PrimInt + CheckedAdd> IntegerSet<T> {
    pub fn checked_add(self, other: T) -> Option<IntegerSet<T>> {
        if let Some((low, high)) = self.bounds() {
            if low.checked_add(&other).is_none() || high.checked_add(&other).is_none() {
                return None;
            }
        }

        Some(IntegerSet {
            ranges_in_set: self
                .ranges_in_set
                .into_iter()
                .map(|(low, high)| (low + other, high + other))
                .collect(),
        })
    }
}

impl<T: PrimInt + CheckedNeg + Neg + Signed> IntegerSet<T> {
    pub fn checked_neg(self) -> Option<IntegerSet<T>> {
        if let Some((low, high)) = self.bounds() {
            if low.checked_neg().is_none() || high.checked_neg().is_none() {
                return None;
            }
        }

        Some(IntegerSet {
            ranges_in_set: self
                .ranges_in_set
                .into_iter()
                .rev()
                .map(|(low, high)| (Neg::neg(high), Neg::neg(low)))
                .collect(),
        })
    }
}
