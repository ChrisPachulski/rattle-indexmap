//! A hash map that keeps insertion order: a replacement for the common part of `indexmap` 2's
//! `IndexMap`.
//!
//! [`IndexMap`] has indexmap's names, order and removal semantics, and compares equal without
//! regard to order as indexmap's does. With `rattle_json` it is written and read as a JSON object
//! whose members keep their order.

mod hash;
mod iter;
mod json;
mod lookup;
mod map;
mod table;
#[cfg(test)]
mod tests;

pub use iter::{IntoIter, Iter, IterMut};
pub use lookup::Lookup;
pub use map::{Entry, IndexMap, OccupiedEntry, VacantEntry};
