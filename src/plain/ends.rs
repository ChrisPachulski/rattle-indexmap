//! The ends of the map, and the methods that also give a key or a position. This is `../ends.rt` without its contracts, for
//! cargo. `oracle/tests/twin.rs` compares the two.

use std::hash::Hash;

use crate::lookup::Lookup;
use crate::map::IndexMap;

impl<K, V> IndexMap<K, V> {
    pub fn reserve(&mut self, more: usize) {
        self.raw.reserve(more);
    }

    pub fn clear(&mut self) {
        self.raw.clear();
    }

    pub fn first(&self) -> Option<(&K, &V)> {
        self.get_index(0)
    }

    pub fn last(&self) -> Option<(&K, &V)> {
        self.get_index(self.len().checked_sub(1)?)
    }

    /// Removes the last entry.
    pub fn pop(&mut self) -> Option<(K, V)> {
        self.swap_remove_index(self.len().checked_sub(1)?)
    }
}

impl<K: Hash + Eq, V> IndexMap<K, V> {
    /// The key that the map has, and its value.
    pub fn get_key_value<Q: Lookup<K>>(&self, key: Q) -> Option<(&K, &V)> {
        self.get_index(self.get_index_of(key)?)
    }

    pub fn get_full<Q: Lookup<K>>(&self, key: Q) -> Option<(usize, &K, &V)> {
        let index = self.get_index_of(key)?;
        let (key, value) = self.get_index(index)?;
        Some((index, key, value))
    }

    /// As `insert`, and gives the key's position too.
    pub fn insert_full(&mut self, key: K, value: V) -> (usize, Option<V>) {
        let (hash, found) = self.find(&key);
        match found {
            Some(index) => {
                let old = std::mem::replace(&mut self.raw.entries[index].1, value);
                (index, Some(old))
            }
            None => (self.push(hash, key, value), None),
        }
    }

    pub fn shift_remove_entry<Q: Lookup<K>>(&mut self, key: Q) -> Option<(K, V)> {
        self.shift_remove_index(self.get_index_of(key)?)
    }

    pub fn swap_remove_entry<Q: Lookup<K>>(&mut self, key: Q) -> Option<(K, V)> {
        self.swap_remove_index(self.get_index_of(key)?)
    }

    /// Removes `key`, moves the entries after it up by one, and gives the position that it had.
    pub fn shift_remove_full<Q: Lookup<K>>(&mut self, key: Q) -> Option<(usize, K, V)> {
        let index = self.get_index_of(key)?;
        let (key, value) = self.shift_remove_index(index)?;
        Some((index, key, value))
    }

    /// Removes `key`, puts the last entry in its place, and gives the position that it had.
    pub fn swap_remove_full<Q: Lookup<K>>(&mut self, key: Q) -> Option<(usize, K, V)> {
        let index = self.get_index_of(key)?;
        let (key, value) = self.swap_remove_index(index)?;
        Some((index, key, value))
    }
}
