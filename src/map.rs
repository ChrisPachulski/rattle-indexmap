use std::fmt;
use std::hash::Hash;
use std::ops::Index;

use crate::hash::Keys;
use crate::iter::{IntoIter, Iter, IterMut};
use crate::lookup::Lookup;
use crate::table::Table;

/// One key with its value. The hash is kept, so moving entries never hashes a key again.
#[derive(Clone)]
pub(crate) struct Bucket<K, V> {
    pub(crate) hash: u64,
    pub(crate) key: K,
    pub(crate) value: V,
}

/// A hash map that iterates in the order its keys were first inserted.
pub struct IndexMap<K, V> {
    entries: Vec<Bucket<K, V>>,
    table: Table,
    keys: Keys,
}

impl<K, V> IndexMap<K, V> {
    pub fn new() -> IndexMap<K, V> {
        IndexMap {
            entries: Vec::new(),
            table: Table::new(),
            keys: Keys::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn iter(&self) -> Iter<'_, K, V> {
        Iter::new(self.entries.as_slice())
    }

    pub fn iter_mut(&mut self) -> IterMut<'_, K, V> {
        IterMut::new(self.entries.as_mut_slice())
    }

    pub fn keys(&self) -> impl DoubleEndedIterator<Item = &K> + ExactSizeIterator {
        self.entries.iter().map(|entry| &entry.key)
    }

    pub fn values(&self) -> impl DoubleEndedIterator<Item = &V> + ExactSizeIterator {
        self.entries.iter().map(|entry| &entry.value)
    }

    pub fn into_values(self) -> impl DoubleEndedIterator<Item = V> + ExactSizeIterator {
        self.entries.into_iter().map(|entry| entry.value)
    }

    /// The entry at a position in the order.
    pub fn get_index(&self, index: usize) -> Option<(&K, &V)> {
        self.entries
            .get(index)
            .map(|entry| (&entry.key, &entry.value))
    }

    /// Removes the entry at a position, and moves those after it up by one.
    pub fn shift_remove_index(&mut self, index: usize) -> Option<(K, V)> {
        if index >= self.entries.len() {
            return None;
        }
        Some(self.take_shifting(index))
    }

    /// Keeps the entries for which `keep` returns true, in order.
    pub fn retain<F: FnMut(&K, &mut V) -> bool>(&mut self, mut keep: F) {
        let before = self.entries.len();
        self.entries
            .retain_mut(|entry| keep(&entry.key, &mut entry.value));
        if self.entries.len() < before {
            self.rebuild(self.entries.len());
        }
    }

    /// Fills the table again from the list, with room for `count` entries.
    fn rebuild(&mut self, count: usize) {
        self.table.reset(count);
        for (position, entry) in self.entries.iter().enumerate() {
            self.table.insert(entry.hash, position);
        }
    }

    /// Adds an entry whose key is not in the map.
    pub(crate) fn push(&mut self, hash: u64, key: K, value: V) -> usize {
        let position = self.entries.len();
        if self.table.is_full_at(position + 1) {
            self.rebuild(position + 1);
        }
        self.table.insert(hash, position);
        self.entries.push(Bucket { hash, key, value });
        position
    }

    /// Takes `position` out of the table, not yet out of the list.
    fn forget(&mut self, position: usize) {
        let entries = self.entries.as_slice();
        self.table
            .remove(entries[position].hash, position, |other| {
                entries[other].hash
            });
    }

    fn take_shifting(&mut self, position: usize) -> (K, V) {
        self.forget(position);
        let moved = self.entries.len() - position - 1;
        // Going over a slot costs about a quarter of finding one, or less.
        if moved > self.table.len() / 4 {
            self.table.close_positions(position);
        } else {
            for later in position + 1..self.entries.len() {
                self.table
                    .move_position(self.entries[later].hash, later, later - 1);
            }
        }
        let entry = self.entries.remove(position);
        (entry.key, entry.value)
    }

    fn take_swapping(&mut self, position: usize) -> (K, V) {
        self.forget(position);
        let last = self.entries.len() - 1;
        if position != last {
            self.table
                .move_position(self.entries[last].hash, last, position);
        }
        let entry = self.entries.swap_remove(position);
        (entry.key, entry.value)
    }
}

impl<K: Hash + Eq, V> IndexMap<K, V> {
    /// The hash of `key`, and its position if the map has it.
    fn find<Q: Lookup<K>>(&self, key: Q) -> (u64, Option<usize>) {
        let hash = key.hash_with(&self.keys);
        let entries = self.entries.as_slice();
        let position = self.table.find(hash, |position| {
            let entry = &entries[position];
            entry.hash == hash && key.is(&entry.key)
        });
        (hash, position)
    }

    /// The position of `key` in the order.
    pub fn get_index_of<Q: Lookup<K>>(&self, key: Q) -> Option<usize> {
        if self.entries.is_empty() {
            return None;
        }
        self.find(key).1
    }

    pub fn contains_key<Q: Lookup<K>>(&self, key: Q) -> bool {
        self.get_index_of(key).is_some()
    }

    pub fn get<Q: Lookup<K>>(&self, key: Q) -> Option<&V> {
        match self.get_index_of(key) {
            Some(position) => Some(&self.entries[position].value),
            None => None,
        }
    }

    pub fn get_mut<Q: Lookup<K>>(&mut self, key: Q) -> Option<&mut V> {
        match self.get_index_of(key) {
            Some(position) => Some(&mut self.entries[position].value),
            None => None,
        }
    }

    /// Sets the value of `key`. A key that is new goes to the end; one that the map has keeps its
    /// place (and the key it was inserted with), and its old value is returned.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let (hash, found) = self.find(&key);
        match found {
            Some(position) => {
                let slot = &mut self.entries[position].value;
                Some(std::mem::replace(slot, value))
            }
            None => {
                self.push(hash, key, value);
                None
            }
        }
    }

    /// Removes `key` and moves every entry after it up by one, so the order is kept.
    pub fn shift_remove<Q: Lookup<K>>(&mut self, key: Q) -> Option<V> {
        match self.get_index_of(key) {
            Some(position) => Some(self.take_shifting(position).1),
            None => None,
        }
    }

    /// Removes `key` and puts the last entry in its place.
    pub fn swap_remove<Q: Lookup<K>>(&mut self, key: Q) -> Option<V> {
        match self.get_index_of(key) {
            Some(position) => Some(self.take_swapping(position).1),
            None => None,
        }
    }

    pub fn entry(&mut self, key: K) -> Entry<'_, K, V> {
        let (hash, found) = self.find(&key);
        match found {
            Some(position) => Entry::Occupied(OccupiedEntry {
                map: self,
                position,
            }),
            None => Entry::Vacant(VacantEntry {
                map: self,
                hash,
                key,
            }),
        }
    }
}

/// A key's place in the map, whether or not the map has the key.
pub enum Entry<'a, K, V> {
    Occupied(OccupiedEntry<'a, K, V>),
    Vacant(VacantEntry<'a, K, V>),
}

pub struct OccupiedEntry<'a, K, V> {
    map: &'a mut IndexMap<K, V>,
    position: usize,
}

pub struct VacantEntry<'a, K, V> {
    map: &'a mut IndexMap<K, V>,
    hash: u64,
    key: K,
}

impl<'a, K, V> OccupiedEntry<'a, K, V> {
    pub fn into_mut(self) -> &'a mut V {
        &mut self.map.entries[self.position].value
    }
}

impl<'a, K, V> VacantEntry<'a, K, V> {
    pub fn insert(self, value: V) -> &'a mut V {
        let position = self.map.push(self.hash, self.key, value);
        &mut self.map.entries[position].value
    }
}

impl<'a, K, V> Entry<'a, K, V> {
    pub fn or_insert(self, value: V) -> &'a mut V {
        match self {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => entry.insert(value),
        }
    }

    pub fn or_insert_with<F: FnOnce() -> V>(self, make: F) -> &'a mut V {
        match self {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => entry.insert(make()),
        }
    }
}

impl<'a, K, V: Default> Entry<'a, K, V> {
    pub fn or_default(self) -> &'a mut V {
        self.or_insert_with(V::default)
    }
}

impl<K, V> Default for IndexMap<K, V> {
    fn default() -> IndexMap<K, V> {
        IndexMap::new()
    }
}

impl<K: Clone, V: Clone> Clone for IndexMap<K, V> {
    fn clone(&self) -> IndexMap<K, V> {
        IndexMap {
            entries: self.entries.clone(),
            table: self.table.clone(),
            keys: self.keys,
        }
    }
}

impl<K: fmt::Debug, V: fmt::Debug> fmt::Debug for IndexMap<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

/// The same keys with equal values, in any order.
impl<K: Hash + Eq, V: PartialEq> PartialEq for IndexMap<K, V> {
    fn eq(&self, other: &IndexMap<K, V>) -> bool {
        self.len() == other.len()
            && self.iter().all(|(key, value)| match other.get(key) {
                Some(theirs) => value == theirs,
                None => false,
            })
    }
}

impl<K: Hash + Eq, V: Eq> Eq for IndexMap<K, V> {}

impl<K: Hash + Eq, V> Extend<(K, V)> for IndexMap<K, V> {
    fn extend<I: IntoIterator<Item = (K, V)>>(&mut self, items: I) {
        for (key, value) in items {
            self.insert(key, value);
        }
    }
}

impl<K: Hash + Eq, V> FromIterator<(K, V)> for IndexMap<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(items: I) -> IndexMap<K, V> {
        let mut map: IndexMap<K, V> = IndexMap::new();
        map.extend(items);
        map
    }
}

impl<K: Hash + Eq, V, const N: usize> From<[(K, V); N]> for IndexMap<K, V> {
    fn from(items: [(K, V); N]) -> IndexMap<K, V> {
        items.into_iter().collect()
    }
}

/// Panics if the map lacks the key.
impl<K: Hash + Eq, V, Q: Lookup<K>> Index<Q> for IndexMap<K, V> {
    type Output = V;

    fn index(&self, key: Q) -> &V {
        match self.get(key) {
            Some(value) => value,
            None => panic!("key not found in IndexMap"),
        }
    }
}

impl<K, V> IntoIterator for IndexMap<K, V> {
    type Item = (K, V);
    type IntoIter = IntoIter<K, V>;

    fn into_iter(self) -> IntoIter<K, V> {
        IntoIter::new(self.entries)
    }
}

impl<'a, K, V> IntoIterator for &'a IndexMap<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = Iter<'a, K, V>;

    fn into_iter(self) -> Iter<'a, K, V> {
        self.iter()
    }
}

impl<'a, K, V> IntoIterator for &'a mut IndexMap<K, V> {
    type Item = (&'a K, &'a mut V);
    type IntoIter = IterMut<'a, K, V>;

    fn into_iter(self) -> IterMut<'a, K, V> {
        self.iter_mut()
    }
}
