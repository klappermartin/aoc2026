use std::collections;

const SEQUENCE: &str = "roygbv";

fn part1(input: &str) -> usize {
    let positions = input
        .trim()
        .chars()
        .map(|ch| SEQUENCE.find(ch).expect("expected a color from roygbv"));

    let mut current = 0; // start on red
    let mut total = 0;
    for next in positions {
        if next > current {
            total += next - current;
        } else {
            total += SEQUENCE.len() - current + next;
        }
        current = next;
    }

    total
}

fn part2(input: &str) -> usize {
    let seq_len = SEQUENCE.len();
    let mut counts = collections::HashMap::new();
    for ch in input.trim().chars() {
        let pos = SEQUENCE.find(ch).expect("expected a color from roygbv");
        *counts.entry(pos).or_insert(0_usize) += 1;
    }
    let mut total = 0;
    let mut current = 0; // start on red

    while !counts.is_empty() {
        // Search left: the current color scores a full lap, then distances decrease.
        for back in 0..seq_len {
            let candidate = (current + seq_len - back) % seq_len;
            if let Some(count) = counts.get_mut(&candidate) {
                *count -= 1;
                if *count == 0 {
                    counts.remove(&candidate);
                }

                total += seq_len - back;
                current = candidate;
                break;
            }
        }
    }

    total
}

fn main() -> std::io::Result<()> {
    aoc2026::run(part1, part2)
}
