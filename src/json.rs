//! The map as a JSON object, in order. A repeated member keeps the first one's place and the last
//! one's value, as indexmap's own `Deserialize` has it.

use std::hash::Hash;

use rattle_json::{De, FromJson, FromJsonKey, Result, Ser, ToJson, ToJsonKey};

use crate::map::IndexMap;

impl<K: ToJsonKey, V: ToJson> ToJson for IndexMap<K, V> {
    fn write_json(&self, s: &mut Ser) {
        s.write_entries(self.iter());
    }
}

impl<K: FromJsonKey + Hash + Eq, V: FromJson> FromJson for IndexMap<K, V> {
    fn read_json(d: &mut De<'_>) -> Result<IndexMap<K, V>> {
        let mut map: IndexMap<K, V> = IndexMap::new();
        rattle_json::read_entries(d, |key: K, value: V| {
            map.insert(key, value);
        })?;
        Ok(map)
    }
}
