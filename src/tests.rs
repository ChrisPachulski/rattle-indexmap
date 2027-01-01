use crate::IndexMap;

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
