# /// script
# requires-python = ">=3.11,<3.14"
# dependencies = [
#   "numpy",
#   "polars",
#   "pyarrow",
# ]
# ///
"""Generate CSV integer datasets in data/ using NumPy, PyArrow, and Polars."""

from pathlib import Path

import numpy as np
import polars as pl
import pyarrow as pa
import pyarrow.csv as pacsv

OUT_DIR = Path(__file__).resolve().parent


def write_dataset(name: str, values: np.ndarray, *, use_polars: bool) -> None:
    table = pa.table({"value": pa.array(values, type=pa.int32())})
    out_path = OUT_DIR / f"{name}.csv"
    if use_polars:
        df = pl.from_arrow(table)
        assert isinstance(df, pl.DataFrame)
        df.write_csv(out_path)
    else:
        pacsv.write_csv(table, out_path, write_options=pacsv.WriteOptions(quoting_style="none"))


def main() -> None:
    rng = np.random.default_rng(42)
    size = 100

    random_values = rng.integers(-1000, 1001, size=size, dtype=np.int32)
    reverse_sorted = np.arange(size, 0, -1, dtype=np.int32)

    nearly_sorted = np.arange(1, size + 1, dtype=np.int32)
    for idx in rng.choice(size - 1, size=5, replace=False):
        nearly_sorted[idx], nearly_sorted[idx + 1] = nearly_sorted[idx + 1], nearly_sorted[idx]

    duplicates = rng.integers(0, 10, size=size, dtype=np.int32)

    datasets = [
        ("random_100", random_values, False),
        ("reverse_sorted_100", reverse_sorted, True),
        ("nearly_sorted_100", nearly_sorted, False),
        ("duplicates_100", duplicates, True),
    ]
    for name, values, use_polars in datasets:
        write_dataset(name, values, use_polars=use_polars)
        print(f"Wrote {name}.csv ({len(values)} rows)")


if __name__ == "__main__":
    main()
