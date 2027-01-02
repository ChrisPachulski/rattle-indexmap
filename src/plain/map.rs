//! The map. This is `../map.rt` without its contracts, for cargo. `oracle/tests/twin.rs` compares the two.

use std::hash::Hash;

use crate::hash::Keys;
use crate::iter::{Iter, IterMut};
use crate::lookup::Lookup;
use crate::raw::Raw;

/// A hash map that iterates in the order its keys were first inserted.
pub struct IndexMap<K, V> {
    pub(crate) raw: Raw<K, V>,
    pub(crate) keys: Keys,
}

impl<K, V> IndexMap<K, V> {
    /// A map whose hash has these keys in place of random ones. `new` asks the system for some, so code that may do no IO
    /// needs this one. Whoever can guess the numbers can pick keys that make the map slow.
    pub fn with_seed(first: u64, second: u64) -> IndexMap<K, V> {
        IndexMap { raw: Raw::new(), keys: Keys::of(first, second) }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.raw.entries.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.raw.entries.is_empty()
    }

    /// All entries, in order.
    pub fn iter(&self) -> Iter<'_, K, V> {
        Iter::new(self.raw.entries.as_slice())
    }

    pub fn iter_mut(&mut self) -> IterMut<'_, K, V> {
        IterMut::new(self.raw.entries.as_mut_slice())
    }

    /// The entry at a position in the order.
    pub fn get_index(&self, index: usize) -> Option<(&K, &V)> {
        match self.raw.entries.get(index) {
            Some(entry) => Some((&entry.0, &entry.1)),
            None => None,
        }
    }

    pub(crate) fn push(&mut self, hash: u64, key: K, value: V) -> usize {
        self.raw.push(hash, key, value);
        self.raw.entries.len() - 1
    }

    /// Removes the entry at a position, and moves those after it up by one.
    pub fn shift_remove_index(&mut self, index: usize) -> Option<(K, V)> {
        if index >= self.raw.entries.len() {
            return None;
        }
        Some(self.raw.take_shifting(index))
    }

    /// Removes the entry at a position, and puts the last one in its place.
    pub fn swap_remove_index(&mut self, index: usize) -> Option<(K, V)> {
        if index >= self.raw.entries.len() {
            return None;
        }
        Some(self.raw.take_swapping(index))
    }
}

impl<K: Hash + Eq, V> IndexMap<K, V> {
    /// The hash of `key`, and its position if the map has it.
    #[inline]
    pub(crate) fn find<Q: Lookup<K>>(&self, key: Q) -> (u64, Option<usize>) {
        let hash = key.hash_with(&self.keys);
        (hash, self.raw.find(hash, |own: &K| key.is(own)))
    }

    /// The position of `key` in the order.
    pub fn get_index_of<Q: Lookup<K>>(&self, key: Q) -> Option<usize> {
        if self.raw.entries.is_empty() {
            return None;
        }
        self.find(key).1
    }

    pub fn contains_key<Q: Lookup<K>>(&self, key: Q) -> bool {
        self.get_index_of(key).is_some()
    }

    pub fn get<Q: Lookup<K>>(&self, key: Q) -> Option<&V> {
        match self.get_index_of(key) {
            Some(position) => Some(&self.raw.entries[position].1),
            None => None,
        }
    }

    pub fn get_mut<Q: Lookup<K>>(&mut self, key: Q) -> Option<&mut V> {
        match self.get_index_of(key) {
            Some(position) => Some(&mut self.raw.entries[position].1),
            None => None,
        }
    }

    /// Sets the value of `key`. A key that is new goes to the end; one that the map has keeps its
    /// place (and the key it was inserted with), and its old value is returned.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let (hash, found) = self.find(&key);
        match found {
            Some(position) => Some(std::mem::replace(&mut self.raw.entries[position].1, value)),
            None => {
                self.raw.push(hash, key, value);
                None
            }
        }
    }

    /// Removes `key`, and moves the entries after it up by one.
    pub fn shift_remove<Q: Lookup<K>>(&mut self, key: Q) -> Option<V> {
        match self.get_index_of(key) {
            Some(position) => Some(self.raw.take_shifting(position).1),
            None => None,
        }
    }

    /// Removes `key` and puts the last entry in its place.
    pub fn swap_remove<Q: Lookup<K>>(&mut self, key: Q) -> Option<V> {
        match self.get_index_of(key) {
            Some(position) => Some(self.raw.take_swapping(position).1),
            None => None,
        }
    }
}