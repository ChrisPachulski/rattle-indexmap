use std::borrow::Borrow;
use std::hash::Hash;

use crate::hash::Keys;

/// What a map with keys of type `K` can be asked for: a reference to a key, or to what a key
/// borrows as.
///
/// indexmap takes a `&Q` with `Q: ?Sized`. Rattle has no such `Q` for `str`, so the methods take
/// the reference itself, and text has an implementation of its own.
pub trait Lookup<K> {
    #[doc(hidden)]
    fn hash_with(&self, keys: &Keys) -> u64;

    #[doc(hidden)]
    fn is(&self, key: &K) -> bool;
}

impl<T: Hash + Eq, K: Borrow<T>> Lookup<K> for &T {
    fn hash_with(&self, keys: &Keys) -> u64 {
        keys.hash(*self)
    }

    fn is(&self, key: &K) -> bool {
        let key: &T = key.borrow();
        key == *self
    }
}

/// Every text type hashes as its text does.
impl<K: AsRef<str>> Lookup<K> for &str {
    fn hash_with(&self, keys: &Keys) -> u64 {
        keys.hash_text(*self)
    }

    fn is(&self, key: &K) -> bool {
        let key: &str = key.as_ref();
        key == *self
    }
}
