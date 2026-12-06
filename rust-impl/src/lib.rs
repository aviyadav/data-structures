//! In-place integer sorting algorithms from the Java examples.

pub fn bubble_sort(values: &mut [i32]) {
    for end in (1..values.len()).rev() {
        for i in 0..end {
            if values[i] > values[i + 1] {
                values.swap(i, i + 1);
            }
        }
    }
}

pub fn insertion_sort(values: &mut [i32]) {
    for mut i in 1..values.len() {
        while i > 0 && values[i] < values[i - 1] {
            values.swap(i, i - 1);
            i -= 1;
        }
    }
}

pub fn selection_sort(values: &mut [i32]) {
    for i in 0..values.len().saturating_sub(1) {
        let mut minimum = i;
        for j in i + 1..values.len() {
            if values[j] < values[minimum] {
                minimum = j;
            }
        }
        values.swap(i, minimum);
    }
}

pub fn merge_sort(values: &mut [i32]) {
    let mut scratch = values.to_vec();
    merge_sort_with_buffer(values, &mut scratch);
}

fn merge_sort_with_buffer(values: &mut [i32], scratch: &mut [i32]) {
    if values.len() < 2 {
        return;
    }
    let middle = values.len() / 2;
    let (left, right) = values.split_at_mut(middle);
    let (left_buffer, right_buffer) = scratch.split_at_mut(middle);
    merge_sort_with_buffer(left, left_buffer);
    merge_sort_with_buffer(right, right_buffer);

    scratch.copy_from_slice(values);
    let (mut left, mut right) = (0, middle);
    for value in values {
        if left < middle && (right == scratch.len() || scratch[left] <= scratch[right]) {
            *value = scratch[left];
            left += 1;
        } else {
            *value = scratch[right];
            right += 1;
        }
    }
}

pub fn quick_sort(values: &mut [i32]) {
    if values.len() < 2 {
        return;
    }
    let pivot = values[(values.len() - 1) / 2];
    let (mut left, mut right) = (0, values.len());
    while left < right {
        while left < right && values[left] < pivot {
            left += 1;
        }
        while left < right && values[right - 1] > pivot {
            right -= 1;
        }
        if left < right {
            right -= 1;
            values.swap(left, right);
            left += 1;
        }
    }

    quick_sort(&mut values[..right]);
    quick_sort(&mut values[left..]);
}
