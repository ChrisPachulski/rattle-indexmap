//! The entries of a map, in order, with the table that finds them. It knows nothing of hashing or of `==`.
//! This is `../raw.rt` without its contracts, for cargo. `oracle/tests/twin.rs` compares the two.

use crate::table::Table;

#[derive(Clone)]
pub(crate) struct Raw<K, V> {
    pub(crate) entries: Vec<(K, V)>,
    table: Table,
}

/// An entry that is out of the map for a while. Its hash is kept, so that no key is hashed again.
pub(crate) struct Bucket<K, V> {
    hash: u64,
    pub(crate) key: K,
    pub(crate) value: V,
}

impl<K, V> Raw<K, V> {
    pub(crate) fn new() -> Raw<K, V> {
        Raw { entries: Vec::new(), table: Table::new() }
    }

    /// The position of an entry with this hash whose key is the one.
    #[inline]
    pub(crate) fn find<F: Fn(&K) -> bool>(&self, hash: u64, is_key: F) -> Option<usize> {
        let entries = self.entries.as_slice();
        self.table.find(hash, |position: usize| -> bool {
            is_key(&entries[position].0)
        })
    }

    /// Adds an entry whose key isn't there.
    #[inline]
    pub(crate) fn push(&mut self, hash: u64, key: K, value: V) {
        self.table.push(hash);
        self.entries.push((key, value));
    }

    /// Removes an entry, and moves those after it up by one.
    pub(crate) fn take_shifting(&mut self, position: usize) -> (K, V) {
        self.table.remove_shifting(position);
        self.entries.remove(position)
    }

    /// Removes an entry, and puts the last one in its place.
    pub(crate) fn take_swapping(&mut self, position: usize) -> (K, V) {
        self.table.remove_swapping(position);
        self.entries.swap_remove(position)
    }

    /// Lets `change` do what it will with the entries, and then finds them where they are.
    pub(crate) fn rearrange<R, F: FnOnce(&mut Vec<Bucket<K, V>>) -> R>(&mut self, change: F) -> R {
        let mut buckets: Vec<Bucket<K, V>> = Vec::with_capacity(self.entries.len());
        let mut position = 0;
        for (key, value) in std::mem::take(&mut self.entries) {
            buckets.push(Bucket { hash: self.table.hash_at(position), key, value });
            position += 1;
        }
        // If `change` panics, the map is empty.
        self.table.clear();
        let result = change(&mut buckets);
        self.add_all(buckets);
        result
    }

    /// Adds entries whose keys aren't there.
    pub(crate) fn add_all(&mut self, buckets: Vec<Bucket<K, V>>) {
        self.reserve(buckets.len());
        for bucket in buckets {
            self.push(bucket.hash, bucket.key, bucket.value);
        }
    }

    pub(crate) fn clear(&mut self) {
        self.table.clear();
        self.entries.clear();
    }

    pub(crate) fn reserve(&mut self, more: usize) {
        self.entries.reserve(more);
        self.table.reserve(more);
    }
}

impl<K, V> Bucket<K, V> {
    pub(crate) fn new(hash: u64, key: K, value: V) -> Bucket<K, V> {
        Bucket { hash, key, value }
    }

    pub(crate) fn into_entry(self) -> (K, V) {
        (self.key, self.value)
    }
}
