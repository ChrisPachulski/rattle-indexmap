//! The map's iterators, in insertion order.

use std::slice;
use std::vec;

use crate::map::Bucket;

pub struct Iter<'a, K, V> {
    entries: slice::Iter<'a, Bucket<K, V>>,
}

pub struct IterMut<'a, K, V> {
    entries: slice::IterMut<'a, Bucket<K, V>>,
}

pub struct IntoIter<K, V> {
    entries: vec::IntoIter<Bucket<K, V>>,
}

impl<'a, K, V> Iter<'a, K, V> {
    pub(crate) fn new(entries: &'a [Bucket<K, V>]) -> Iter<'a, K, V> {
        Iter {
            entries: entries.iter(),
        }
    }
}

impl<'a, K, V> IterMut<'a, K, V> {
    pub(crate) fn new(entries: &'a mut [Bucket<K, V>]) -> IterMut<'a, K, V> {
        IterMut {
            entries: entries.iter_mut(),
        }
    }
}

impl<K, V> IntoIter<K, V> {
    pub(crate) fn new(entries: Vec<Bucket<K, V>>) -> IntoIter<K, V> {
        IntoIter {
            entries: entries.into_iter(),
        }
    }
}

macro_rules! iterator {
    ([$($generics:tt)*] $name:ty, $item:ty, $entry:ident => $pair:expr) => {
        impl<$($generics)*> Iterator for $name {
            type Item = $item;

            fn next(&mut self) -> Option<$item> {
                match self.entries.next() {
                    Some($entry) => Some($pair),
                    None => None,
                }
            }

            fn size_hint(&self) -> (usize, Option<usize>) {
                self.entries.size_hint()
            }
        }

        impl<$($generics)*> DoubleEndedIterator for $name {
            fn next_back(&mut self) -> Option<$item> {
                match self.entries.next_back() {
                    Some($entry) => Some($pair),
                    None => None,
                }
            }
        }

        impl<$($generics)*> ExactSizeIterator for $name {}
    };
}

iterator!(['a, K, V] Iter<'a, K, V>, (&'a K, &'a V), entry => (&entry.key, &entry.value));
iterator!(['a, K, V] IterMut<'a, K, V>, (&'a K, &'a mut V), entry => (&entry.key, &mut entry.value));
iterator!([K, V] IntoIter<K, V>, (K, V), entry => (entry.key, entry.value));

impl<'a, K, V> Clone for Iter<'a, K, V> {
    fn clone(&self) -> Iter<'a, K, V> {
        Iter {
            entries: self.entries.clone(),
        }
    }
}
