<h1 align="center">rattle-indexmap</h1>

<p align="center"><em>It remembers who came first, and can prove it.</em></p>

A `HashMap` gives its entries back in no order you can count on. That is fine until somebody reads the JSON that you wrote from one.

rattle-indexmap has the `IndexMap` and `IndexSet` of [indexmap](https://crates.io/crates/indexmap), which keep the order in which keys came,
for Rattle and for rustc. What its map does to the order is proved.

```rust
use rattle_indexmap::{IndexMap, IndexSet};

let mut plays: IndexMap<String, u64> = IndexMap::new();
for title in ["news", "drama", "news", "kids"] {
    *plays.entry(String::from(title)).or_insert(0) += 1;
}
assert_eq!(plays.get_index(0), Some((&String::from("news"), &2)));
assert_eq!(rattle_json::to_string(&plays).unwrap(), r#"{"news":2,"drama":1,"kids":1}"#);

plays.sort_by(|_, a, _, b| b.cmp(a));
assert_eq!(plays.shift_remove("drama"), Some(1));
assert_eq!(plays.get_index_of("kids"), Some(1));

let seen: IndexSet<&str> = ["b", "a", "b"].into_iter().collect();
println!("{plays:?} {seen:?}");
```

```text
{"news": 2, "kids": 1} {"b", "a"}
```

## Quick start

It is for x86-64 Linux, like [Rattle](https://github.com/anthropics/rattle) itself. In `MODULE.bazel`:

```python
bazel_dep(name = "rattle_indexmap")
git_override(
    module_name = "rattle_indexmap",
    remote = "https://github.com/ChrisPachulski/rattle-indexmap.git",
    branch = "main",  # or pin it: commit = "..."
)
```

and in `BUILD.bazel`, `"@rattle_indexmap//:rattle_indexmap"` among the `deps`. Bazel reads overrides only from the module that you build, so
yours needs ones for `rattle` and `rattle_json` too, as in this repository's `MODULE.bazel`. Change their paths to your checkouts.

With cargo, clone `rattle-json` beside this repository and use `rattle_indexmap = { path = "../rattle-indexmap" }`.


### In a program that is proved

A program in plain Rattle can call this library, and its proofs can use the contracts that [Proof status](#proof-status) lists. `IndexMap::new`
asks the system for random keys for its hash, which is IO. So a function that may do no IO makes its map with `with_seed`, as the one below does.
Whoever can guess the two numbers can pick keys that make the map slow. The build of [`tests/consumer`](tests/consumer) proves this:

```rattle
use rattle_indexmap::IndexMap;

/// The first key that goes into a map stays its first, whatever its hash and its `==` are.
pub fn first_in(name: u32, size: u64) -> Option<u64>
    ensures { result ≡ Some size }
{
    let mut map: IndexMap<u32, u64> = IndexMap::with_seed(7, 11);
    map.insert(name, size);
    match map.get_index(0) {
        Some((_, value)) => Some(*value),
        None => None,
    }
}
```

These need `#[unconfined]` on the function around them, for the same reason: `new`, `with_capacity`, `default`, `collect`, `From` an array and
reading JSON, each for a map and for a set. Everything else does no IO, `native::IndexMap::with_hasher` included.
In plain Rattle, `==` between two maps or two sets isn't there, since nothing proves that it is an equivalence.

## How it works

The entries are in a list, in order. A table beside it says where in the list a key is. It holds positions and hashes, and never a key.

```mermaid
%%{init: {"flowchart": {"defaultRenderer": "elk"}} }%%
flowchart TD
    key[/"a key"/] -->|"SipHash-1-3 with random keys"| hash["its hash"]
    hash -->|"low bits"| head["the last position of its chain"]
    head --> same{"do 32 bits of the hash agree?"}
    same -->|"no"| before["the chain's position before it"]
    before --> same
    same -->|"yes"| entry["the entry at that position"]
    entry -->|"same key"| found(["its value"])
    entry -->|"another key"| before
    before -->|"there is none"| none(["not in the map"])
    none -.->|"insert"| push["a new entry at the end of the list"]
    class key source
    class hash,head,same,before,entry,push step
    class found,none output
    classDef source fill:#2a4858,stroke:#00f0ff,color:#e0e0e0
    classDef step fill:#1a1a2a,stroke:#8888cc,color:#c0c0c0
    classDef output fill:#1a3a2a,stroke:#00ff88,color:#e0e0e0
```

| | |
|---|---|
| Find | `get`, `get_mut`, `get_index`, `get_index_of`, `get_full`, `get_key_value`, `contains_key`, `first`, `last`, `binary_search_keys` |
| Add | `insert`, `insert_full`, `insert_sorted`, `insert_before`, `shift_insert`, `extend`, `append` |
| Remove | `shift_remove`, which keeps the order, `swap_remove`, which puts the last entry in the gap, those by index, `pop`, `drain`, `retain`, `truncate`, `split_off`, `clear` |
| Order | `sort_keys`, `sort_by`, `sort_by_key`, `sort_unstable_by`, `sorted_by`, `reverse`, `move_index`, `swap_indices` |
| Entries | `or_insert`, `or_insert_with`, `or_insert_with_key`, `or_default`, `and_modify`, `key`, `index`, and `get`, `get_mut`, `insert`, `into_mut`, `shift_remove`, `swap_remove` of an occupied one |
| Sets | The same where it makes sense, and `union`, `intersection`, `difference`, `symmetric_difference`, `is_subset`, `is_superset`, `is_disjoint`, `replace`, `shift_take`, `swap_take` |
| JSON | With [rattle_json](https://github.com/ChrisPachulski/rattle-json), a map is an object and a set an array, in order |

## Tests

```sh
bazel test //:rattle_indexmap_test   # the unit tests, built and proved by Rattle
cargo test                           # the same, built by rustc
(cd oracle && cargo test --release)  # against the real crate
```

| | Passed |
|---|---|
| Unit tests, Rattle and rustc | 14 of 14 with each |
| Oracle, rustc | 6 of 6 against indexmap 2.15.0: 3,002,097 operations on a map, 1,500,043 that sort, move and take (129,979 of them panic in both), 600,007 on sets, 1,000,011 on `native::IndexMap`, 200,000 comparisons of maps and 200,000 JSON texts |

Run with Rattle at commit `3237c1496`, Bazel 9.3.1 and rustc 1.96.1.

[bench/RESULTS.md](bench/RESULTS.md) has timings against indexmap. Built by Rattle it takes 62% to 97% of the
time of indexmap built by rustc for most work on text keys, but 18% longer for `shift_remove` from a large map, 80% longer for looking up
`u64` keys in one, and 44% longer to iterate. A port of indexmap with a faster hash that has no random keys beats it at most things.

## Proof status

`bazel build` proves this library, with no axiom and nothing left out. All of it has no undefined behaviour, as far as Rattle's own
assumptions hold (see its docs). A contract sees a map as the list of its pairs, in order, and [specs/Lib.antt](specs/Lib.antt) says the rest.

**`IndexMap`**, for any key type, even one whose `==` and hash make no sense:

| | What is proved |
|---|---|
| `insert` | Either one entry has the new value, with its old place and key, and the old value is returned. Or the new pair is at the end, `None` is returned, and the rest is as it was. |
| `shift_remove`, `swap_remove` | The value returned was that of one entry. Only that one is gone, and the others are in order, or the last is in its place. With `None`, nothing changed. |
| `shift_remove_index`, `swap_remove_index`, `get_index` | The same, for the entry at that position. `None` only if there is none. |
| `get`, `get_mut`, `get_full`, `get_key_value` | The value is one of the map's, and only that one can change. `get_full` gives its position. |
| `insert_full` | As `insert`, and the entry at the position that it gives has the value. |
| `shift_remove_entry`, `shift_remove_full`, and the same with `swap` | As `shift_remove` and `swap_remove`, with the key and the position |
| `first`, `last`, `pop`, `clear`, `reserve` | The entry at that end, that `pop` takes the last one and no other, an empty map, the same map |
| `iter`, `into_iter` | They give the pairs in order, from either end. |
| `entry`, then `or_insert`, `or_insert_with`, `or_default` | The value of one entry, which alone can change, or a new pair at the end that starts with the value given. |

Code written in Rust's dialect may have a `Hash` that is wrong, so this can't say *which* entry is found. **`native::IndexMap`** can. It is a
smaller map on the same entries and table, for Rattle's own `Hash` and `Eq`, whose laws are proved:

| | What is proved |
|---|---|
| `get`, `get_index_of` | The value and the position of the key, or `None` if the map lacks it |
| `insert` | `put`: the key's value is replaced in its place, or the pair goes to the end |
| `shift_remove`, `swap_remove` | That key is gone, and no other |
| `entry`, then `or_insert` and its like | The key's value, or the new one at the end |
| `iter` | No two keys are equal |

These have the premise that std's `HashMap` has: the hasher gives a key the same number each time. That is proved for `FoldState`, Rattle's default.
It can't be shown for `RandomState`, which says nothing of its numbers. [example/](example/src/lib.rt) proves two small facts from these contracts.

**`IndexSet`** has the like for `insert`, `insert_full`, `get`, `get_index`, `first`, `last`, `pop`, `shift_take`, `swap_take`, `shift_remove_index`,
`swap_remove_index`, `len` and `clear`.

Not proved, beyond the absence of undefined behaviour: the rest of `IndexSet`, sorting, `drain`, `retain`, `extend`, `==`, and the other methods in
`more.rs` and `traits.rs`, `or_insert_with_key`, `and_modify`, `iter_mut`, the JSON, and that the hash is SipHash. The oracle covers those. No proof says how
long anything takes.

Cargo builds `src/plain/`, a copy of the `.rt` files without the contracts. A test in `oracle/` compares them.

## Limits

- With Rattle, a panic in this library shows no message, as for `map["a"]` with no such key. Rattle shows one only in a crate where any function
  may do IO. With cargo nothing changes.
- Lookups take `&str`, a reference to the key, or one to a sized type that the key borrows as. `&[u8]` for a `Vec<u8>` doesn't compile.
  `native::IndexMap` takes only a reference to the key.
- A map holds fewer than 4,294,967,295 entries, and panics at the next.
- You can't choose the hasher of `IndexMap`. `native::IndexMap` takes one.
- Each method that changes the order, and `drain`, `retain` and `insert_before`, goes over the whole map.
- With rustc, if a closure given to `sort_by`, `retain` or their like panics, the map is empty afterwards. indexmap keeps the entries.
- There are no slices of entries, no `splice`, `extract_if`, `get_disjoint_mut`, `raw_entry`, parallel iterators or set operators such as `&a | &b`.

## Licence and credits

MIT: see [LICENSE](LICENSE). The names and behaviour are those of indexmap, by bluss, Josh Stone and its contributors. Some of the
specification follows that of Rattle's standard library. See [NOTICE](NOTICE). Rattle is a separate project under the Apache License 2.0.