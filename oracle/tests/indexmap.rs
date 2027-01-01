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
