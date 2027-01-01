//! The same operations on both maps.

use oracle_indexmap::*;

/// Every answer is compared as it is given, and the whole map now and then.
#[test]
fn operations() {
    let s = seed() ^ 1;
    let mut r = Rng(s);
    let (mut ops, mut removed, mut longest) = (0usize, 0usize, 0usize);
    let mut counts = [0usize; 16];
    while ops < 3_000_000 {
        let mut real: indexmap::IndexMap<String, u64> = indexmap::IndexMap::new();
        let mut ours: rattle_indexmap::IndexMap<String, u64> = rattle_indexmap::IndexMap::new();
        let keys = [3, 20, 300, 3000][r.below(4)];
        for _ in 0..r.below(6000) {
            let key = format!("k{}", r.below(keys));
            let value = r.next();
            let op = r.below(16);
            counts[op] += 1;
            ops += 1;
            match op {
                0..=3 => assert_eq!(real.insert(key.clone(), value), ours.insert(key, value)),
                4 => assert_eq!(real.get(&key), ours.get(&key)),
                5 => assert_eq!(real.contains_key(key.as_str()), ours.contains_key(key.as_str())),
                6 => {
                    let (a, b) = (real.shift_remove(key.as_str()), ours.shift_remove(key.as_str()));
                    removed += a.is_some() as usize;
                    assert_eq!(a, b);
                }
                7 => assert_eq!(real.swap_remove(&key), ours.swap_remove(&key)),
                8 => {
                    let at = if real.is_empty() { 0 } else { r.below(real.len() + 1) };
                    assert_eq!(real.shift_remove_index(at), ours.shift_remove_index(at));
                }
                9 => match (real.get_mut(&key), ours.get_mut(&key)) {
                    (Some(a), Some(b)) => {
                        *a ^= value;
                        *b ^= value;
                    }
                    (None, None) => {}
                    (a, b) => panic!("{a:?} {b:?}"),
                },
                10 => {
                    let (a, b) = (real.entry(key.clone()).or_default(), ours.entry(key).or_default());
                    *a = a.wrapping_add(value);
                    *b = b.wrapping_add(value);
                }
                11 => assert_eq!(real.entry(key.clone()).or_insert_with(|| value), ours.entry(key).or_insert_with(|| value)),
                12 => assert_eq!(real.entry(key.clone()).or_insert(value), ours.entry(key).or_insert(value)),
                13 => {
                    assert_eq!(real.get_index_of(&key), ours.get_index_of(&key));
                    let at = r.below(keys);
                    assert_eq!(real.get_index(at), ours.get_index(at));
                }
                14 if r.below(200) == 0 => {
                    let keep = value | value >> 7;
                    real.retain(|k, v| {
                        *v ^= 1;
                        (keep >> ((k.len() as u64 ^ *v) % 60)) & 1 == 1
                    });
                    ours.retain(|k, v| {
                        *v ^= 1;
                        (keep >> ((k.len() as u64 ^ *v) % 60)) & 1 == 1
                    });
                }
                15 if r.below(200) == 0 => compare(&real, &ours),
                _ => assert_eq!((real.len(), real.is_empty()), (ours.len(), ours.is_empty())),
            }
            longest = longest.max(real.len());
        }
        compare(&real, &ours);
        assert!(real.into_iter().eq(ours));
    }
    report("indexmap operations", s, ops, &format!("shift_removed={removed} longest={longest} by_op={counts:?}"));
}

fn compare(real: &indexmap::IndexMap<String, u64>, ours: &rattle_indexmap::IndexMap<String, u64>) {
    assert!(real.iter().eq(ours.iter()));
    assert!(real.iter().rev().eq(ours.iter().rev()));
    assert!(real.keys().eq(ours.keys()));
    assert!(real.values().eq(ours.values()));
    assert_eq!(real.iter().len(), ours.iter().len());
    assert!(real.clone().into_values().eq(ours.clone().into_values()));
    if real.len() < 50 {
        assert_eq!(format!("{real:?}"), format!("{ours:?}"));
        assert_eq!(format!("{real:#?}"), format!("{ours:#?}"));
    }
    for (key, value) in real {
        assert_eq!(ours.get(key), Some(value));
        assert_eq!(&ours[key.as_str()], value);
    }
}

/// `==`, `From`, `FromIterator` and `Extend`, with repeated keys and changed orders.
#[test]
fn equality_and_collecting() {
    let s = seed() ^ 2;
    let mut r = Rng(s);
    let (n, mut equal) = (200_000, 0);
    for _ in 0..n {
        let mut pairs: Vec<(u8, u8)> = (0..r.below(6)).map(|_| (r.below(5) as u8, r.below(2) as u8)).collect();
        let real: indexmap::IndexMap<u8, u8> = pairs.iter().copied().collect();
        let ours: rattle_indexmap::IndexMap<u8, u8> = pairs.iter().copied().collect();
        assert!(real.iter().eq(ours.iter()));
        if r.below(3) > 0 && !pairs.is_empty() {
            let at = r.below(pairs.len());
            pairs.rotate_left(at);
        } else {
            pairs.pop();
        }
        let mut real2 = indexmap::IndexMap::from([(9u8, 9u8)]);
        let mut ours2 = rattle_indexmap::IndexMap::from([(9u8, 9u8)]);
        assert_eq!(real2.shift_remove(&9), ours2.shift_remove(&9));
        real2.extend(pairs.iter().copied());
        ours2.extend(pairs.iter().copied());
        assert_eq!(real == real2, ours == ours2, "{real:?} {real2:?}");
        equal += (real == real2) as usize;
    }
    assert!(equal > 0 && equal < n);
    report("indexmap equality", s, n, &format!("equal={equal}"));
}

/// Read from and written to JSON, against serde's impls.
#[test]
fn json() {
    let s = seed() ^ 3;
    let mut r = Rng(s);
    let (n, mut accepted) = (200_000, 0);
    for _ in 0..n {
        let members: Vec<String> = (0..r.below(6))
            .map(|_| {
                let key = r.pick(&["a", "b", "", "é", "x\\n", "7"]);
                let value = r.pick(&["1", "-2", "3", "40", "\"s\"", "1.5", "null"]);
                format!("\"{key}\":{}", if r.below(8) == 0 { value } else { "5" })
            })
            .collect();
        let mut text = format!("{{{}}}", members.join(","));
        if r.below(10) == 0 {
            let cut = r.below(text.chars().count() + 1);
            text = text.chars().take(cut).collect();
            if text.is_empty() {
                text = r.pick(&["[]", "3", "{\"é", "null"]).to_string();
            }
        }
        let real = serde_json::from_str::<indexmap::IndexMap<String, i64>>(&text);
        let ours = rattle_json::from_str::<rattle_indexmap::IndexMap<String, i64>>(&text);
        match (real, ours) {
            (Ok(a), Ok(b)) => {
                assert!(a.iter().eq(b.iter()), "{text}");
                assert_eq!(serde_json::to_string(&a).unwrap(), rattle_json::to_string(&b).unwrap());
                assert_eq!(serde_json::to_string_pretty(&a).unwrap(), rattle_json::to_string_pretty(&b).unwrap());
                assert_eq!(serde_json::json!(a).to_string(), rattle_json::json!(b).to_string());
                accepted += 1;
            }
            (Err(a), Err(b)) => assert_eq!(a.to_string(), b.to_string(), "{text}"),
            (a, b) => panic!("{text} {a:?} {b:?}"),
        }
    }
    assert!(accepted > 0 && accepted < n);
    report("indexmap json", s, n, &format!("accepted={accepted}"));
}

/// The methods that sort, move, take and add at a position, and entries. Each panics where indexmap's does, which
/// is compared too.
#[test]
fn order() {
    let s = seed() ^ 4;
    let mut r = Rng(s);
    let (mut ops, mut panics) = (0usize, 0usize);
    let mut counts = [0usize; 36];
    while ops < 1_500_000 {
        let mut real: indexmap::IndexMap<u32, u32> = indexmap::IndexMap::new();
        let mut ours: rattle_indexmap::IndexMap<u32, u32> = rattle_indexmap::IndexMap::new();
        let keys = [4, 12, 60][r.below(3)];
        for _ in 0..r.below(300) {
            let (key, value) = (r.below(keys) as u32, r.below(100) as u32);
            let (a, b) = (r.below(real.len() + 2), r.below(real.len() + 2));
            let op = r.below(36);
            counts[op] += 1;
            ops += 1;
            let sorted = real.keys().is_sorted();
            match op {
                0..=3 => assert_eq!(real.insert_full(key, value), ours.insert_full(key, value)),
                4 => {
                    real.sort_keys();
                    ours.sort_keys();
                }
                5 => {
                    real.sort_by(|_, x, _, y| x.cmp(y));
                    ours.sort_by(|_, x, _, y| x.cmp(y));
                }
                6 => {
                    real.sort_by_key(|k, v| (v % 7, *k));
                    ours.sort_by_key(|k, v| (v % 7, *k));
                }
                7 => {
                    real.sort_unstable_by(|k, _, l, _| l.cmp(k));
                    ours.sort_unstable_by(|k, _, l, _| l.cmp(k));
                }
                8 => {
                    real.reverse();
                    ours.reverse();
                }
                9 => panics += same(|| real.move_index(a, b), || ours.move_index(a, b)),
                10 => panics += same(|| real.swap_indices(a, b), || ours.swap_indices(a, b)),
                11 | 12 => panics += same(|| real.insert_before(a, key, value), || ours.insert_before(a, key, value)),
                13 | 14 => panics += same(|| real.shift_insert(a, key, value), || ours.shift_insert(a, key, value)),
                15 | 16 if sorted => assert_eq!(real.insert_sorted(key, value), ours.insert_sorted(key, value)),
                17 if sorted => assert_eq!(real.binary_search_keys(&key), ours.binary_search_keys(&key)),
                18 => panics += same(|| real.drain(a..b).collect::<Vec<_>>(), || ours.drain(a..b).collect::<Vec<_>>()),
                19 => panics += same(
                    || real.split_off(a).into_iter().collect::<Vec<_>>(),
                    || ours.split_off(a).into_iter().collect::<Vec<_>>(),
                ),
                20 => {
                    real.truncate(a);
                    ours.truncate(a);
                }
                21 => assert_eq!(real.pop(), ours.pop()),
                22 => {
                    assert_eq!((real.first(), real.last()), (ours.first(), ours.last()));
                    assert_eq!(real.first_mut(), ours.first_mut());
                    assert_eq!(real.last_mut().map(|e| *e.1 += 1), ours.last_mut().map(|e| *e.1 += 1));
                }
                23 => assert_eq!((real.get_full(&key), real.get_key_value(&key)), (ours.get_full(&key), ours.get_key_value(&key))),
                24 => assert_eq!(real.shift_remove_full(&key), ours.shift_remove_full(&key)),
                25 => assert_eq!(real.swap_remove_full(&key), ours.swap_remove_full(&key)),
                26 => assert_eq!(real.swap_remove_index(a), ours.swap_remove_index(a)),
                27 => assert_eq!(real.shift_remove_entry(&key), ours.shift_remove_entry(&key)),
                28 => assert_eq!(real.swap_remove_entry(&key), ours.swap_remove_entry(&key)),
                29 => {
                    let more: Vec<(u32, u32)> = (0..r.below(5)).map(|_| (r.below(keys) as u32, r.below(9) as u32)).collect();
                    let mut real2: indexmap::IndexMap<u32, u32> = more.iter().copied().collect();
                    let mut ours2: rattle_indexmap::IndexMap<u32, u32> = more.iter().copied().collect();
                    real.append(&mut real2);
                    ours.append(&mut ours2);
                    assert_eq!((real2.len(), ours2.len()), (0, 0));
                }
                30 => {
                    let real = real.entry(key).and_modify(|v| *v += 3).or_insert_with_key(|k| k + 1);
                    let ours = ours.entry(key).and_modify(|v| *v += 3).or_insert_with_key(|k| k + 1);
                    assert_eq!(real, ours);
                }
                31 | 32 => entry(real.entry(key), ours.entry(key), value),
                33 => assert!(real.clone().sorted_by(|_, v, _, w| w.cmp(v)).eq(ours.clone().sorted_by(|_, v, _, w| w.cmp(v)))),
                34 => {
                    if let (Some(x), Some(y)) = (real.get_index_mut(a), ours.get_index_mut(a)) {
                        assert_eq!(x, y);
                        *x.1 += 1;
                        *y.1 += 1;
                    }
                }
                35 if r.below(10) == 0 => {
                    real.clear();
                    ours.clear();
                }
                _ => assert_eq!(real.get_index(a), ours.get_index(a)),
            }
            assert!(real.iter().eq(ours.iter()), "{op}");
        }
        for key in 0..keys as u32 {
            assert_eq!(real.get_index_of(&key), ours.get_index_of(&key));
        }
    }
    assert!(panics > 1000);
    report("indexmap order", s, ops, &format!("panics={panics} by_op={counts:?}"));
}

/// Both give the same, or both panic.
fn same<T: PartialEq + std::fmt::Debug>(real: impl FnOnce() -> T, ours: impl FnOnce() -> T) -> usize {
    use std::cell::Cell;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::Once;
    thread_local!(static IS_QUIET: Cell<bool> = const { Cell::new(false) });
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |it| {
            if !IS_QUIET.get() {
                before(it);
            }
        }));
    });
    IS_QUIET.set(true);
    let both = (catch_unwind(AssertUnwindSafe(real)), catch_unwind(AssertUnwindSafe(ours)));
    IS_QUIET.set(false);
    match both {
        (Ok(a), Ok(b)) => {
            assert_eq!(a, b);
            0
        }
        (Err(_), Err(_)) => 1,
        (a, b) => panic!("one did not stop: {:?} {:?}", a.ok(), b.ok()),
    }
}

fn entry(real: indexmap::map::Entry<'_, u32, u32>, ours: rattle_indexmap::Entry<'_, u32, u32>, value: u32) {
    assert_eq!((real.key(), real.index()), (ours.key(), ours.index()));
    match (real, ours) {
        (indexmap::map::Entry::Occupied(mut a), rattle_indexmap::Entry::Occupied(mut b)) => {
            assert_eq!((a.key(), a.index(), a.get()), (b.key(), b.index(), b.get()));
            *a.get_mut() += 1;
            *b.get_mut() += 1;
            assert_eq!(a.insert(value), b.insert(value));
            match value % 4 {
                0 => assert_eq!(a.shift_remove(), b.shift_remove()),
                1 => assert_eq!(a.swap_remove_entry(), b.swap_remove_entry()),
                2 => assert_eq!(a.into_mut(), b.into_mut()),
                _ => {}
            }
        }
        (indexmap::map::Entry::Vacant(a), rattle_indexmap::Entry::Vacant(b)) => {
            if value % 2 == 0 {
                assert_eq!(a.insert(value), b.insert(value));
            } else {
                assert_eq!(a.into_key(), b.into_key());
            }
        }
        _ => panic!("only one has the key"),
    }
}

/// The sets, and what they make of each other.
#[test]
fn sets() {
    let s = seed() ^ 5;
    let mut r = Rng(s);
    let mut ops = 0usize;
    while ops < 600_000 {
        let mut real = (indexmap::IndexSet::new(), indexmap::IndexSet::new());
        let mut ours = (rattle_indexmap::IndexSet::new(), rattle_indexmap::IndexSet::new());
        for _ in 0..r.below(120) {
            let key = r.below(20) as u32;
            let (a, b) = (r.below(real.0.len() + 1), r.below(real.0.len() + 1));
            ops += 1;
            match r.below(24) {
                0..=3 => assert_eq!(real.0.insert(key), ours.0.insert(key)),
                4 => assert_eq!(real.0.insert_full(key), ours.0.insert_full(key)),
                5 => assert_eq!(real.0.insert_before(a, key), ours.0.insert_before(a, key)),
                6 => assert_eq!(real.0.replace_full(key), ours.0.replace_full(key)),
                7 => assert_eq!(real.0.replace(key), ours.0.replace(key)),
                8 => assert_eq!(real.0.shift_remove(&key), ours.0.shift_remove(&key)),
                9 => assert_eq!(real.0.swap_remove(&key), ours.0.swap_remove(&key)),
                10 => assert_eq!(real.0.shift_take(&key), ours.0.shift_take(&key)),
                11 => assert_eq!(real.0.swap_take(&key), ours.0.swap_take(&key)),
                12 => assert_eq!(real.0.shift_remove_index(a), ours.0.shift_remove_index(a)),
                13 => assert_eq!(real.0.swap_remove_index(a), ours.0.swap_remove_index(a)),
                14 => assert_eq!((real.0.pop(), real.0.first(), real.0.last()), (ours.0.pop(), ours.0.first(), ours.0.last())),
                15 => assert_eq!((real.0.get(&key), real.0.get_full(&key)), (ours.0.get(&key), ours.0.get_full(&key))),
                16 => assert_eq!((real.0.contains(&key), real.0.get_index_of(&key)), (ours.0.contains(&key), ours.0.get_index_of(&key))),
                17 => {
                    real.0.sort();
                    ours.0.sort();
                    assert_eq!(real.0.binary_search(&key), ours.0.binary_search(&key));
                    assert_eq!(real.0.insert_sorted(key), ours.0.insert_sorted(key));
                }
                18 => {
                    real.0.sort_by(|x, y| y.cmp(x));
                    ours.0.sort_by(|x, y| y.cmp(x));
                }
                19 => {
                    real.0.retain(|x| x % 5 != key % 5);
                    ours.0.retain(|x| x % 5 != key % 5);
                }
                20 if a <= b => assert!(real.0.drain(a..b).eq(ours.0.drain(a..b))),
                21 => {
                    (real.1, ours.1) = (real.0.split_off(a), ours.0.split_off(a));
                }
                22 => {
                    real.0.append(&mut real.1);
                    ours.0.append(&mut ours.1);
                }
                _ => {
                    std::mem::swap(&mut real.0, &mut real.1);
                    std::mem::swap(&mut ours.0, &mut ours.1);
                }
            }
            assert!(real.0.iter().eq(ours.0.iter()) && real.0.iter().rev().eq(ours.0.iter().rev()));
        }
        assert!(real.0.union(&real.1).eq(ours.0.union(&ours.1)));
        assert!(real.0.intersection(&real.1).eq(ours.0.intersection(&ours.1)));
        assert!(real.0.difference(&real.1).eq(ours.0.difference(&ours.1)));
        assert!(real.0.symmetric_difference(&real.1).eq(ours.0.symmetric_difference(&ours.1)));
        assert_eq!(
            (real.0.is_subset(&real.1), real.0.is_superset(&real.1), real.0.is_disjoint(&real.1), real.0 == real.1),
            (ours.0.is_subset(&ours.1), ours.0.is_superset(&ours.1), ours.0.is_disjoint(&ours.1), ours.0 == ours.1)
        );
        assert_eq!(format!("{:?}", real.0), format!("{:?}", ours.0));
        assert_eq!(serde_json::to_string(&real.0).unwrap(), rattle_json::to_string(&ours.0).unwrap());
        let text = "[3,1,3,2]";
        let read: indexmap::IndexSet<u32> = serde_json::from_str(text).unwrap();
        assert!(read.iter().eq(rattle_json::from_str::<rattle_indexmap::IndexSet<u32>>(text).unwrap().iter()));
    }
    report("indexmap sets", s, ops, "");
}

/// `native::IndexMap`, which has contracts on which key is found.
#[test]
fn native() {
    use std::collections::hash_map::RandomState;
    let s = seed() ^ 6;
    let mut r = Rng(s);
    let mut ops = 0usize;
    while ops < 1_000_000 {
        let mut real: indexmap::IndexMap<String, u64> = indexmap::IndexMap::new();
        let mut ours = rattle_indexmap::native::IndexMap::with_hasher(RandomState::new());
        let keys = [3, 20, 300, 3000][r.below(4)];
        for _ in 0..r.below(4000) {
            let (key, value, at) = (format!("k{}", r.below(keys)), r.next(), r.below(real.len() + 1));
            ops += 1;
            match r.below(12) {
                0..=3 => assert_eq!(real.insert(key.clone(), value), ours.insert(key, value)),
                4 => assert_eq!((real.get(&key), real.get_index_of(&key)), (ours.get(&key), ours.get_index_of(&key))),
                5 => assert_eq!(real.shift_remove(&key), ours.shift_remove(&key)),
                6 => assert_eq!(real.swap_remove(&key), ours.swap_remove(&key)),
                7 => assert_eq!(real.shift_remove_index(at), ours.shift_remove_index(at)),
                8 => assert_eq!(real.swap_remove_index(at), ours.swap_remove_index(at)),
                9 => {
                    let (a, b) = (real.entry(key.clone()).or_insert(value), ours.entry(key).or_insert(value));
                    assert_eq!(a, b);
                    (*a, *b) = (a.wrapping_add(1), b.wrapping_add(1));
                }
                10 => assert_eq!(real.entry(key.clone()).or_default(), ours.entry(key).or_default()),
                _ => assert_eq!((real.get_index(at), real.len()), (ours.get_index(at), ours.len())),
            }
        }
        assert!(real.iter().eq(ours.iter()));
    }
    report("indexmap native", s, ops, "");
}
