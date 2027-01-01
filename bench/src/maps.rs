use std::time::Instant;

use rattle_indexmap::IndexMap;

use crate::support::{Checksum, Random, report};

const KEYS: usize = 200_000;
const QUEUE: usize = 500;

pub fn run() {
    let mut random = Random::new(1);
    let mut keys: Vec<String> = Vec::with_capacity(KEYS);
    for _ in 0..KEYS {
        keys.push(format!("title:{}", random.below(KEYS as u64 * 2)));
    }

    let mut checksum = Checksum::new();
    let mut map: IndexMap<String, u64> = IndexMap::new();
    let owned = keys.clone();
    let start = Instant::now();
    for (i, key) in owned.into_iter().enumerate() {
        if let Some(old) = map.insert(key, i as u64) {
            checksum.add(old);
        }
    }
    let spent = start.elapsed();
    checksum.add(map.len() as u64);
    report("indexmap_insert", KEYS, spent, checksum);

    let mut checksum = Checksum::new();
    let start = Instant::now();
    for round in 0..5u64 {
        for key in keys.iter() {
            checksum.add(match map.get(key.as_str()) {
                Some(value) => *value ^ round,
                None => u64::MAX,
            });
        }
    }
    report("indexmap_lookup", KEYS * 5, start.elapsed(), checksum);

    // A cache that drops its oldest entry.
    let mut checksum = Checksum::new();
    let mut recent: IndexMap<&str, u64> = IndexMap::new();
    let start = Instant::now();
    for (i, key) in keys.iter().enumerate() {
        if let Some(old) = recent.shift_remove(key.as_str()) {
            checksum.add(old);
        }
        recent.insert(key.as_str(), i as u64);
        if recent.len() > QUEUE {
            if let Some((_, old)) = recent.shift_remove_index(0) {
                checksum.add(old);
            }
        }
    }
    report("indexmap_shift_remove", KEYS, start.elapsed(), checksum);

    let mut checksum = Checksum::new();
    let start = Instant::now();
    for key in keys.iter() {
        if let Some(value) = map.swap_remove(key.as_str()) {
            checksum.add(value);
        }
    }
    let spent = start.elapsed();
    checksum.add(map.len() as u64);
    report("indexmap_swap_remove", KEYS, spent, checksum);
}
