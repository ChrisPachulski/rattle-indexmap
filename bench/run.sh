#!/bin/bash
# Builds the three programs and times them. Run it on x86-64 Linux, in this folder:
#   RATTLE=/path/to/rattle/rattle OUT=/some/folder ./run.sh build
#   OUT=/some/folder ./run.sh measure > raw.txt
set -eu
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$OUT"
if [ "$1" = build ]; then
    (cd "$here/.." && bazel --output_base="$OUT/bazel-indexmap" build --override_module=rattle="$RATTLE" ${DISK:+--disk_cache=$DISK} //bench:bench_indexmap)
    install -m 755 "$here/../bazel-bin/bench/bench_indexmap" "$OUT/indexmap-ours-rattle"
    export CARGO_TARGET_DIR=$OUT/cargo
    (cd "$here" && cargo build --release) && install -m 755 "$CARGO_TARGET_DIR/release/bench_indexmap" "$OUT/indexmap-ours-rustc"
    (cd "$here/original" && cargo build --release) && install -m 755 "$CARGO_TARGET_DIR/release/bench_indexmap_original" "$OUT/indexmap-original-rustc"
    exit
fi
# Other programs that take the same arguments can stand in OUT too, as indexmap-NAME. They are named in EXTRA.
for run in 1 2 3 4 5 6 7; do
    for what in insert insert-u64 get get-missing get-u64 count recent-500 shift-remove swap-remove iterate insert-1000 get-1000 get-missing-1000 get-u64-1000 swap-remove-1000; do
        for program in original-rustc ours-rustc ours-rattle ${EXTRA:-}; do
            echo "$run $what $program $("$OUT/indexmap-$program" $what 15)"
        done
    done
done
