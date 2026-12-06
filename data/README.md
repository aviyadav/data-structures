# Datasets

CSV datasets of 100 integers each (single `value` column, 101 lines including header) used by the Java, Python, and Rust sorting demos.

| File | Description |
| --- | --- |
| `random_100.csv` | 100 random integers in `[-1000, 1000]` |
| `reverse_sorted_100.csv` | 100 integers from `100` down to `1` |
| `nearly_sorted_100.csv` | `1..100` with 5 adjacent swaps |
| `duplicates_100.csv` | 100 random integers in `[0, 9]` |

## Regenerate

`generate_data.py` uses NumPy, PyArrow, and Polars. Run it with [`uv`](https://docs.astral.sh/uv/):

```sh
uv run data/generate_data.py
```
