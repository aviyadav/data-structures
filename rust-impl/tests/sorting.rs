use std::process::Command;

use sorting_algorithms::{bubble_sort, insertion_sort, merge_sort, quick_sort, selection_sort};

#[test]
fn sorts_in_place() {
    let algorithms = [
        ("bubble", bubble_sort as fn(&mut [i32])),
        ("insertion", insertion_sort),
        ("merge", merge_sort),
        ("quick", quick_sort),
        ("selection", selection_sort),
    ];
    let mut cases = vec![
        vec![4, 2, 5, 6, 9, 1],
        vec![16, 12, 3, 11, 9, 21, 5, 6],
        vec![12, 24, 6, 56, 3, 9, 15, 41],
        vec![6, 42, 2, 32, 15, 8, 23, 4],
        vec![32, 1, 23, 14, 43, 7, 6, 65],
    ];
    for size in 0..=6 {
        for mut digits in 0..3_i32.pow(size) {
            let mut case = Vec::new();
            for _ in 0..size {
                case.push(digits % 3 - 1);
                digits /= 3;
            }
            cases.push(case);
        }
    }

    for case in cases {
        let mut expected = case.clone();
        expected.sort_unstable();
        for (name, sort) in algorithms {
            let mut values = case.clone();
            sort(&mut values);
            assert_eq!(values, expected, "{name} sort failed on {case:?}");
        }
    }
}

#[test]
fn demo_outputs_match_java() {
    let expected = [
        (
            "bubble",
            "2, 4, 5, 6, 1, 9, \n\
             2, 4, 5, 1, 6, 9, \n\
             2, 4, 1, 5, 6, 9, \n\
             2, 1, 4, 5, 6, 9, \n\
             1, 2, 4, 5, 6, 9, \n\
             1, 2, 4, 5, 6, 9, \n\
             1, 2, 4, 5, 6, 9, \n",
        ),
        (
            "insertion",
            "Before sorting elements\n\
             16, 12, 3, 11, 9, 21, 5, 6, \n\
             After sorting elements\n\
             3, 5, 6, 9, 11, 12, 16, 21, \n",
        ),
        (
            "selection",
            "Before sorting\n\
             12, 24, 6, 56, 3, 9, 15, 41, \n\
             \n\
             After sorting\n\
             3, 6, 9, 12, 15, 24, 41, 56, \n",
        ),
        (
            "merge",
            "Before sorting\n\
             6 42 2 32 15 8 23 4 \n\
             After sorting\n\
             2 4 6 8 15 23 32 42 \n",
        ),
        (
            "quick",
            "Before sorting\n\
             32 1 23 14 43 7 6 65 \n\
             After sorting\n\
             1 6 7 14 23 32 43 65 \n",
        ),
    ];

    let bin = env!("CARGO_BIN_EXE_sorting-algorithms");
    for (name, expected_stdout) in expected {
        let output = Command::new(bin).arg(name).output().unwrap();
        assert!(output.status.success(), "{name} exited with failure");
        let stdout = String::from_utf8(output.stdout)
            .unwrap()
            .replace("\r\n", "\n");
        assert_eq!(stdout, expected_stdout, "{name} output mismatch");
    }
}
