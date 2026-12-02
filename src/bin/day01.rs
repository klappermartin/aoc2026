use std::{cmp::Reverse, collections::HashMap};

fn count_numbers(input: &str) -> Vec<(i64, usize)> {
    let mut counts = HashMap::new();
    for line in input.lines() {
        let number = line.parse::<i64>().expect("each line contains an integer");
        *counts.entry(number).or_insert(0) += 1;
    }

    counts.into_iter().collect()
}

fn product_of_first_three(entries: &[(i64, usize)]) -> i64 {
    let mut product = 1;
    for &(number, _) in entries.iter().take(3) {
        product *= number;
    }
    product
}

fn part1(input: &str) -> i64 {
    let mut entries = count_numbers(input);
    entries.sort_by_key(|&(number, count)| (Reverse(count), number));
    product_of_first_three(&entries)
}

fn part2(input: &str) -> i64 {
    let mut entries = count_numbers(input);
    entries.sort_by_key(|&(number, count)| (count, number));
    product_of_first_three(&entries)
}

fn main() -> std::io::Result<()> {
    aoc2026::run(part1, part2)
}
