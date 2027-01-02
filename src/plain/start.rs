//! What picks random keys for the hash. This is `../start.rt` without its contracts, for cargo. `oracle/tests/twin.rs`
//! compares the two.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hash};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

use rattle_json::{De, FromJson, FromJsonKey, Result};

use crate::hash::Keys;
use crate::map::IndexMap;
use crate::raw::Raw;
use crate::set::IndexSet;

impl Keys {
    /// Random for the process, and different for each map.
    pub(crate) fn new() -> Keys {
        static RANDOM: OnceLock<(u64, u64)> = OnceLock::new();
        static MAPS: AtomicU64 = AtomicU64::new(0);
        let (first, second) = match RANDOM.get() {
            Some(keys) => *keys,
            None => {
                let random = RandomState::new();
                let keys = (random.hash_one(0u64), random.hash_one(1u64));
                *RANDOM.get_or_init(|| keys)
            }
        };
        Keys::of(first.wrapping_add(MAPS.fetch_add(1, Ordering::Relaxed)), second)
    }
}

impl<K, V> IndexMap<K, V> {
    pub fn new() -> IndexMap<K, V> {
        IndexMap { raw: Raw::new(), keys: Keys::new() }
    }

    /// A map with room for so many entries.
    pub fn with_capacity(count: usize) -> IndexMap<K, V> {
        let mut map = IndexMap::new();
        map.reserve(count);
        map
    }
}

impl<K, V> Default for IndexMap<K, V> {
    fn default() -> IndexMap<K, V> {
        IndexMap::new()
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

/// A repeated member keeps the first one's place and the last one's value, as indexmap's own `Deserialize` has it.
impl<K: FromJsonKey + Hash + Eq, V: FromJson> FromJson for IndexMap<K, V> {
    fn read_json(d: &mut De<'_>) -> Result<IndexMap<K, V>> {
        let mut map: IndexMap<K, V> = IndexMap::new();
        rattle_json::read_entries(d, |key: K, value: V| {
            map.insert(key, value);
        })?;
        Ok(map)
    }
}

impl<T> IndexSet<T> {
    pub fn new() -> IndexSet<T> {
        IndexSet { map: IndexMap::new() }
    }

    pub fn with_capacity(count: usize) -> IndexSet<T> {
        IndexSet { map: IndexMap::with_capacity(count) }
    }
}

impl<T> Default for IndexSet<T> {
    fn default() -> IndexSet<T> {
        IndexSet::new()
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

impl<T: FromJson + Hash + Eq> FromJson for IndexSet<T> {
    fn read_json(d: &mut De<'_>) -> Result<IndexSet<T>> {
        let values: Vec<T> = Vec::read_json(d)?;
        Ok(values.into_iter().collect())
    }
}
