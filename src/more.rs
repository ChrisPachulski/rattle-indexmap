//! The rest of the map's methods: those that lend, sort and move entries, and that change many at once.

use std::cmp::Ordering;
use std::hash::Hash;
use std::ops::{Bound, RangeBounds};

use crate::hash::Keys;
use crate::iter::IntoIter;
use crate::lookup::Lookup;
use crate::map::IndexMap;
use crate::raw::{Bucket, Raw};

impl<K, V> IndexMap<K, V> {
    /// A map with room for so many entries.
    pub fn with_capacity(count: usize) -> IndexMap<K, V> {
        let mut map = IndexMap {
            raw: Raw::new(),
            keys: Keys::new(),
        };
        map.reserve(count);
        map
    }

    /// How many entries there is room for. The table that finds them may grow before.
    pub fn capacity(&self) -> usize {
        self.raw.entries.capacity()
    }

    pub fn reserve(&mut self, more: usize) {
        self.raw.reserve(more);
    }

    pub fn clear(&mut self) {
        self.raw.clear();
    }

    /// Keeps only the first `count` entries.
    pub fn truncate(&mut self, count: usize) {
        while self.len() > count {
            self.pop();
        }
    }

    pub fn keys(&self) -> impl DoubleEndedIterator<Item = &K> + ExactSizeIterator {
        self.raw.entries.iter().map(|entry| &entry.0)
    }

    pub fn into_keys(self) -> impl DoubleEndedIterator<Item = K> + ExactSizeIterator {
        self.raw.entries.into_iter().map(|entry| entry.0)
    }

    pub fn values(&self) -> impl DoubleEndedIterator<Item = &V> + ExactSizeIterator {
        self.raw.entries.iter().map(|entry| &entry.1)
    }

    pub fn values_mut(&mut self) -> impl DoubleEndedIterator<Item = &mut V> + ExactSizeIterator {
        self.raw.entries.iter_mut().map(|entry| &mut entry.1)
    }

    pub fn into_values(self) -> impl DoubleEndedIterator<Item = V> + ExactSizeIterator {
        self.raw.entries.into_iter().map(|entry| entry.1)
    }

    pub fn get_index_mut(&mut self, index: usize) -> Option<(&K, &mut V)> {
        match self.raw.entries.get_mut(index) {
            Some(entry) => Some((&entry.0, &mut entry.1)),
            None => None,
        }
    }

    pub fn first(&self) -> Option<(&K, &V)> {
        self.get_index(0)
    }

    pub fn first_mut(&mut self) -> Option<(&K, &mut V)> {
        self.get_index_mut(0)
    }

    pub fn last(&self) -> Option<(&K, &V)> {
        self.get_index(self.len().checked_sub(1)?)
    }

    pub fn last_mut(&mut self) -> Option<(&K, &mut V)> {
        self.get_index_mut(self.len().checked_sub(1)?)
    }

    /// Removes the last entry.
    pub fn pop(&mut self) -> Option<(K, V)> {
        self.swap_remove_index(self.len().checked_sub(1)?)
    }

    /// Keeps the entries for which `keep` returns true, in order.
    pub fn retain<F: FnMut(&K, &mut V) -> bool>(&mut self, mut keep: F) {
        self.raw
            .rearrange(|all| all.retain_mut(|entry| keep(&entry.key, &mut entry.value)));
    }

    /// Removes the entries in a range, and gives them in order.
    pub fn drain<R: RangeBounds<usize>>(&mut self, range: R) -> IntoIter<K, V> {
        let len = self.len();
        let start = match range.start_bound() {
            Bound::Included(start) => *start,
            Bound::Excluded(before) => before.checked_add(1).expect("range start index overflows"),
            Bound::Unbounded => 0,
        };
        let end = match range.end_bound() {
            Bound::Included(last) => last.checked_add(1).expect("range end index overflows"),
            Bound::Excluded(end) => *end,
            Bound::Unbounded => len,
        };
        assert!(start <= end && end <= len, "range {}..{} out of range for a map of length {}", start, end, len);
        let taken: Vec<(K, V)> = self
            .raw
            .rearrange(|all| all.drain(start..end).map(|entry| entry.into_entry()).collect());
        IntoIter::new(taken)
    }

    /// Removes the entries from a position on, and gives a map of them.
    pub fn split_off(&mut self, at: usize) -> IndexMap<K, V> {
        let len = self.len();
        assert!(at <= len, "index out of bounds: the len is {} but the index is {}", len, at);
        let rest = self.raw.rearrange(|all| all.split_off(at));
        let mut raw = Raw::new();
        raw.add_all(rest);
        IndexMap {
            raw,
            keys: self.keys,
        }
    }

    pub fn reverse(&mut self) {
        self.raw.rearrange(|all| all.reverse());
    }

    /// Moves an entry to another position, and those between by one. Panics if either is out of range.
    pub fn move_index(&mut self, from: usize, to: usize) {
        let len = self.len();
        assert!(from < len && to < len, "index out of bounds");
        if from == to {
            return;
        }
        self.raw.rearrange(|all| {
            let entry = all.remove(from);
            all.insert(to, entry);
        });
    }

    /// Lets two entries change places. Panics if either is out of range.
    pub fn swap_indices(&mut self, a: usize, b: usize) {
        let len = self.len();
        assert!(a < len && b < len, "index out of bounds");
        if a != b {
            self.raw.rearrange(|all| all.swap(a, b));
        }
    }

    /// Sorts the entries. Equal ones keep their order.
    pub fn sort_by<F: FnMut(&K, &V, &K, &V) -> Ordering>(&mut self, mut compare: F) {
        self.raw
            .rearrange(|all| all.sort_by(|a, b| compare(&a.key, &a.value, &b.key, &b.value)));
    }

    pub fn sort_unstable_by<F: FnMut(&K, &V, &K, &V) -> Ordering>(&mut self, mut compare: F) {
        self.raw.rearrange(|all| {
            all.sort_unstable_by(|a, b| compare(&a.key, &a.value, &b.key, &b.value));
        });
    }

    pub fn sort_by_key<T: Ord, F: FnMut(&K, &V) -> T>(&mut self, mut key: F) {
        self.raw
            .rearrange(|all| all.sort_by(|a, b| key(&a.key, &a.value).cmp(&key(&b.key, &b.value))));
    }

    pub fn sort_keys(&mut self)
    where
        K: Ord,
    {
        self.raw.rearrange(|all| all.sort_by(|a, b| a.key.cmp(&b.key)));
    }

    /// The entries in the order that `compare` gives.
    pub fn sorted_by<F: FnMut(&K, &V, &K, &V) -> Ordering>(self, mut compare: F) -> IntoIter<K, V> {
        let mut entries = self.raw.entries;
        entries.sort_by(|a, b| compare(&a.0, &a.1, &b.0, &b.1));
        IntoIter::new(entries)
    }

    /// Where `key` is in a map whose keys are sorted, or where it would go.
    pub fn binary_search_keys(&self, key: &K) -> Result<usize, usize>
    where
        K: Ord,
    {
        self.raw.entries.binary_search_by(|entry| entry.0.cmp(key))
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

    pub fn get_full_mut<Q: Lookup<K>>(&mut self, key: Q) -> Option<(usize, &K, &mut V)> {
        let index = self.get_index_of(key)?;
        let (key, value) = self.get_index_mut(index)?;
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

    /// Inserts where `key` goes in a map whose keys are sorted.
    pub fn insert_sorted(&mut self, key: K, value: V) -> (usize, Option<V>)
    where
        K: Ord,
    {
        match self.binary_search_keys(&key) {
            Ok(index) => (index, self.insert(key, value)),
            Err(index) => self.insert_before(index, key, value),
        }
    }

    /// Puts `key` before the entry that is at `index` now, or at the end if that is the length. One that the map
    /// has moves there. Gives its position after that, and its old value. Panics if `index` is out of range.
    pub fn insert_before(&mut self, index: usize, key: K, value: V) -> (usize, Option<V>) {
        let len = self.len();
        assert!(index <= len, "index out of bounds: the len is {} but the index is {}. Expected index <= len", len, index);
        match self.find(&key) {
            (_, Some(from)) => {
                let to = if from < index { index - 1 } else { index };
                self.move_index(from, to);
                let old = std::mem::replace(&mut self.raw.entries[to].1, value);
                (to, Some(old))
            }
            (hash, None) => {
                self.raw
                    .rearrange(|all| all.insert(index, Bucket::new(hash, key, value)));
                (index, None)
            }
        }
    }

    /// Puts `key` at a position. One that the map has moves there, and its old value is given. Panics if `index`
    /// is out of range.
    pub fn shift_insert(&mut self, index: usize, key: K, value: V) -> Option<V> {
        let len = self.len();
        match self.find(&key) {
            (_, Some(from)) => {
                assert!(index < len, "index out of bounds: the len is {} but the index is {}", len, index);
                self.move_index(from, index);
                Some(std::mem::replace(&mut self.raw.entries[index].1, value))
            }
            (hash, None) => {
                assert!(index <= len, "index out of bounds: the len is {} but the index is {}. Expected index <= len", len, index);
                self.raw
                    .rearrange(|all| all.insert(index, Bucket::new(hash, key, value)));
                None
            }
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

    /// Moves all entries of another map into this one, as `insert` does.
    pub fn append(&mut self, other: &mut IndexMap<K, V>) {
        self.extend(other.drain(..));
    }
}
