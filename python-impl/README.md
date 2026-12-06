# Python sorting algorithms

`sorting.py` ports all five sorts from [`java-algorithms`](../java-algorithms). Each function sorts a list of integers in ascending order, modifies the original list, and returns `None`.

| Function | Method | Worst-case time | Stable? |
| --- | --- | --- | --- |
| `bubble_sort` | Swap adjacent out-of-order elements | O(n²) | Yes |
| `insertion_sort` | Move each element into the sorted prefix | O(n²) | Yes |
| `selection_sort` | Swap the remaining minimum into place | O(n²) | No |
| `merge_sort` | Recursively split and merge using a temporary buffer | O(n log n) | Yes |
| `quick_sort` | Partition from both ends around the middle element | O(n²) | No |

Heavily unbalanced quicksort partitions can hit Python's recursion limit.

## Run the demos

Requires Python 3.9 or newer. No dependencies to install. From `python-impl/`, run all five demos or pass one name (`bubble`, `insertion`, `selection`, `merge`, `quick`) to match that Java demo's exact output:

```sh
uv run python main.py
uv run python main.py bubble
uv run python main.py insertion
uv run python main.py selection
uv run python main.py merge
uv run python main.py quick
```

Pass `--csv <path>` to run against a CSV dataset from [`data/`](../data):

```sh
uv run python main.py --csv ../data/random_100.csv
uv run python main.py quick --csv ../data/reverse_sorted_100.csv
```

```sh
uv run python main.py --csv ../data/random_100.csv
uv run python main.py bubble --csv ../data/reverse_sorted_100.csv
uv run python main.py insertion --csv ../data/random_100.csv
uv run python main.py selection --csv ../data/random_100.csv
uv run python main.py merge --csv ../data/random_100.csv
uv run python main.py quick --csv ../data/random_100.csv
```



## Use as a library

```python
from sorting import merge_sort

values = [4, 2, 5, 6, 9, 1]
merge_sort(values)
print(values)  # [1, 2, 4, 5, 6, 9]
```

## Run tests

```sh
python -m unittest discover -v
```

The tests check the original Java examples and all lists of up to six elements drawn from `-1`, `0`, and `1`.
