import argparse
import sys
from pathlib import Path

from sorting import insertion_sort, merge_sort, quick_sort, selection_sort


def format_items(values: list[int], sep: str) -> str:
    return "".join(f"{value}{sep}" for value in values)


def read_csv_ints(path: str) -> list[int]:
    values: list[int] = []
    first = True
    for raw in Path(path).read_text(encoding="utf-8").splitlines():
        line = raw.strip()
        if not line:
            continue
        if first:
            first = False
            if line.replace('"', "").lower() == "value":
                continue
        values.append(int(line))
    if not values:
        raise ValueError(f"CSV file contains no integers: {path}")
    return values


def run_bubble(values: list[int] | None = None) -> None:
    items = [4, 2, 5, 6, 9, 1] if values is None else values.copy()
    for _ in range(len(items) + 1):
        for i in range(len(items) - 1):
            if items[i] > items[i + 1]:
                items[i], items[i + 1] = items[i + 1], items[i]
        print(format_items(items, ", "))


def run_insertion(values: list[int] | None = None) -> None:
    items = [16, 12, 3, 11, 9, 21, 5, 6] if values is None else values.copy()
    print("Before sorting elements")
    print(format_items(items, ", "))
    insertion_sort(items)
    print("After sorting elements")
    print(format_items(items, ", "))


def run_selection(values: list[int] | None = None) -> None:
    items = [12, 24, 6, 56, 3, 9, 15, 41] if values is None else values.copy()
    print("Before sorting")
    print(format_items(items, ", "))
    selection_sort(items)
    print("\nAfter sorting")
    print(format_items(items, ", "))


def run_merge(values: list[int] | None = None) -> None:
    items = [6, 42, 2, 32, 15, 8, 23, 4] if values is None else values.copy()
    print("Before sorting")
    print(format_items(items, " "))
    merge_sort(items)
    print("After sorting")
    print(format_items(items, " "))


def run_quick(values: list[int] | None = None) -> None:
    items = [32, 1, 23, 14, 43, 7, 6, 65] if values is None else values.copy()
    print("Before sorting")
    print(format_items(items, " "))
    quick_sort(items)
    print("After sorting")
    print(format_items(items, " "))


DEMOS = {
    "bubble": run_bubble,
    "insertion": run_insertion,
    "selection": run_selection,
    "merge": run_merge,
    "quick": run_quick,
}


def main(args: list[str]) -> int:
    parser = argparse.ArgumentParser(description="Run sorting demos.")
    parser.add_argument("algorithm", nargs="?", choices=list(DEMOS))
    parser.add_argument("--csv", help="Path to single-column CSV file of integers")
    parsed = parser.parse_args(args)

    values = read_csv_ints(parsed.csv) if parsed.csv else None
    if parsed.algorithm is None:
        for name, run in DEMOS.items():
            print(f"== {name} ==")
            run(values)
        return 0

    DEMOS[parsed.algorithm](values)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
