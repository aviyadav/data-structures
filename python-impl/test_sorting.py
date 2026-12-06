import io
import unittest
from contextlib import redirect_stdout
from itertools import product

from main import DEMOS
from sorting import bubble_sort, insertion_sort, merge_sort, quick_sort, selection_sort


class SortingTests(unittest.TestCase):
    def test_sorts_in_place(self):
        algorithms = (bubble_sort, insertion_sort, selection_sort, merge_sort, quick_sort)
        cases = [
            (4, 2, 5, 6, 9, 1),
            (16, 12, 3, 11, 9, 21, 5, 6),
            (12, 24, 6, 56, 3, 9, 15, 41),
            (6, 42, 2, 32, 15, 8, 23, 4),
            (32, 1, 23, 14, 43, 7, 6, 65),
        ]
        for size in range(7):
            cases.extend(product((-1, 0, 1), repeat=size))

        for algorithm in algorithms:
            for case in cases:
                with self.subTest(algorithm=algorithm.__name__, case=case):
                    values = list(case)
                    self.assertIsNone(algorithm(values))
                    self.assertEqual(values, sorted(case))

    def test_demo_outputs_match_java(self):
        expected = {
            "bubble": (
                "2, 4, 5, 6, 1, 9, \n"
                "2, 4, 5, 1, 6, 9, \n"
                "2, 4, 1, 5, 6, 9, \n"
                "2, 1, 4, 5, 6, 9, \n"
                "1, 2, 4, 5, 6, 9, \n"
                "1, 2, 4, 5, 6, 9, \n"
                "1, 2, 4, 5, 6, 9, \n"
            ),
            "insertion": (
                "Before sorting elements\n"
                "16, 12, 3, 11, 9, 21, 5, 6, \n"
                "After sorting elements\n"
                "3, 5, 6, 9, 11, 12, 16, 21, \n"
            ),
            "selection": (
                "Before sorting\n"
                "12, 24, 6, 56, 3, 9, 15, 41, \n"
                "\n"
                "After sorting\n"
                "3, 6, 9, 12, 15, 24, 41, 56, \n"
            ),
            "merge": (
                "Before sorting\n"
                "6 42 2 32 15 8 23 4 \n"
                "After sorting\n"
                "2 4 6 8 15 23 32 42 \n"
            ),
            "quick": (
                "Before sorting\n"
                "32 1 23 14 43 7 6 65 \n"
                "After sorting\n"
                "1 6 7 14 23 32 43 65 \n"
            ),
        }
        for name, run in DEMOS.items():
            with self.subTest(demo=name):
                buf = io.StringIO()
                with redirect_stdout(buf):
                    run()
                self.assertEqual(buf.getvalue(), expected[name])
