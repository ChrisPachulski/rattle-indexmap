//! What the map has of the standard library's traits.

use std::fmt;
use std::hash::Hash;
use std::ops::Index;

use crate::iter::{IntoIter, Iter, IterMut};
use crate::lookup::Lookup;
use crate::map::IndexMap;

impl<K, V> Default for IndexMap<K, V> {
    fn default() -> IndexMap<K, V> {
        IndexMap::new()
    }
}

impl<K: Clone, V: Clone> Clone for IndexMap<K, V> {
    fn clone(&self) -> IndexMap<K, V> {
        IndexMap {
            raw: self.raw.clone(),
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
        let items = items.into_iter();
        // Some of them may be there already.
        let least = items.size_hint().0;
        self.reserve(if self.is_empty() { least } else { least / 2 + least % 2 });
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
        IntoIter::new(self.raw.entries)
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
