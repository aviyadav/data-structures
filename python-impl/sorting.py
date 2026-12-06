"""In-place integer sorting algorithms from the Java examples."""


def bubble_sort(values: list[int]) -> None:
    for end in range(len(values) - 1, 0, -1):
        for i in range(end):
            if values[i] > values[i + 1]:
                values[i], values[i + 1] = values[i + 1], values[i]


def insertion_sort(values: list[int]) -> None:
    for i in range(1, len(values)):
        while i > 0 and values[i] < values[i - 1]:
            values[i], values[i - 1] = values[i - 1], values[i]
            i -= 1


def selection_sort(values: list[int]) -> None:
    for i in range(len(values) - 1):
        minimum = i
        for j in range(i + 1, len(values)):
            if values[j] < values[minimum]:
                minimum = j
        values[i], values[minimum] = values[minimum], values[i]


def merge_sort(values: list[int]) -> None:
    scratch = values.copy()

    def sort(start: int, end: int) -> None:
        if end - start < 2:
            return
        middle = start + (end - start) // 2
        sort(start, middle)
        sort(middle, end)

        scratch[start:end] = values[start:end]
        left, right = start, middle
        for i in range(start, end):
            if left < middle and (right == end or scratch[left] <= scratch[right]):
                values[i] = scratch[left]
                left += 1
            else:
                values[i] = scratch[right]
                right += 1

    sort(0, len(values))


def quick_sort(values: list[int]) -> None:
    def sort(start: int, end: int) -> None:
        if end - start < 2:
            return
        pivot = values[start + (end - start - 1) // 2]
        left, right = start, end
        while left < right:
            while left < right and values[left] < pivot:
                left += 1
            while left < right and values[right - 1] > pivot:
                right -= 1
            if left < right:
                right -= 1
                values[left], values[right] = values[right], values[left]
                left += 1

        sort(start, right)
        sort(left, end)

    sort(0, len(values))
