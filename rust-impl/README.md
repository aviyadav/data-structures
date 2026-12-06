# Rust sorting algorithms

`src/lib.rs` ports all five sorts from [`java-algorithms`](../java-algorithms). Each function sorts a mutable slice of `i32` values in ascending order and modifies the original slice.

| Function | Method | Worst-case time | Stable? |
| --- | --- | --- | --- |
| `bubble_sort` | Swap adjacent out-of-order elements | O(n²) | Yes |
| `insertion_sort` | Move each element into the sorted prefix | O(n²) | Yes |
| `selection_sort` | Swap the remaining minimum into place | O(n²) | No |
| `merge_sort` | Recursively split and merge using a temporary buffer | O(n log n) | Yes |
| `quick_sort` | Partition from both ends around the middle element | O(n²) | No |

Heavily unbalanced quicksort partitions can exhaust the call stack.

## Build, run, and test

Install Rust and Cargo. No external crates are needed. From `rust-impl/`, run:

```sh
cargo build
cargo test
```

To run all five demos or a single demo (`bubble`, `insertion`, `selection`, `merge`, `quick`) matching that Java demo's exact output:

```sh
cargo run
cargo run -- bubble
cargo run -- insertion
cargo run -- selection
cargo run -- merge
cargo run -- quick
```

Pass `--csv <path>` to run against a CSV dataset from [`data/`](../data):

```sh
cargo run -- --csv ../data/random_100.csv
cargo run -- quick --csv ../data/reverse_sorted_100.csv
```

```sh
cargo run -- --csv ../data/random_100.csv
cargo run -- bubble --csv ../data/random_100.csv
cargo run -- insertion --csv ../data/random_100.csv
cargo run -- selection --csv ../data/random_100.csv
cargo run -- merge --csv ../data/random_100.csv
cargo run -- quick --csv ../data/random_100.csv
```


The tests check the original Java examples, exact demo stdout, and all slices of up to six elements drawn from `-1`, `0`, and `1`.

## Use it

To use the library from another crate, add a path dependency to that crate's `Cargo.toml` (adjust the path as needed):

```toml
[dependencies]
sorting-algorithms = { path = "../rust-impl" }
```

```rust
use sorting_algorithms::merge_sort;

let mut values = [4, 2, 5, 6, 9, 1];
merge_sort(&mut values);
assert_eq!(values, [1, 2, 4, 5, 6, 9]);
```
