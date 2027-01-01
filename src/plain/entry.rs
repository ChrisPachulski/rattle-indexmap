//! A key's place in a map. This is `../entry.rt` without its contracts, for cargo. `oracle/tests/twin.rs` compares the two.

use std::hash::Hash;

use crate::map::IndexMap;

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

impl<K: Hash + Eq, V> IndexMap<K, V> {
    pub fn entry(&mut self, key: K) -> Entry<'_, K, V> {
        let (hash, found) = self.find(&key);
        match found {
            Some(position) => Entry::Occupied(OccupiedEntry { map: self, position }),
            None => Entry::Vacant(VacantEntry { map: self, hash, key }),
        }
    }
}

impl<'a, K, V> OccupiedEntry<'a, K, V> {
    /// The key that the map has.
    pub fn key(&self) -> &K {
        &self.map.raw.entries[self.position].0
    }

    /// The position in the order.
    pub fn index(&self) -> usize {
        self.position
    }

    pub fn get(&self) -> &V {
        &self.map.raw.entries[self.position].1
    }

    pub fn get_mut(&mut self) -> &mut V {
        &mut self.map.raw.entries[self.position].1
    }

    pub fn into_mut(self) -> &'a mut V {
        &mut self.map.raw.entries[self.position].1
    }

    /// Sets the value, and gives the old one.
    pub fn insert(&mut self, value: V) -> V {
        std::mem::replace(&mut self.map.raw.entries[self.position].1, value)
    }

    /// Moves the entries after it up by one.
    pub fn shift_remove(self) -> V {
        self.shift_remove_entry().1
    }

    pub fn shift_remove_entry(self) -> (K, V) {
        self.map.shift_remove_index(self.position).expect("the entry is there")
    }

    /// Puts the last entry in its place.
    pub fn swap_remove(self) -> V {
        self.swap_remove_entry().1
    }

    pub fn swap_remove_entry(self) -> (K, V) {
        self.map.swap_remove_index(self.position).expect("the entry is there")
    }
}

impl<'a, K, V> VacantEntry<'a, K, V> {
    pub fn key(&self) -> &K {
        &self.key
    }

    pub fn into_key(self) -> K {
        self.key
    }

    /// Where the key would go.
    pub fn index(&self) -> usize {
        self.map.raw.entries.len()
    }

    pub fn insert(self, value: V) -> &'a mut V {
        let VacantEntry { map, hash, key } = self;
        let position = map.push(hash, key, value);
        &mut map.raw.entries[position].1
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

    pub fn or_insert_with_key<F: FnOnce(&K) -> V>(self, make: F) -> &'a mut V {
        match self {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => {
                let value = make(&entry.key);
                entry.insert(value)
            }
        }
    }

    /// Changes the value, if the map has the key.
    pub fn and_modify<F: FnOnce(&mut V)>(mut self, change: F) -> Entry<'a, K, V> {
        if let Entry::Occupied(entry) = &mut self {
            change(entry.get_mut());
        }
        self
    }

    /// The key that the map has, or else the one that was asked for.
    pub fn key(&self) -> &K {
        match self {
            Entry::Occupied(entry) => entry.key(),
            Entry::Vacant(entry) => entry.key(),
        }
    }

    /// The key's position in the order, or the one that it would get.
    pub fn index(&self) -> usize {
        match self {
            Entry::Occupied(entry) => entry.index(),
            Entry::Vacant(entry) => entry.index(),
        }
    }
}

impl<'a, K, V: Default> Entry<'a, K, V> {
    pub fn or_default(self) -> &'a mut V {
        self.or_insert_with(V::default)
    }
}
