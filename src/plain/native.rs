//! A map over the same entries and table as the crate's `IndexMap`, for a key whose `==` and hash keep their laws.
//! So its contracts say which key is found.

use std::hash::{BuildHasher, Hash, Hasher};

use crate::iter::Iter;
use crate::raw::Raw;

/// A hash map that iterates in the order its keys were first inserted. A contract sees the entries, in order.
pub struct IndexMap<K: Hash + Eq, V, S: BuildHasher> {
    raw: Raw<K, V>,
    hasher: S,
}

impl<K: Hash + Eq, V, S: BuildHasher> IndexMap<K, V, S> {
    pub fn with_hasher(hasher: S) -> IndexMap<K, V, S> {
        IndexMap { raw: Raw::new(), hasher }
    }

    pub fn len(&self) -> usize {
        self.raw.entries.len()
    }

    /// All entries, in order. No two of them have equal keys.
    pub fn iter(&self) -> Iter<'_, K, V> {
        Iter::new(self.raw.entries.as_slice())
    }

    /// The entry at a position in the order.
    pub fn get_index(&self, index: usize) -> Option<(&K, &V)> {
        match self.raw.entries.get(index) {
            Some(entry) => Some((&entry.0, &entry.1)),
            None => None,
        }
    }

    /// The hash of `key`, and its position if the map has it.
    fn find(&self, key: &K) -> (u64, Option<usize>) {
        let mut hasher = self.hasher.build_hasher();
        key.hash(&mut hasher);
        let hash = hasher.finish();
        let found = self.raw.find(hash, |own: &K| -> bool {
            key == own
        });
        (hash, found)
    }

    /// The position of `key` in the order.
    pub fn get_index_of(&self, key: &K) -> Option<usize> {
        self.find(key).1
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        match self.find(key).1 {
            Some(at) => Some(&self.raw.entries[at].1),
            None => None,
        }
    }

    /// Sets the value of `key`. A key that is new goes to the end; one that the map has keeps its
    /// place (and the key it was inserted with), and its old value is returned.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let (hash, found) = self.find(&key);
        match found {
            Some(at) => Some(self.replace_at(at, value)),
            None => {
                self.push(hash, key, value);
                None
            }
        }
    }

    fn replace_at(&mut self, at: usize, value: V) -> V {
        std::mem::replace(self.value_at(at), value)
    }

    fn value_at(&mut self, at: usize) -> &mut V {
        &mut self.raw.entries[at].1
    }

    fn push(&mut self, hash: u64, key: K, value: V) {
        self.raw.push(hash, key, value);
    }

    fn take_shifting(&mut self, at: usize) -> (K, V) {
        self.raw.take_shifting(at)
    }

    fn take_swapping(&mut self, at: usize) -> (K, V) {
        self.raw.take_swapping(at)
    }

    /// The place of `key`, which may be a new one.
    pub fn entry(&mut self, key: K) -> Entry<'_, K, V, S> {
        let (hash, found) = self.find(&key);
        Entry { map: self, key, hash, found }
    }

    /// Removes `key`, and moves the entries after it up by one.
    pub fn shift_remove(&mut self, key: &K) -> Option<V> {
        match self.find(key).1 {
            Some(at) => Some(self.take_shifting(at).1),
            None => None,
        }
    }

    /// Removes `key` and puts the last entry in its place.
    pub fn swap_remove(&mut self, key: &K) -> Option<V> {
        match self.find(key).1 {
            Some(at) => Some(self.take_swapping(at).1),
            None => None,
        }
    }

    /// Removes the entry at a position, and moves those after it up by one.
    pub fn shift_remove_index(&mut self, index: usize) -> Option<(K, V)> {
        if index >= self.raw.entries.len() {
            return None;
        }
        Some(self.take_shifting(index))
    }

    /// Removes the entry at a position, and puts the last one in its place.
    pub fn swap_remove_index(&mut self, index: usize) -> Option<(K, V)> {
        if index >= self.raw.entries.len() {
            return None;
        }
        Some(self.take_swapping(index))
    }
}

/// A key's place in a map. A contract sees the map and the key.
pub struct Entry<'a, K: Hash + Eq, V, S: BuildHasher> {
    map: &'a mut IndexMap<K, V, S>,
    key: K,
    hash: u64,
    found: Option<usize>,
}

impl<'a, K: Hash + Eq, V, S: BuildHasher> Entry<'a, K, V, S> {
    /// The value of the key. If the map lacks the key, it is added at the end with the value that `make` gives.
    pub fn or_insert_with<F: FnOnce() -> V>(self, make: F) -> &'a mut V {
        let Entry { map, key, hash, found } = self;
        match found {
            Some(at) => map.value_at(at),
            None => {
                map.push(hash, key, make());
                let at = map.len() - 1;
                map.value_at(at)
            }
        }
    }

    pub fn or_insert(self, value: V) -> &'a mut V {
        self.or_insert_with(move || -> V {
            value
        })
    }

    pub fn or_default(self) -> &'a mut V
    where
        V: Default,
    {
        self.or_insert_with(V::default)
    }
}
