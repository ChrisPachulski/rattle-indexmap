//! The set: a map whose values say nothing.

use std::cmp::Ordering;
use std::fmt;
use std::hash::Hash;
use std::ops::{Index, RangeBounds};
use std::slice;

use crate::iter;
use crate::lookup::Lookup;
use crate::map::IndexMap;

/// A hash set that iterates in the order its values were first inserted.
pub struct IndexSet<T> {
    map: IndexMap<T, ()>,
}

/// The values of a set, in order.
pub struct SetIter<'a, T> {
    entries: slice::Iter<'a, (T, ())>,
}

pub struct SetIntoIter<T> {
    entries: iter::IntoIter<T, ()>,
}

impl<T> IndexSet<T> {
    pub fn new() -> IndexSet<T> {
        IndexSet { map: IndexMap::new() }
    }

    pub fn with_capacity(count: usize) -> IndexSet<T> {
        IndexSet { map: IndexMap::with_capacity(count) }
    }

    pub fn capacity(&self) -> usize {
        self.map.capacity()
    }

    pub fn reserve(&mut self, more: usize) {
        self.map.reserve(more);
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    pub fn clear(&mut self) {
        self.map.clear();
    }

    pub fn truncate(&mut self, count: usize) {
        self.map.truncate(count);
    }

    pub fn iter(&self) -> SetIter<'_, T> {
        SetIter { entries: self.map.raw.entries.iter() }
    }

    /// The value at a position in the order.
    pub fn get_index(&self, index: usize) -> Option<&T> {
        Some(self.map.get_index(index)?.0)
    }

    pub fn first(&self) -> Option<&T> {
        Some(self.map.first()?.0)
    }

    pub fn last(&self) -> Option<&T> {
        Some(self.map.last()?.0)
    }

    /// Removes the last value.
    pub fn pop(&mut self) -> Option<T> {
        Some(self.map.pop()?.0)
    }

    /// Removes the value at a position, and moves those after it up by one.
    pub fn shift_remove_index(&mut self, index: usize) -> Option<T> {
        Some(self.map.shift_remove_index(index)?.0)
    }

    /// Removes the value at a position, and puts the last one in its place.
    pub fn swap_remove_index(&mut self, index: usize) -> Option<T> {
        Some(self.map.swap_remove_index(index)?.0)
    }

    /// Keeps the values for which `keep` returns true, in order.
    pub fn retain<F: FnMut(&T) -> bool>(&mut self, mut keep: F) {
        self.map.retain(|value, _| keep(value));
    }

    /// Removes the values in a range, and gives them in order.
    pub fn drain<R: RangeBounds<usize>>(&mut self, range: R) -> SetIntoIter<T> {
        SetIntoIter { entries: self.map.drain(range) }
    }

    /// Removes the values from a position on, and gives a set of them.
    pub fn split_off(&mut self, at: usize) -> IndexSet<T> {
        IndexSet { map: self.map.split_off(at) }
    }

    pub fn reverse(&mut self) {
        self.map.reverse();
    }

    pub fn move_index(&mut self, from: usize, to: usize) {
        self.map.move_index(from, to);
    }

    pub fn swap_indices(&mut self, a: usize, b: usize) {
        self.map.swap_indices(a, b);
    }

    /// Sorts the values. Equal ones keep their order.
    pub fn sort(&mut self)
    where
        T: Ord,
    {
        self.map.sort_keys();
    }

    pub fn sort_by<F: FnMut(&T, &T) -> Ordering>(&mut self, mut compare: F) {
        self.map.sort_by(|a, _, b, _| compare(a, b));
    }

    /// Where `value` is in a set that is sorted, or where it would go.
    pub fn binary_search(&self, value: &T) -> Result<usize, usize>
    where
        T: Ord,
    {
        self.map.binary_search_keys(value)
    }
}

impl<T: Hash + Eq> IndexSet<T> {
    /// Adds a value at the end. False if the set has it, and then nothing changes.
    pub fn insert(&mut self, value: T) -> bool {
        self.insert_full(value).1
    }

    /// As `insert`, and gives the value's position too.
    pub fn insert_full(&mut self, value: T) -> (usize, bool) {
        let (hash, found) = self.map.find(&value);
        match found {
            Some(index) => (index, false),
            None => (self.map.push(hash, value, ()), true),
        }
    }

    /// Inserts where the value goes in a set that is sorted.
    pub fn insert_sorted(&mut self, value: T) -> (usize, bool)
    where
        T: Ord,
    {
        let (index, old) = self.map.insert_sorted(value, ());
        (index, old.is_none())
    }

    /// Puts the value before the one that is at `index` now. One that the set has moves there.
    pub fn insert_before(&mut self, index: usize, value: T) -> (usize, bool) {
        let (index, old) = self.map.insert_before(index, value, ());
        (index, old.is_none())
    }

    /// Puts the value at a position. One that the set has moves there.
    pub fn shift_insert(&mut self, index: usize, value: T) -> bool {
        self.map.shift_insert(index, value, ()).is_none()
    }

    /// Adds a value in place of an equal one, which is given.
    pub fn replace(&mut self, value: T) -> Option<T> {
        self.replace_full(value).1
    }

    pub fn replace_full(&mut self, value: T) -> (usize, Option<T>) {
        let (hash, found) = self.map.find(&value);
        match found {
            Some(index) => {
                let old = std::mem::replace(&mut self.map.raw.entries[index].0, value);
                (index, Some(old))
            }
            None => (self.map.push(hash, value, ()), None),
        }
    }

    pub fn contains<Q: Lookup<T>>(&self, value: Q) -> bool {
        self.map.contains_key(value)
    }

    /// The equal value that the set has.
    pub fn get<Q: Lookup<T>>(&self, value: Q) -> Option<&T> {
        Some(self.map.get_key_value(value)?.0)
    }

    pub fn get_full<Q: Lookup<T>>(&self, value: Q) -> Option<(usize, &T)> {
        let (index, value, _) = self.map.get_full(value)?;
        Some((index, value))
    }

    pub fn get_index_of<Q: Lookup<T>>(&self, value: Q) -> Option<usize> {
        self.map.get_index_of(value)
    }

    /// Removes a value, and moves those after it up by one. False if the set lacks it.
    pub fn shift_remove<Q: Lookup<T>>(&mut self, value: Q) -> bool {
        self.map.shift_remove(value).is_some()
    }

    /// Removes a value, and puts the last one in its place. False if the set lacks it.
    pub fn swap_remove<Q: Lookup<T>>(&mut self, value: Q) -> bool {
        self.map.swap_remove(value).is_some()
    }

    /// As `shift_remove`, and gives the value.
    pub fn shift_take<Q: Lookup<T>>(&mut self, value: Q) -> Option<T> {
        Some(self.map.shift_remove_entry(value)?.0)
    }

    /// As `swap_remove`, and gives the value.
    pub fn swap_take<Q: Lookup<T>>(&mut self, value: Q) -> Option<T> {
        Some(self.map.swap_remove_entry(value)?.0)
    }

    /// Moves all values of another set into this one.
    pub fn append(&mut self, other: &mut IndexSet<T>) {
        self.extend(other.drain(..));
    }

    /// The values that the other set lacks, in this one's order.
    pub fn difference<'a>(&'a self, other: &'a IndexSet<T>) -> impl DoubleEndedIterator<Item = &'a T> {
        self.iter().filter(move |value| !other.contains(*value))
    }

    /// The values that both have, in this one's order.
    pub fn intersection<'a>(&'a self, other: &'a IndexSet<T>) -> impl DoubleEndedIterator<Item = &'a T> {
        self.iter().filter(move |value| other.contains(*value))
    }

    /// This set's values, and then those that only the other one has.
    pub fn union<'a>(&'a self, other: &'a IndexSet<T>) -> impl DoubleEndedIterator<Item = &'a T> {
        self.iter().chain(other.difference(self))
    }

    /// The values that only this one has, and then those that only the other one has.
    pub fn symmetric_difference<'a>(&'a self, other: &'a IndexSet<T>) -> impl DoubleEndedIterator<Item = &'a T> {
        self.difference(other).chain(other.difference(self))
    }

    pub fn is_subset(&self, other: &IndexSet<T>) -> bool {
        self.len() <= other.len() && self.iter().all(|value| other.contains(value))
    }

    pub fn is_superset(&self, other: &IndexSet<T>) -> bool {
        other.is_subset(self)
    }

    pub fn is_disjoint(&self, other: &IndexSet<T>) -> bool {
        !self.iter().any(|value| other.contains(value))
    }
}

impl<T> Default for IndexSet<T> {
    fn default() -> IndexSet<T> {
        IndexSet::new()
    }
}

impl<T: Clone> Clone for IndexSet<T> {
    fn clone(&self) -> IndexSet<T> {
        IndexSet { map: self.map.clone() }
    }
}

impl<T: fmt::Debug> fmt::Debug for IndexSet<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}

/// The same values, in any order.
impl<T: Hash + Eq> PartialEq for IndexSet<T> {
    fn eq(&self, other: &IndexSet<T>) -> bool {
        self.len() == other.len() && self.is_subset(other)
    }
}

impl<T: Hash + Eq> Eq for IndexSet<T> {}

impl<T: Hash + Eq> Extend<T> for IndexSet<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, values: I) {
        for value in values {
            self.insert(value);
        }
    }
}

impl<T: Hash + Eq> FromIterator<T> for IndexSet<T> {
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> IndexSet<T> {
        let mut set: IndexSet<T> = IndexSet::new();
        set.extend(values);
        set
    }
}

impl<T: Hash + Eq, const N: usize> From<[T; N]> for IndexSet<T> {
    fn from(values: [T; N]) -> IndexSet<T> {
        values.into_iter().collect()
    }
}

/// Panics if there is no such position.
impl<T> Index<usize> for IndexSet<T> {
    type Output = T;

    fn index(&self, index: usize) -> &T {
        match self.get_index(index) {
            Some(value) => value,
            None => panic!("IndexSet: index out of bounds"),
        }
    }
}

impl<T> IntoIterator for IndexSet<T> {
    type Item = T;
    type IntoIter = SetIntoIter<T>;

    fn into_iter(self) -> SetIntoIter<T> {
        SetIntoIter { entries: self.map.into_iter() }
    }
}

impl<'a, T> IntoIterator for &'a IndexSet<T> {
    type Item = &'a T;
    type IntoIter = SetIter<'a, T>;

    fn into_iter(self) -> SetIter<'a, T> {
        self.iter()
    }
}

macro_rules! iterator {
    ([$($generics:tt)*] $name:ty, $item:ty, $entry:ident => $value:expr) => {
        impl<$($generics)*> Iterator for $name {
            type Item = $item;

            fn next(&mut self) -> Option<$item> {
                let $entry = self.entries.next()?;
                Some($value)
            }

            fn size_hint(&self) -> (usize, Option<usize>) {
                self.entries.size_hint()
            }
        }

        impl<$($generics)*> DoubleEndedIterator for $name {
            fn next_back(&mut self) -> Option<$item> {
                let $entry = self.entries.next_back()?;
                Some($value)
            }
        }

        impl<$($generics)*> ExactSizeIterator for $name {}
    };
}

iterator!(['a, T] SetIter<'a, T>, &'a T, entry => &entry.0);
iterator!([T] SetIntoIter<T>, T, entry => entry.0);

impl<'a, T> Clone for SetIter<'a, T> {
    fn clone(&self) -> SetIter<'a, T> {
        SetIter { entries: self.entries.clone() }
    }
}
