#![cfg_attr(all(target_os = "linux", target_env = ""), targets("x86_64-linux"))]
//! A hash map and a hash set that keep insertion order: a replacement for most of `indexmap` 2.
//!
//! [`IndexMap`] and [`IndexSet`] have indexmap's names, order and removal semantics, and compare equal
//! without regard to order as indexmap's do. With `rattle_json` they are written and read as JSON objects
//! and arrays whose members keep their order.

#[cfg(all(target_os = "linux", target_env = ""))]
mod ends;
#[cfg(not(all(target_os = "linux", target_env = "")))]
#[path = "plain/ends.rs"]
mod ends;
#[cfg(all(target_os = "linux", target_env = ""))]
mod entry;
#[cfg(not(all(target_os = "linux", target_env = "")))]
#[path = "plain/entry.rs"]
mod entry;
mod hash;
#[cfg(all(target_os = "linux", target_env = ""))]
mod iter;
#[cfg(not(all(target_os = "linux", target_env = "")))]
#[path = "plain/iter.rs"]
mod iter;
mod json;
mod lookup;
#[cfg(all(target_os = "linux", target_env = ""))]
mod map;
#[cfg(not(all(target_os = "linux", target_env = "")))]
#[path = "plain/map.rs"]
mod map;
mod more;
#[cfg(all(target_os = "linux", target_env = ""))]
mod raw;
#[cfg(not(all(target_os = "linux", target_env = "")))]
#[path = "plain/raw.rs"]
mod raw;
#[cfg(all(target_os = "linux", target_env = ""))]
pub mod native;
#[cfg(not(all(target_os = "linux", target_env = "")))]
#[path = "plain/native.rs"]
pub mod native;
#[cfg(all(target_os = "linux", target_env = ""))]
mod set;
#[cfg(not(all(target_os = "linux", target_env = "")))]
#[path = "plain/set.rs"]
mod set;
mod set_more;
#[cfg(all(target_os = "linux", target_env = ""))]
mod start;
#[cfg(not(all(target_os = "linux", target_env = "")))]
#[path = "plain/start.rs"]
mod start;
#[cfg(all(target_os = "linux", target_env = ""))]
mod table;
#[cfg(not(all(target_os = "linux", target_env = "")))]
#[path = "plain/table.rs"]
mod table;
#[cfg(test)]
mod tests;
mod traits;

pub use entry::{Entry, OccupiedEntry, VacantEntry};
pub use iter::{IntoIter, Iter, IterMut};
pub use lookup::Lookup;
pub use map::IndexMap;
pub use set::IndexSet;
pub use set_more::{SetIntoIter, SetIter};