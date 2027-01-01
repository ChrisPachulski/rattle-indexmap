//! The same as `../../src/main.rs`, for indexmap itself:
//! `bench_indexmap WHAT ROUNDS`: each round does one kind of work on a map. It prints the median and the least
//! nanoseconds of a round, and a sum of the results, which is the same for all programs.

use std::time::Instant;

use indexmap::IndexMap;

/// SplitMix64.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

/// What all rounds work on.
struct Input {
    words: Vec<String>,
    missing: Vec<String>,
    numbers: Vec<u64>,
    by_word: IndexMap<String, u64>,
    by_number: IndexMap<u64, u64>,
}

fn input(count: usize) -> Input {
    let mut random = Random(1);
    let mut words: Vec<String> = Vec::new();
    let mut missing: Vec<String> = Vec::new();
    let mut numbers: Vec<u64> = Vec::new();
    for _ in 0..count {
        words.push(format!("title:{}", random.next() % (2 * count as u64)));
        missing.push(format!("other:{}", random.next() % (2 * count as u64)));
        numbers.push(random.next() % (2 * count as u64));
    }
    let mut by_word: IndexMap<String, u64> = IndexMap::new();
    let mut by_number: IndexMap<u64, u64> = IndexMap::new();
    for i in 0..count {
        by_word.insert(words[i].clone(), i as u64);
        by_number.insert(numbers[i], i as u64);
    }
    Input { words, missing, numbers, by_word, by_number }
}

fn copy(map: &IndexMap<String, u64>) -> IndexMap<String, u64> {
    let mut copy: IndexMap<String, u64> = IndexMap::new();
    for (word, value) in map.iter() {
        copy.insert(word.clone(), *value);
    }
    copy
}

/// Gives the time of the work alone, without that of making its input.
fn round(what: &str, input: &Input) -> (u64, u64) {
    let mut sum = 0u64;
    let mut add = |value: u64| sum = sum.rotate_left(5).wrapping_add(value);
    let mut words = if what == "insert" { input.words.clone() } else { Vec::new() };
    let mut map = if what == "swap-remove" || what == "shift-remove" { copy(&input.by_word) } else { IndexMap::new() };
    let start = Instant::now();
    match what {
        "insert" => {
            for (i, word) in words.drain(..).enumerate() {
                add(map.insert(word, i as u64).unwrap_or(7));
            }
        }
        "insert-u64" => {
            let mut map: IndexMap<u64, u64> = IndexMap::new();
            for (i, number) in input.numbers.iter().enumerate() {
                add(map.insert(*number, i as u64).unwrap_or(7));
            }
        }
        "get" => {
            for word in input.words.iter() {
                add(input.by_word.get(word.as_str()).copied().unwrap_or(7));
            }
        }
        "get-missing" => {
            for word in input.missing.iter() {
                add(input.by_word.get(word.as_str()).copied().unwrap_or(7));
            }
        }
        "get-u64" => {
            for number in input.numbers.iter() {
                add(input.by_number.get(number).copied().unwrap_or(7));
            }
        }
        "count" => {
            let mut counts: IndexMap<u64, u64> = IndexMap::new();
            for number in input.numbers.iter() {
                *counts.entry(number % 1000).or_insert(0) += 1;
            }
            for (number, count) in counts.iter() {
                add(number ^ count);
            }
        }
        "recent-500" => {
            let mut recent: IndexMap<u64, u64> = IndexMap::new();
            for (i, number) in input.numbers.iter().take(20_000).enumerate() {
                add(recent.shift_remove(number).unwrap_or(7));
                recent.insert(*number, i as u64);
                if recent.len() > 500 {
                    add(recent.shift_remove_index(0).unwrap().1);
                }
            }
        }
        "shift-remove" => {
            for word in input.words.iter().take(20) {
                add(map.shift_remove(word.as_str()).unwrap_or(7));
            }
        }
        "swap-remove" => {
            for word in input.words.iter() {
                add(map.swap_remove(word.as_str()).unwrap_or(7));
            }
        }
        "iterate" => {
            for (word, value) in input.by_word.iter() {
                add(word.len() as u64 ^ *value);
            }
        }
        _ => panic!("unknown: {what}"),
    }
    let time = start.elapsed().as_nanos() as u64;
    (time, sum)
}

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let what = arguments[1].as_str();
    let rounds: usize = arguments[2].parse().expect("how many rounds");
    // A name that ends in `-1000` is the same work on few entries.
    let (what, count) = match what.strip_suffix("-1000") {
        Some(what) => (what, 1_000),
        None => (what, 200_000),
    };
    let input = &input(count);
    let mut sum = round(what, input).1;
    let mut times: Vec<u64> = Vec::new();
    for _ in 0..rounds {
        let (time, found) = round(what, input);
        times.push(time);
        sum = sum.wrapping_add(found);
    }
    times.sort();
    println!("{} {} {sum:016x}", times[rounds / 2], times[0]);
}
