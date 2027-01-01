//! Fixed workloads. Each prints a line: `<name> <iterations> <total_nanos> <checksum>`.
//!
//! The checksum depends on every result, so two compilers that built this correctly print the same
//! ones. Making the input is never timed.

mod maps;
mod support;

fn main() {
    maps::run();
}
