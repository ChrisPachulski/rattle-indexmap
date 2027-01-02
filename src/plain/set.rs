//! The set: a map whose values say nothing. This is `../set.rt` without its contracts, for cargo. `oracle/tests/twin.rs`
//! compares the two.

use std::hash::Hash;

use crate::lookup::Lookup;
use crate::map::IndexMap;

/// A hash set that iterates in the order its values were first inserted.
pub struct IndexSet<T> {
    pub(crate) map: IndexMap<T, ()>,
}

impl<T> IndexSet<T> {
    /// A set whose hash has these keys in place of random ones: see `IndexMap::with_seed`.
    pub fn with_seed(first: u64, second: u64) -> IndexSet<T> {
        IndexSet { map: IndexMap::with_seed(first, second) }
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

    /// The equal value that the set has.
    pub fn get<Q: Lookup<T>>(&self, value: Q) -> Option<&T> {
        Some(self.map.get_key_value(value)?.0)
    }

    pub fn get_index_of<Q: Lookup<T>>(&self, value: Q) -> Option<usize> {
        self.map.get_index_of(value)
    }

    /// As `shift_remove`, and gives the value.
    pub fn shift_take<Q: Lookup<T>>(&mut self, value: Q) -> Option<T> {
        Some(self.map.shift_remove_entry(value)?.0)
    }

    /// As `swap_remove`, and gives the value.
    pub fn swap_take<Q: Lookup<T>>(&mut self, value: Q) -> Option<T> {
        Some(self.map.swap_remove_entry(value)?.0)
    }
}
