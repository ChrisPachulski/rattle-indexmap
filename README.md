<h1 align="center">rattle_indexmap</h1>

<p align="center">
  <em>It remembers who came first.</em>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/license-MIT-111111?style=flat-square" alt="License: MIT">
  <img src="https://img.shields.io/badge/dependencies-rattle__json-111111?style=flat-square" alt="Dependencies: only rattle_json">
  <img src="https://img.shields.io/badge/Rattle%20build-memory%20safety%20proved-111111?style=flat-square" alt="Rattle build: memory safety proved">
</p>

A `HashMap` gives its entries back in no order you can count on. That is fine until somebody reads the JSON you wrote from one.

`rattle_indexmap` is a hash map that keeps insertion order, for [Rattle]. It has no dependencies outside Rust's standard library and rattle_json. The same sources build with Rattle and with rustc (edition 2024).

It replaces the common part of `IndexMap` of indexmap 2.14.2. With [rattle_json] it is read and written as a JSON object whose members keep their order.

## Features

- **A new key goes to the end.** One that the map already has keeps its place when its value changes.
- **Two ways to remove.** `shift_remove` closes the gap and keeps the order. `swap_remove` puts the last entry in the gap.
- **Entries have positions.** `get_index`, `get_index_of` and `shift_remove_index` work by place in the order.
- **Compared with the original.** About 3 million random operations give the same answers as indexmap 2.14.2.
- **Memory safety is proved** in the Rattle build. [Proof status](#proof-status) says what that covers and what it does not.

## Quick start

Rattle has no package manager, so a module names its dependencies by folder. In `MODULE.bazel`:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "rattle_json")
local_path_override(module_name = "rattle_json", path = "../rattle-json")

bazel_dep(name = "rattle_indexmap")
local_path_override(module_name = "rattle_indexmap", path = "../rattle-indexmap")
```

Then add `"@rattle_indexmap//:rattle_indexmap"` to a rule's `deps`. The paths are those of checkouts side by side. Once a repository is published, its URL can take the place of the path: use `git_override` with `remote` and `commit`. Only the root module's overrides count, so name all three there.

With cargo: `rattle_indexmap = { path = "../rattle-indexmap" }`.

```rust
use rattle_indexmap::IndexMap;

fn main() {
    let mut map: IndexMap<String, u64> = IndexMap::new();
    map.insert(String::from("b"), 1);
    map.insert(String::from("a"), 2);
    *map.entry(String::from("b")).or_insert(0) += 10;
    assert_eq!(map.get("b"), Some(&11));
    assert_eq!(map.get_index(0), Some((&String::from("b"), &11)));
    assert_eq!(map.shift_remove("b"), Some(11));
    assert_eq!(rattle_json::to_string(&map).unwrap(), r#"{"a":2}"#);
}
```

## How it works

The entries are in a list, in order. A separate table says where in the list a key is, and never holds the key itself.

```mermaid
%%{init: {"flowchart": {"defaultRenderer": "elk"}} }%%
flowchart TD
    key[/"a key"/] -->|"SipHash-1-3 with random keys"| hash["its hash"]
    hash --> slot["a slot of the table"]
    slot -->|"top bits of the hash differ"| after["the slot after it"]
    after --> slot
    slot -->|"they agree"| entry["the entry at that position in the list"]
    entry -->|"same key"| found(["its value"])
    entry -->|"another key"| after
    slot -->|"empty"| none(["not in the map"])
    none -.->|"insert"| push["a new entry at the end of the list"]
    class key source
    class hash,slot,after,entry,push step
    class found,none output
    classDef source fill:#2a4858,stroke:#00f0ff,color:#e0e0e0
    classDef step fill:#1a1a2a,stroke:#8888cc,color:#c0c0c0
    classDef output fill:#1a3a2a,stroke:#00ff88,color:#e0e0e0
```

## Tests

Run on x86-64 Linux, with Rattle at commit `3237c1496` and cargo 1.96.1:

| Command | What it runs | Result |
|---|---|---|
| `cargo test` | 9 unit tests | all passed |
| `bazel test //:rattle_indexmap_test` | the 9 unit tests, compiled by Rattle | all passed |
| `cargo test --release` in `oracle/` | 3 tests against indexmap 2.14.2: about 3 million random operations, 200,000 comparisons of maps and 200,000 JSON texts | all passed |
| `bazel run //bench:bench_indexmap`, `cargo run --release` in `bench/` | 4 fixed workloads | the same checksums from both compilers |

`oracle/` gets the crates it compares with from crates.io. The library and its own tests don't need those, only [rattle_json] in `../rattle-json`. The benchmarks are there for your own measurements; this page makes no claim about speed.

Rattle needs Linux on x86-64. A build that proves also proves every crate below, the standard library too. Rattle's README asks for 16 GiB of memory. To compile without proving, add `--output_groups=code`.

## Proof status

**Memory safety is proved.** `bazel build //:rattle_indexmap` passes with Rattle's proofs on, for the library and for its tests, with no added axioms, and so does rattle_json, which it depends on. For `.rs` files that means no undefined behavior, and nothing more: the code may still panic, run forever or give a wrong answer. There are no contracts about what the functions return; only the tests speak to that. The proof covers what Rattle builds, not what rustc builds. The programs in `bench/` and the test runner are built with `proved = False`.

## Limits

- There is no `IndexSet`, no choice of hasher, and no sorting, draining, slicing or `insert_before`.
- Lookups go through the trait `Lookup`. They take `&str`, a reference to the key, or a reference to a sized type that the key borrows as. Other unsized forms, such as `&[u8]` for a `Vec<u8>`, don't compile.
- It depends on rattle_json.

## Credits

The API and the semantics are those of indexmap, by bluss, Josh Stone and its contributors. This crate is not connected with those projects.

## License

MIT. Some short methods are under the MIT License of indexmap: see [NOTICE](NOTICE).

[Rattle]: https://github.com/anthropics/rattle
[rattle_json]: ../rattle-json
