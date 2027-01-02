//! The map as a JSON object, in order, and the set as an array. Reading them is in `start.rt`.

use rattle_json::{Ser, ToJson, ToJsonKey};

use crate::map::IndexMap;
use crate::set::IndexSet;

impl<K: ToJsonKey, V: ToJson> ToJson for IndexMap<K, V> {
    fn write_json(&self, s: &mut Ser) {
        s.write_entries(self.iter());
    }
}

impl<T: ToJson> ToJson for IndexSet<T> {
    fn write_json(&self, s: &mut Ser) {
        s.write_items(self.iter());
    }
}
