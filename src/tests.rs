use std::collections::hash_map::RandomState;

use crate::{Entry, IndexMap, IndexSet, native};

fn letters(text: &str) -> IndexMap<String, usize> {
    let mut map: IndexMap<String, usize> = IndexMap::new();
    for (i, c) in text.chars().enumerate() {
        map.insert(c.to_string(), i);
    }
    map
}

fn order(map: &IndexMap<String, usize>) -> String {
    let mut out = String::new();
    for key in map.keys() {
        out.push_str(key.as_str());
    }
    out
}

#[test]
fn keeps_insertion_order_and_the_first_place_of_a_repeated_key() {
    let map = letters("bcabd");
    assert_eq!(order(&map), "bcad");
    assert_eq!(map.get("b"), Some(&3));
    assert_eq!(map.get_index(1), Some((&String::from("c"), &1)));
    assert_eq!(map.get("z"), None);
}

#[test]
fn shift_remove_keeps_order_and_swap_remove_moves_the_last() {
    let mut map = letters("abcdef");
    assert_eq!(map.shift_remove("b"), Some(1));
    assert_eq!(order(&map), "acdef");
    assert_eq!(map.swap_remove("a"), Some(0));
    assert_eq!(order(&map), "fcde");
    assert_eq!(map.shift_remove_index(0), Some((String::from("f"), 5)));
    assert_eq!(map.shift_remove_index(3), None);
    for (key, position) in [("c", 0), ("d", 1), ("e", 2)] {
        assert_eq!(map.get_index_of(key), Some(position));
    }
}

#[test]
fn every_key_is_found_after_growing_and_removing() {
    let mut map: IndexMap<u32, u32> = IndexMap::new();
    for i in 0..5000u32 {
        map.insert(i, i * 2);
    }
    map.retain(|k, v| {
        *v += 1;
        k % 3 != 0
    });
    for i in (0..5000u32).step_by(7) {
        assert_eq!(map.shift_remove(&i).is_some(), i % 3 != 0);
    }
    for i in 0..5000u32 {
        let kept = i % 3 != 0 && i % 7 != 0;
        assert_eq!(
            map.get(&i).copied(),
            if kept { Some(i * 2 + 1) } else { None }
        );
    }
}

#[test]
fn entries_count_in_first_seen_order() {
    let mut counts: IndexMap<&str, usize> = IndexMap::new();
    for word in ["drama", "news", "drama", "kids", "news", "drama"] {
        *counts.entry(word).or_default() += 1;
    }
    *counts.entry("kids").or_insert_with(|| 100) += 1;
    *counts.entry("live").or_insert(7) += 1;
    let all: Vec<(&str, usize)> = counts.into_iter().collect();
    assert_eq!(
        all,
        vec![("drama", 3), ("news", 2), ("kids", 2), ("live", 8)]
    );
}

#[test]
fn equality_ignores_order() {
    let a = IndexMap::from([("x", 1), ("y", 2)]);
    let b = IndexMap::from([("y", 2), ("x", 1)]);
    assert_eq!(a, b);
    assert_ne!(a, IndexMap::from([("x", 1), ("y", 3)]));
    assert_eq!(format!("{:?}", b), "{\"y\": 2, \"x\": 1}");
    assert_eq!(b["y"], 2);
}

#[test]
fn json_keeps_member_order() {
    let text = "{\"z\":1,\"a\":2,\"m\":3,\"z\":4}";
    let map: IndexMap<String, i64> = rattle_json::from_str(text).unwrap();
    assert_eq!(
        rattle_json::to_string(&map).unwrap(),
        "{\"z\":4,\"a\":2,\"m\":3}"
    );
    let words: IndexMap<&str, bool> = IndexMap::from([("b", true), ("a", false)]);
    assert_eq!(
        rattle_json::json!({ "w": words }).to_string(),
        "{\"w\":{\"a\":false,\"b\":true}}"
    );
}

/// Both ways of lowering the positions after a removed entry, from the first entry to the last.
#[test]
fn positions_after_a_removal() {
    for count in [1u64, 2, 7, 13, 50, 97, 400] {
        for removed in [0, 1, count / 3, count / 2, count * 9 / 10, count - 1] {
            if removed >= count {
                continue;
            }
            let mut map: IndexMap<u64, u64> = (0..count).map(|key| (key, key)).collect();
            assert_eq!(map.shift_remove(&removed), Some(removed));
            for key in 0..count {
                let expected = match key {
                    _ if key < removed => Some(key as usize),
                    _ if key == removed => None,
                    _ => Some(key as usize - 1),
                };
                assert_eq!(map.get_index_of(&key), expected, "{} of {}", key, count);
            }
            assert_eq!(map.get_index_of(&count), None);
            map.insert(removed, 0);
            assert_eq!(map.get_index_of(&removed), Some(count as usize - 1));
        }
    }
}

#[test]
fn sorting_and_moving() {
    let mut map = letters("dbeac");
    map.sort_keys();
    assert_eq!(order(&map), "abcde");
    assert_eq!(map.binary_search_keys(&String::from("c")), Ok(2));
    assert_eq!(map.insert_sorted(String::from("bb"), 9), (2, None));
    map.sort_by(|_, a, _, b| b.cmp(a));
    assert_eq!(order(&map), "bbcaebd");
    map.move_index(0, 2);
    assert_eq!(order(&map), "cabbebd");
    map.swap_indices(0, 5);
    map.reverse();
    assert_eq!(order(&map), "cbebbad");
    assert_eq!(map.insert_before(0, String::from("d"), 1), (0, Some(0)));
    assert_eq!(map.shift_insert(5, String::from("d"), 2), Some(1));
    for (position, key) in ["c", "b", "e", "bb", "a", "d"].into_iter().enumerate() {
        assert_eq!(map.get_index_of(key), Some(position));
    }
}

#[test]
fn taking_many() {
    let mut map = letters("abcdefgh");
    let taken: Vec<(String, usize)> = map.drain(1..3).collect();
    assert_eq!(taken, vec![(String::from("b"), 1), (String::from("c"), 2)]);
    let mut rest = map.split_off(4);
    assert_eq!((order(&map), order(&rest)), (String::from("adef"), String::from("gh")));
    assert_eq!(rest.get("h"), Some(&7));
    map.append(&mut rest);
    assert!(rest.is_empty());
    assert_eq!(map.pop(), Some((String::from("h"), 7)));
    map.truncate(3);
    assert_eq!(map.last(), Some((&String::from("e"), &4)));
    assert_eq!(map.first(), Some((&String::from("a"), &0)));
    assert_eq!(map.get("f"), None);
    map.clear();
    assert_eq!(map.insert(String::from("z"), 1), None);
    assert_eq!(map.get_full("z"), Some((0, &String::from("z"), &1)));
}

#[test]
fn entries_of_both_kinds() {
    let mut map = letters("ab");
    map.entry(String::from("a")).and_modify(|value| *value += 10).or_insert(5);
    map.entry(String::from("c")).and_modify(|value| *value += 10).or_insert(5);
    assert_eq!((map["a"], map["c"]), (10, 5));
    match map.entry(String::from("a")) {
        Entry::Occupied(mut entry) => {
            assert_eq!((entry.key().as_str(), entry.index(), *entry.get()), ("a", 0, 10));
            assert_eq!(entry.insert(3), 10);
            assert_eq!(entry.shift_remove(), 3);
        }
        Entry::Vacant(_) => panic!("the key is there"),
    }
    match map.entry(String::from("a")) {
        Entry::Occupied(_) => panic!("the key is gone"),
        Entry::Vacant(entry) => assert_eq!((entry.key().as_str(), entry.index()), ("a", 2)),
    }
    assert_eq!(order(&map), "bc");
}

#[test]
fn a_set_keeps_order() {
    let mut set: IndexSet<&str> = IndexSet::from(["news", "drama", "news", "kids"]);
    assert!(!set.insert("drama"));
    assert_eq!(set.insert_full("live"), (3, true));
    assert_eq!(format!("{:?}", set), "{\"news\", \"drama\", \"kids\", \"live\"}");
    assert!(set.shift_remove("news"));
    assert_eq!((set.get_index_of("live"), set[0]), (Some(2), "drama"));
    let other = IndexSet::from(["live", "sport", "drama"]);
    let both: Vec<&&str> = set.intersection(&other).collect();
    assert_eq!(both, vec![&"drama", &"live"]);
    let all: Vec<&&str> = set.union(&other).collect();
    assert_eq!(all, vec![&"drama", &"kids", &"live", &"sport"]);
    assert_eq!(set, IndexSet::from(["live", "kids", "drama"]));
    assert_eq!(rattle_json::to_string(&set).unwrap(), "[\"drama\",\"kids\",\"live\"]");
    let read: IndexSet<u8> = rattle_json::from_str("[3,1,3,2]").unwrap();
    assert_eq!(read.into_iter().collect::<Vec<u8>>(), vec![3, 1, 2]);
}

#[test]
fn the_native_map_does_the_same() {
    let mut map: native::IndexMap<u32, u32, RandomState> = native::IndexMap::with_hasher(RandomState::new());
    for i in 0..100u32 {
        assert_eq!(map.insert(i * 7 % 50, i), if i < 50 { None } else { Some(i - 50) });
    }
    *map.entry(7).or_insert(0) += 1000;
    *map.entry(70).or_insert(3) += 1;
    *map.entry(71).or_default() += 2;
    assert_eq!((map.get(&7), map.get_index_of(&70), map.get(&71)), (Some(&1051), Some(50), Some(&2)));
    assert_eq!(map.shift_remove(&7), Some(1051));
    assert_eq!(map.get_index(1), Some((&14, &52)));
    assert_eq!(map.swap_remove(&0), Some(50));
    assert_eq!(map.get_index(0), Some((&71, &2)));
    assert_eq!(map.shift_remove_index(0), Some((71, 2)));
    assert_eq!((map.len(), map.iter().len(), map.get(&7)), (49, 49, None));
}

/// It is here and not in hash.rs, as random keys take IO, and Rattle's root has the tests of that file.
#[test]
fn each_map_has_its_own_keys() {
    use crate::hash::Keys;
    assert_ne!(Keys::new().hash_text("a"), Keys::new().hash_text("a"));
}
