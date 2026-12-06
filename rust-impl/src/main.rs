use std::env;
use std::fs;
use std::process;

use sorting_algorithms::{insertion_sort, merge_sort, quick_sort, selection_sort};

fn print_items(values: &[i32], sep: &str) {
    for value in values {
        print!("{value}{sep}");
    }
    println!();
}

fn read_csv_ints(path: &str) -> Result<Vec<i32>, String> {
    let content = fs::read_to_string(path).map_err(|e| format!("Failed to read {path}: {e}"))?;
    let mut values = Vec::new();
    let mut first = true;
    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if first {
            first = false;
            if line.replace('"', "").eq_ignore_ascii_case("value") {
                continue;
            }
        }
        let n = line
            .parse::<i32>()
            .map_err(|e| format!("Invalid integer '{line}' in {path}: {e}"))?;
        values.push(n);
    }
    if values.is_empty() {
        return Err(format!("CSV file contains no integers: {path}"));
    }
    Ok(values)
}

fn run_bubble(input: Option<&[i32]>) {
    let mut values = input.map_or_else(|| vec![4, 2, 5, 6, 9, 1], |s| s.to_vec());
    for _ in 0..=values.len() {
        for i in 0..values.len() - 1 {
            if values[i] > values[i + 1] {
                values.swap(i, i + 1);
            }
        }
        print_items(&values, ", ");
    }
}

fn run_insertion(input: Option<&[i32]>) {
    let mut values = input.map_or_else(|| vec![16, 12, 3, 11, 9, 21, 5, 6], |s| s.to_vec());
    println!("Before sorting elements");
    print_items(&values, ", ");
    insertion_sort(&mut values);
    println!("After sorting elements");
    print_items(&values, ", ");
}

fn run_selection(input: Option<&[i32]>) {
    let mut values = input.map_or_else(|| vec![12, 24, 6, 56, 3, 9, 15, 41], |s| s.to_vec());
    println!("Before sorting");
    print_items(&values, ", ");
    selection_sort(&mut values);
    println!("\nAfter sorting");
    print_items(&values, ", ");
}

fn run_merge(input: Option<&[i32]>) {
    let mut values = input.map_or_else(|| vec![6, 42, 2, 32, 15, 8, 23, 4], |s| s.to_vec());
    println!("Before sorting");
    print_items(&values, " ");
    merge_sort(&mut values);
    println!("After sorting");
    print_items(&values, " ");
}

fn run_quick(input: Option<&[i32]>) {
    let mut values = input.map_or_else(|| vec![32, 1, 23, 14, 43, 7, 6, 65], |s| s.to_vec());
    println!("Before sorting");
    print_items(&values, " ");
    quick_sort(&mut values);
    println!("After sorting");
    print_items(&values, " ");
}

fn main() {
    type DemoFn = fn(Option<&[i32]>);
    let demos: [(&str, DemoFn); 5] = [
        ("bubble", run_bubble),
        ("insertion", run_insertion),
        ("selection", run_selection),
        ("merge", run_merge),
        ("quick", run_quick),
    ];

    let mut algo: Option<String> = None;
    let mut csv_path: Option<String> = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--csv" {
            csv_path = Some(args.next().unwrap_or_else(|| {
                eprintln!("--csv requires a file path");
                process::exit(1);
            }));
        } else if algo.is_none() {
            algo = Some(arg);
        } else {
            eprintln!(
                "Usage: sorting-algorithms [bubble|insertion|selection|merge|quick] [--csv <path>]"
            );
            process::exit(1);
        }
    }

    let values = csv_path.as_deref().map(|p| {
        read_csv_ints(p).unwrap_or_else(|e| {
            eprintln!("{e}");
            process::exit(1);
        })
    });

    if let Some(name) = algo {
        match demos.iter().find(|(n, _)| *n == name) {
            Some((_, run)) => run(values.as_deref()),
            None => {
                eprintln!(
                    "Unknown algorithm: {name}. Choose from: bubble, insertion, selection, merge, quick"
                );
                process::exit(1);
            }
        }
        return;
    }

    for (name, run) in demos {
        println!("== {name} ==");
        run(values.as_deref());
    }
}
